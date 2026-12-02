use cabinet_desktop_shell::{
    DesktopDocumentAuthoringRequestDto, DesktopDocumentAuthoringRuntime, DesktopProjectionRuntime,
    DesktopV2KnowledgeAccessRuntime, DesktopV2KnowledgeReadRequestDto,
    DesktopV2KnowledgeSearchCommandResponse, DesktopV2KnowledgeSearchItemDto,
    DesktopV2KnowledgeSearchPageDto,
    DesktopV2KnowledgeSearchRequestDto, DesktopV2KnowledgeSearchRuntime,
};
use cabinet_domain::asset::{
    AssetCatalogRecord, AssetExtractionStatus, AssetFileName, AssetId, AssetMediaType,
    AssetMetadata, AssetPreviewCapability,
};
use cabinet_domain::document::{
    DocumentBody, DocumentBodyPolicy, DocumentId, DocumentPath, DocumentTitle,
};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_platform::{
    fts5_search_index::Fts5SearchIndex, personal_local_knowledge_ports::PersonalLocalKnowledgePorts,
};
use cabinet_ports::search_index::{SearchDocumentRecord, SearchIndex};
use std::{
    fs,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

static NEXT_TEMP_ROOT: AtomicU64 = AtomicU64::new(0);

#[test]
fn desktop_v2_search_serializes_only_the_public_safe_page_contract() {
    let temp = TempRoot::new();
    let policy = DocumentBodyPolicy::new(4096).unwrap();
    let mut index = Fts5SearchIndex::open(&temp.path.join("search-projection.sqlite")).unwrap();
    index
        .upsert_document(
            &WorkspaceId::new("workspace-1").unwrap(),
            SearchDocumentRecord::new(
                DocumentId::new("doc-private-1").unwrap(),
                DocumentTitle::new("Architecture").unwrap(),
                DocumentPath::new("private/architecture.md").unwrap(),
                DocumentBody::new("cabinet knowledge", policy).unwrap(),
            ),
        )
        .unwrap();
    let runtime = DesktopV2KnowledgeSearchRuntime::new(
        temp.path.clone(),
        policy,
        "workspace-1",
        "desktop-local-user",
    )
    .unwrap();

    let response = runtime.execute(DesktopV2KnowledgeSearchRequestDto {
        query: "cabinet".to_string(),
        sources: vec!["document".to_string()],
        limit: 10,
        cursor: None,
    });
    let json = serde_json::to_string(&response).unwrap();

    assert!(response.ok);
    assert!(json.contains("\"resource\""));
    assert!(json.contains("\"sourceRevision\""));
    assert!(!json.contains("documentId"));
    assert!(!json.contains("private/architecture.md"));
    assert!(!json.contains("workspace-1"));
}

#[test]
fn selected_fts5_v2_search_resource_reads_the_matching_current_markdown() {
    let temp = TempRoot::new();
    let policy = DocumentBodyPolicy::new(4096).unwrap();
    let authoring = DesktopDocumentAuthoringRuntime::new(temp.path.clone(), 4096).unwrap();
    assert!(
        authoring
            .execute(DesktopDocumentAuthoringRequestDto::Create {
                workspace_id: "workspace-1".into(),
                document_id: "doc-related-1".into(),
                path: "notes/related.md".into(),
                body: "# Related architecture".into(),
                version_id: "version-related-1".into(),
                snapshot_ref: "snapshot-related-1".into(),
                author: "local-user".into(),
                summary: "Created".into(),
            })
            .ok
    );
    assert!(
        authoring
            .execute(DesktopDocumentAuthoringRequestDto::Create {
                workspace_id: "workspace-1".into(),
                document_id: "doc-current-1".into(),
                path: "notes/current.md".into(),
                body: "# Current architecture\nselected-resource-needle [[Related architecture]]"
                    .into(),
                version_id: "version-current-1".into(),
                snapshot_ref: "snapshot-current-1".into(),
                author: "local-user".into(),
                summary: "Created".into(),
            })
            .ok
    );
    let projection = DesktopProjectionRuntime::new(temp.path.clone(), 4096, 20, 3).unwrap();
    assert!(projection.run_once().ok);
    let ports = Arc::new(PersonalLocalKnowledgePorts::open(&temp.path, policy).unwrap());
    let search = DesktopV2KnowledgeSearchRuntime::with_ports(
        ports.clone(),
        "workspace-1",
        "desktop-local-user",
    )
    .unwrap()
    .execute(DesktopV2KnowledgeSearchRequestDto {
        query: "selected-resource-needle".into(),
        sources: vec!["document".into()],
        limit: 10,
        cursor: None,
    });
    let resource = search.data.expect("search data").items[0].resource.clone();
    let access =
        DesktopV2KnowledgeAccessRuntime::with_ports(ports, "workspace-1", "desktop-local-user")
            .unwrap();
    let read = access.read_current(DesktopV2KnowledgeReadRequestDto {
        resource: resource.clone(),
    });
    assert!(read.ok, "read={read:?}");
    assert!(
        read.data.unwrap()["markdown"]
            .as_str()
            .unwrap()
            .contains("selected-resource-needle")
    );
    let related = access.list_related(cabinet_desktop_shell::DesktopV2KnowledgeRelatedRequestDto {
        resource,
        limit: 10,
    });
    assert!(related.ok, "related={related:?}");
    assert_eq!(related.data.unwrap()["items"].as_array().unwrap().len(), 1);
}

/// Release-only acceptance evidence for the selected desktop search composition.
///
/// This intentionally measures the runtime-owned FTS5 projection through the v2 request and
/// safe response mapper, rather than the candidate runner's private SQLite schema.
#[test]
#[ignore = "release-only P1 latency acceptance evidence"]
fn selected_fts5_desktop_v2_runtime_meets_local_10k_p95() {
    const DOCUMENT_COUNT: usize = 10_000;
    const ASSET_COUNT: usize = 5_000;
    const WARM_UP_SAMPLES: usize = 20;
    const QUERY_SAMPLES: usize = 200;
    const LOCAL_UI_P95_LIMIT_MS: u64 = 150;

    let temp = TempRoot::new();
    let policy = DocumentBodyPolicy::new(4096).unwrap();
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let mut index = Fts5SearchIndex::open(&temp.path.join("search-projection.sqlite")).unwrap();
    let records = (0..DOCUMENT_COUNT)
        .map(|ordinal| {
            SearchDocumentRecord::new(
                DocumentId::new(&format!("doc-{ordinal:05}")).unwrap(),
                DocumentTitle::new(&format!("Knowledge plan {ordinal:05}")).unwrap(),
                DocumentPath::new(&format!("knowledge/{ordinal:05}.md")).unwrap(),
                DocumentBody::new("selected-fts5-runtime-needle", policy).unwrap(),
            )
        })
        .collect::<Vec<_>>();
    index.upsert_documents(&workspace, &records).unwrap();
    let asset_records = (0..ASSET_COUNT)
        .map(|ordinal| {
            AssetCatalogRecord::new(
                AssetMetadata::new(
                    AssetId::from_sha256_hex(&format!("{:064x}", ordinal + DOCUMENT_COUNT))
                        .unwrap(),
                    AssetFileName::new(&format!("selected-fts5-runtime-needle-{ordinal:05}.pdf"))
                        .unwrap(),
                    AssetMediaType::new("application/pdf").unwrap(),
                    12,
                )
                .unwrap(),
                1,
                AssetPreviewCapability::Pdf,
                AssetExtractionStatus::NotRequested,
            )
            .unwrap()
        })
        .collect::<Vec<_>>();
    index
        .upsert_asset_projections(&workspace, &asset_records)
        .unwrap();
    drop(index);
    let runtime = DesktopV2KnowledgeSearchRuntime::new(
        temp.path.clone(),
        policy,
        "workspace-1",
        "desktop-local-user",
    )
    .unwrap();
    let request = DesktopV2KnowledgeSearchRequestDto {
        query: "selected-fts5-runtime-needle".to_string(),
        sources: vec!["document".to_string(), "asset_metadata".to_string()],
        limit: 20,
        cursor: None,
    };

    for _ in 0..WARM_UP_SAMPLES {
        assert!(complete_latency_page(&runtime.execute(request.clone())));
    }
    let mut samples = Vec::with_capacity(QUERY_SAMPLES);
    for _ in 0..QUERY_SAMPLES {
        let started = Instant::now();
        assert!(complete_latency_page(&runtime.execute(request.clone())));
        samples.push(started.elapsed());
    }
    samples.sort_unstable();
    let p95 = samples[(samples.len() * 95).div_ceil(100) - 1];
    let p95_budget = Duration::from_millis(LOCAL_UI_P95_LIMIT_MS);
    let p95_ms = p95.as_secs_f64() * 1_000.0;
    assert!(
        p95 <= p95_budget,
        "selected FTS5 desktop v2 p95={p95_ms:.3}ms exceeds {LOCAL_UI_P95_LIMIT_MS}ms",
    );
    println!(
        "selected_fts5_desktop_v2_local_10k_p95_ms={p95_ms:.3} budget_ms={LOCAL_UI_P95_LIMIT_MS} resolution=nanosecond",
    );
}

#[test]
fn selected_search_latency_evidence_rejects_empty_incomplete_or_duplicate_pages() {
    let valid = DesktopV2KnowledgeSearchCommandResponse {
        ok: true,
        data: Some(DesktopV2KnowledgeSearchPageDto {
            items: (0..20).map(|ordinal| DesktopV2KnowledgeSearchItemDto {
                resource: format!("fixture-resource-{ordinal}"),
                title: "Safe title".into(),
                snippet: String::new(),
                citation: "Safe citation".into(),
                source: "document".into(),
                source_revision: "fixture-item-revision".into(),
            }).collect(),
            source_revision: "fixture-page-revision".into(),
            next_cursor: Some("fixture-continuation".into()),
        }),
        error: None,
        retryable: false,
    };
    assert!(complete_latency_page(&valid));
    for case in ["failed", "missing", "empty", "short", "duplicate", "cursor", "revision", "resource", "source", "item_revision"] {
        let mut invalid = valid.clone();
        match case {
            "failed" => invalid.ok = false,
            "missing" => invalid.data = None,
            "empty" => invalid.data.as_mut().unwrap().items.clear(),
            "short" => { invalid.data.as_mut().unwrap().items.pop(); }
            "duplicate" => {
                let page = invalid.data.as_mut().unwrap();
                page.items[1].resource = page.items[0].resource.clone();
            }
            "cursor" => invalid.data.as_mut().unwrap().next_cursor = None,
            "revision" => invalid.data.as_mut().unwrap().source_revision.clear(),
            "resource" => invalid.data.as_mut().unwrap().items[0].resource.clear(),
            "source" => invalid.data.as_mut().unwrap().items[0].source = "unsupported".into(),
            "item_revision" => invalid.data.as_mut().unwrap().items[0].source_revision.clear(),
            _ => unreachable!(),
        }
        assert!(!complete_latency_page(&invalid), "reject {case} latency evidence");
    }
}

fn complete_latency_page(response: &DesktopV2KnowledgeSearchCommandResponse) -> bool {
    if !response.ok { return false; }
    let Some(page) = &response.data else { return false; };
    page.items.len() == 20
        && !page.source_revision.trim().is_empty()
        && page.next_cursor.as_ref().is_some_and(|cursor| !cursor.trim().is_empty())
        && page.items.iter().all(|item| {
            !item.resource.trim().is_empty()
                && !item.title.trim().is_empty()
                && !item.citation.trim().is_empty()
                && !item.source_revision.trim().is_empty()
                && matches!(item.source.as_str(), "document" | "asset_metadata")
        })
        && page.items.iter().map(|item| &item.resource)
            .collect::<std::collections::HashSet<_>>().len() == 20
}

struct TempRoot {
    path: PathBuf,
}

impl TempRoot {
    fn new() -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let sequence = NEXT_TEMP_ROOT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "cabinet-v2-search-{}-{nonce}-{sequence}",
            std::process::id()
        ));
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}
