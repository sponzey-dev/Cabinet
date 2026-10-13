use cabinet_adapters::{
    durable_asset_metadata_catalog::DurableAssetMetadataCatalog,
    local_asset_preview_reader::LocalAssetPreviewReader,
    local_asset_staging_writer::LocalAssetStagingWriter,
    local_content_addressed_asset_publisher::LocalContentAddressedAssetPublisher,
    local_workspace_mutation_claim::LocalWorkspaceMutationClaim,
};
use cabinet_desktop_shell::{
    DesktopAssetDetailRequestDto, DesktopAssetLinkRequestDto, DesktopDocumentAssetsRuntime,
    DesktopDocumentMutationRequestDto, DesktopDocumentMutationRuntime,
    DesktopDocumentQueryRequestDto, DesktopDocumentQueryResponse, DesktopDocumentQueryRuntime,
    DesktopLocalCommandPayloadDto, DesktopLocalCommandRequestDto, DesktopProjectionRuntime,
};
use cabinet_domain::{
    asset::{
        AssetCatalogRecord, AssetExtractionStatus, AssetFileName, AssetId, AssetMediaType,
        AssetMetadata, AssetPreviewCapability,
    },
    asset_import_operation::AssetImportOperationId,
    workspace::WorkspaceId,
};
use cabinet_ports::{
    asset_metadata_catalog::AssetMetadataCatalog, asset_object_publisher::AssetObjectPublisher,
    asset_preview::AssetPreviewReader, asset_staging::AssetStagingWriter,
    workspace_mutation_claim::WorkspaceMutationClaimPort,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::PathBuf,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const ASSET_COUNT: usize = 20;
const MAX_BODY_BYTES: usize = 4096;
const WARMUP_COUNT: usize = 20;
const SAMPLE_COUNT: usize = 200;
const P95_BUDGET: Duration = Duration::from_millis(300);

#[test]
fn metadata_measurement_selects_the_190th_of_200_samples() {
    let samples = (0..SAMPLE_COUNT)
        .rev()
        .map(|n| Duration::from_nanos(n as u64))
        .collect();
    assert_eq!(p95(samples), Duration::from_nanos(189));
}

#[test]
#[ignore = "release-only Native populated attachment metadata p95 acceptance evidence"]
fn native_attachment_list_and_shared_metadata_detail_meet_release_p95() {
    assert!(
        !cfg!(debug_assertions),
        "acceptance requires a release build"
    );
    let root = TempRoot::new();
    let workspace = WorkspaceId::new("workspace-1").expect("workspace");
    let writer = DesktopDocumentMutationRuntime::new(root.path.clone(), MAX_BODY_BYTES)
        .expect("document mutation runtime");
    for (id, body) in documents() {
        let result = writer.execute(DesktopDocumentMutationRequestDto::Create {
            operation_id: format!("metadata-create-{id}"),
            workspace_id: "workspace-1".into(),
            document_id: id.into(),
            body: body.into(),
            author: "local-user".into(),
            summary: "Created".into(),
        });
        assert!(result.ok, "canonical document publication failed");
    }
    drop(writer);
    let projection = DesktopProjectionRuntime::new(root.path.clone(), MAX_BODY_BYTES, 100, 3)
        .expect("projection runtime");
    publish_projection(&projection);
    let mut stock = Vec::new();
    {
        let claims = LocalWorkspaceMutationClaim::new(root.path.clone());
        let _lease = claims
            .acquire(&workspace)
            .expect("workspace stock publication authority");
        let mut staging = LocalAssetStagingWriter::new(root.path.clone());
        let mut publisher =
            LocalContentAddressedAssetPublisher::new(root.path.clone(), MAX_BODY_BYTES)
                .expect("current object publisher");
        let mut catalog = DurableAssetMetadataCatalog::new(root.path.clone());
        for ordinal in 1..=ASSET_COUNT {
            let bytes = format!("Synthetic attachment {ordinal:02}\n").into_bytes();
            let operation = AssetImportOperationId::new(&format!("metadata-stock-{ordinal:02}"))
                .expect("owned staging operation");
            staging
                .begin(&workspace, &operation)
                .expect("private staging begin");
            staging
                .append(&workspace, &operation, 0, &bytes)
                .expect("private staging bytes");
            staging
                .finalize(&workspace, &operation, bytes.len() as u64)
                .expect("exact staged size");
            let published = publisher
                .publish(&workspace, &operation, bytes.len() as u64)
                .expect("canonical object publication");
            let id = published.asset_id().clone();
            let file_name = format!("attachment-{ordinal:02}.txt");
            let label = format!("Attachment {ordinal:02}");
            let metadata = AssetMetadata::new(
                id.clone(),
                AssetFileName::new(&file_name).unwrap(),
                AssetMediaType::new("text/plain").unwrap(),
                bytes.len() as u64,
            )
            .unwrap();
            catalog
                .put(
                    &workspace,
                    AssetCatalogRecord::new(
                        metadata,
                        1,
                        AssetPreviewCapability::Text,
                        AssetExtractionStatus::NotRequested,
                    )
                    .unwrap(),
                )
                .expect("durable stock catalog");
            stock.push((id, file_name, label, bytes));
        }
    }
    assert_eq!(stock.len(), ASSET_COUNT);
    let assets = DesktopDocumentAssetsRuntime::new(root.path.clone(), MAX_BODY_BYTES)
        .expect("assets runtime");
    for (id, _, label, _) in &stock {
        let linked = assets.link(DesktopAssetLinkRequestDto {
            workspace_id: "workspace-1".into(),
            document_id: "metadata-primary".into(),
            asset_id: id.as_str().into(),
            label: label.clone(),
        });
        assert!(linked.ok && linked.linked, "canonical primary link failed");
        publish_projection(&projection);
    }
    let shared = assets.link(DesktopAssetLinkRequestDto {
        workspace_id: "workspace-1".into(),
        document_id: "metadata-secondary".into(),
        asset_id: stock[0].0.as_str().into(),
        label: "Shared attachment".into(),
    });
    assert!(
        shared.ok && shared.linked && shared.reference_count == 2,
        "shared link must have two current references"
    );
    publish_projection(&projection);
    drop(assets);
    drop(projection);
    let assets = DesktopDocumentAssetsRuntime::new(root.path.clone(), MAX_BODY_BYTES)
        .expect("reopened assets runtime");
    let query =
        DesktopDocumentQueryRuntime::new(root.path.clone(), MAX_BODY_BYTES).expect("query runtime");
    let before = document_readback(&query);
    let original_reader = LocalAssetPreviewReader::new(root.path.clone());
    verify_originals(&original_reader, &workspace, &stock);
    let expected: BTreeMap<_, _> = stock
        .iter()
        .map(|(id, name, label, bytes)| {
            (
                id.as_str(),
                (name.as_str(), label.as_str(), bytes.len() as u64),
            )
        })
        .collect();
    let mut list_samples = Vec::with_capacity(SAMPLE_COUNT);
    let mut detail_samples = Vec::with_capacity(SAMPLE_COUNT);
    for ordinal in 0..(WARMUP_COUNT + SAMPLE_COUNT) {
        let started = Instant::now();
        let result = assets.execute(DesktopLocalCommandRequestDto {
            command_name: "list_document_assets".into(),
            payload: DesktopLocalCommandPayloadDto::DocumentIdentity {
                workspace_id: "workspace-1".into(),
                document_id: "metadata-primary".into(),
            },
        });
        let elapsed = started.elapsed();
        assert!(result.ok, "Native attachment list failed");
        let data = result.data.expect("attachment list data");
        assert_eq!(data.assets.len(), ASSET_COUNT);
        let mut seen = BTreeSet::new();
        for item in data.assets {
            assert!(
                seen.insert(item.asset_id.clone()),
                "attachment must not repeat"
            );
            let (name, label, size) = expected
                .get(item.asset_id.as_str())
                .expect("expected attachment");
            assert!(item.file_name == *name && item.label == *label);
            assert_eq!(item.byte_size, *size);
            assert_eq!(item.media_type, "text/plain");
            assert_eq!(item.status, "available");
        }
        if ordinal >= WARMUP_COUNT {
            list_samples.push(elapsed);
        }

        let started = Instant::now();
        let result = assets.detail(DesktopAssetDetailRequestDto {
            workspace_id: "workspace-1".into(),
            asset_id: stock[0].0.as_str().into(),
        });
        let elapsed = started.elapsed();
        assert!(result.ok, "Native shared detail failed");
        let data = result.data.expect("shared detail data");
        assert!(data.asset_id == stock[0].0.as_str() && data.file_name == stock[0].1);
        assert_eq!(data.byte_size, stock[0].3.len() as u64);
        assert_eq!(data.media_type, "text/plain");
        assert_eq!(data.version, 1);
        assert_eq!(data.preview_capability, "text");
        assert_eq!(data.extraction_status, "not_requested");
        assert_eq!(data.reference_count, 2);
        assert_eq!(data.linked_documents.len(), 2);
        let actual: BTreeSet<_> = data
            .linked_documents
            .iter()
            .map(|document| {
                assert_eq!(document.state, "available");
                (
                    document.document_id.as_str(),
                    document.title.as_deref().expect("current linked title"),
                )
            })
            .collect();
        assert_eq!(
            actual,
            BTreeSet::from([
                ("metadata-primary", "Asset primary"),
                ("metadata-secondary", "Asset secondary")
            ])
        );
        if ordinal >= WARMUP_COUNT {
            detail_samples.push(elapsed);
        }
    }
    for (target, samples) in [
        ("document_list", list_samples),
        ("shared_detail", detail_samples),
    ] {
        let latency = p95(samples);
        println!(
            "native_attachment_metadata target={target} build=release serial=true documents=2 assets={ASSET_COUNT} shared_references=2 warmup={WARMUP_COUNT} samples={SAMPLE_COUNT} p95_ms={:.3} budget_ms=300",
            latency.as_secs_f64() * 1000.0
        );
        assert!(latency <= P95_BUDGET, "{target} p95 exceeded 300ms");
    }
    assert!(
        document_readback(&query) == before,
        "metadata reads must preserve current/history"
    );
    verify_originals(&original_reader, &workspace, &stock);
    drop(query);
    drop(assets);
    root.cleanup();
}

fn publish_projection(projection: &DesktopProjectionRuntime) {
    let result = projection.run_once();
    assert!(result.ok, "exact current fixture projection must complete");
    assert_eq!(result.failed_count, 0);
    assert_eq!(result.retry_scheduled_count, 0);
}

fn documents() -> [(&'static str, &'static str); 2] {
    [
        ("metadata-primary", "# Asset primary\nSynthetic primary\n"),
        (
            "metadata-secondary",
            "# Asset secondary\nSynthetic secondary\n",
        ),
    ]
}

fn document_readback(
    query: &DesktopDocumentQueryRuntime,
) -> Vec<(DesktopDocumentQueryResponse, DesktopDocumentQueryResponse)> {
    documents()
        .iter()
        .map(|(id, body)| {
            let current = query.execute(DesktopDocumentQueryRequestDto::Current {
                workspace_id: "workspace-1".into(),
                document_id: (*id).into(),
            });
            assert!(current.ok, "current readback failed");
            assert!(current.data.as_ref().expect("current data").body.as_deref() == Some(*body));
            let history = query.execute(DesktopDocumentQueryRequestDto::History {
                workspace_id: "workspace-1".into(),
                document_id: (*id).into(),
                cursor: None,
                limit: 100,
            });
            assert!(history.ok, "history readback failed");
            let expected = if *id == "metadata-primary" {
                ASSET_COUNT + 1
            } else {
                2
            };
            assert_eq!(
                history.data.as_ref().expect("history data").entries.len(),
                expected
            );
            assert!(!history.data.as_ref().unwrap().has_more);
            (current, history)
        })
        .collect()
}

fn verify_originals(
    reader: &LocalAssetPreviewReader,
    workspace: &WorkspaceId,
    stock: &[(AssetId, String, String, Vec<u8>)],
) {
    for (id, _, _, bytes) in stock {
        assert!(
            reader
                .read(workspace, id, MAX_BODY_BYTES)
                .expect("bounded hash-verified original read")
                == *bytes,
            "metadata query must preserve exact original bytes"
        );
    }
}

fn p95(mut samples: Vec<Duration>) -> Duration {
    assert_eq!(
        samples.len(),
        SAMPLE_COUNT,
        "all measured samples are required"
    );
    samples.sort_unstable();
    samples[(SAMPLE_COUNT * 95).div_ceil(100) - 1]
}

struct TempRoot {
    path: PathBuf,
}
impl TempRoot {
    fn new() -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "cabinet-native-metadata-performance-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir(&path).expect("new exclusively owned fixture");
        Self { path }
    }
    fn cleanup(&self) {
        fs::remove_dir_all(&self.path).expect("remove exact owned fixture");
        assert!(!self.path.exists(), "fixture cleanup readback");
    }
}
impl Drop for TempRoot {
    fn drop(&mut self) {
        if self.path.exists() {
            let _ = fs::remove_dir_all(&self.path);
        }
    }
}
