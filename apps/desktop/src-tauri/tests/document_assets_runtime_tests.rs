use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use cabinet_adapters::durable_asset_association_catalog::DurableAssetAssociationCatalog;
use cabinet_adapters::durable_asset_metadata_catalog::DurableAssetMetadataCatalog;
use cabinet_adapters::durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository;
use cabinet_adapters::durable_local_graph_projection::DurableLocalGraphProjectionStore;
use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
use cabinet_desktop_shell::{
    DesktopAssetDetailRequestDto, DesktopAssetLinkRequestDto, DesktopAssetSearchRequestDto,
    DesktopAssetSearchRuntime, DesktopAssetUnlinkRequestDto, DesktopDocumentAssetsRuntime,
    DesktopDocumentAuthoringRequestDto, DesktopDocumentAuthoringRuntime,
    DesktopLocalCommandPayloadDto, DesktopLocalCommandRequestDto, DesktopProjectionRuntime,
    DesktopWorkspaceAssetsRequestDto,
};
use cabinet_domain::asset_original_deletion_operation::{
    AssetOriginalDeletionOperation, AssetOriginalDeletionOperationId, AssetOriginalDeletionState,
};
use cabinet_domain::graph::GraphEdgeKind;
use cabinet_platform::fts5_search_index::Fts5SearchIndex;
use cabinet_ports::asset_original_deletion_operation_repository::AssetOriginalDeletionOperationRepository;
use cabinet_ports::asset_search_index::AssetSearchProjectionWriter;
use cabinet_ports::graph_projection::GraphProjectionStore;
use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;

#[test]
fn direct_unlink_of_unlinked_asset_leaves_complete_empty_current_metadata() {
    use cabinet_adapters::local_current_asset_reference_reader::LocalCurrentAssetReferenceReader;
    use cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReader;
    let temp = TempRoot::new("legacy-no-change-empty-current");
    seed_document(&temp.path);
    let asset = seed_text_asset_with_object(&temp.path, b"unlinked attachment fixture");
    let runtime = DesktopDocumentAssetsRuntime::new(temp.path.clone(), 10 * 1024 * 1024).unwrap();
    let response = runtime.unlink(DesktopAssetUnlinkRequestDto {
        workspace_id: "workspace-1".into(),
        document_id: "doc-1".into(),
        asset_id: asset.as_str().into(),
    });
    assert!(response.ok && !response.removed, "{response:?}");
    drop(runtime);
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let claims = LocalWorkspaceMutationClaim::new(temp.path.clone());
    let _lease = claims.acquire(&workspace).unwrap();
    let counts = LocalCurrentAssetReferenceReader::new(temp.path.clone())
        .read_current_reference_counts(&workspace, &asset)
        .expect("legacy no-change must still materialize complete Known-empty current metadata");
    assert_eq!(counts.document_references(), 0);
}

#[test]
fn direct_asset_link_blocks_reserved_old_reference_before_reprojection() {
    let temp = TempRoot::new("reserved-old-reference");
    seed_document(&temp.path);
    seed_asset(&temp.path);
    let other = seed_text_asset_with_object(&temp.path, b"new unrelated attachment");
    reserve_original(&temp.path, 'a');
    // Allocate the empty OS lock file before measuring canonical no-write effects.
    let document_lock = cabinet_adapters::local_document_mutation_lock::LocalDocumentMutationLock::new(temp.path.clone());
    drop(document_lock.acquire(&WorkspaceId::new("workspace-1").unwrap(), &DocumentId::new("doc-1").unwrap()).unwrap());
    let before = asset_mutation_snapshot(&temp.path);
    let runtime = DesktopDocumentAssetsRuntime::new(temp.path.clone(), 10 * 1024 * 1024).unwrap();
    let response = runtime.link(DesktopAssetLinkRequestDto {
        workspace_id: "workspace-1".into(),
        document_id: "doc-1".into(),
        asset_id: other.as_str().into(),
        label: "New attachment".into(),
    });
    assert_eq!(
        response.error_code.as_deref(),
        Some("workspace_asset_mutation.asset_reserved")
    );
    assert!(!response.ok && !response.linked && response.retryable);
    assert_eq!(asset_mutation_snapshot(&temp.path), before);
}

#[test]
fn direct_asset_link_unlink_matches_complete_current_references_after_restart() {
    use cabinet_adapters::local_current_asset_reference_reader::LocalCurrentAssetReferenceReader;
    use cabinet_adapters::local_version_store::LocalVersionStore;
    use cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReader;
    use cabinet_ports::version_store::{HistoryPageRequest, VersionStore};

    let temp = TempRoot::new("direct-current-coherence");
    seed_document(&temp.path);
    prepare_app_bootstrap(&temp.path);
    let authoring =
        DesktopDocumentAuthoringRuntime::new(temp.path.clone(), 10 * 1024 * 1024).unwrap();
    let updated = authoring.execute(DesktopDocumentAuthoringRequestDto::Update {
        workspace_id: "workspace-1".into(),
        document_id: "doc-1".into(),
        body: "raw body\nupdated".into(),
        version_id: "version-2".into(),
        snapshot_ref: "snapshot-2".into(),
        author: "local-user".into(),
        summary: "Legacy second revision".into(),
        expected_version_id: "version-1".into(),
    });
    assert!(updated.ok, "{updated:?}");
    drop(authoring);
    let asset = seed_text_asset_with_object(&temp.path, b"canonical attachment fixture");
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let legacy_before = asset_mutation_snapshot(&temp.path)
        .into_iter()
        .filter(|(path, _)| {
            path.starts_with("authoring-versions") || path.starts_with("authoring-current-version")
        })
        .collect::<std::collections::BTreeMap<_, _>>();
    let runtime = DesktopDocumentAssetsRuntime::new(temp.path.clone(), 10 * 1024 * 1024).unwrap();
    let linked = runtime.link(DesktopAssetLinkRequestDto {
        workspace_id: workspace.as_str().to_string(),
        document_id: "doc-1".to_string(),
        asset_id: asset.as_str().to_string(),
        label: "Canonical fixture".to_string(),
    });
    assert!(linked.ok && linked.linked, "{linked:?}");
    let repeated = runtime.link(DesktopAssetLinkRequestDto {
        workspace_id: workspace.as_str().to_string(),
        document_id: "doc-1".to_string(),
        asset_id: asset.as_str().to_string(),
        label: "Canonical fixture".to_string(),
    });
    assert!(repeated.ok && !repeated.linked);
    drop(runtime);

    let claims = LocalWorkspaceMutationClaim::new(temp.path.clone());
    let lease = claims.acquire(&workspace).unwrap();
    let counts = LocalCurrentAssetReferenceReader::new(temp.path.clone())
        .read_current_reference_counts(&workspace, &asset)
        .expect("direct link must keep canonical revision/Ready marker/association coherent");
    assert_eq!(counts.document_references(), 1);
    drop(lease);

    let reopened = DesktopDocumentAssetsRuntime::new(temp.path.clone(), 10 * 1024 * 1024).unwrap();
    let unlinked = reopened.unlink(DesktopAssetUnlinkRequestDto {
        workspace_id: workspace.as_str().to_string(),
        document_id: "doc-1".to_string(),
        asset_id: asset.as_str().to_string(),
    });
    assert!(unlinked.ok && unlinked.removed, "{unlinked:?}");
    let repeated = reopened.unlink(DesktopAssetUnlinkRequestDto {
        workspace_id: workspace.as_str().to_string(),
        document_id: "doc-1".to_string(),
        asset_id: asset.as_str().to_string(),
    });
    assert!(repeated.ok && !repeated.removed);
    drop(reopened);
    let _lease = claims.acquire(&workspace).unwrap();
    let counts = LocalCurrentAssetReferenceReader::new(temp.path.clone())
        .read_current_reference_counts(&workspace, &asset)
        .expect("direct unlink must retain a coherent current snapshot");
    assert_eq!(counts.document_references(), 0);
    assert!(
        DurableAssetMetadataCatalog::new(temp.path.clone())
            .get(&workspace, &asset)
            .unwrap()
            .is_some()
    );
    let versions = LocalVersionStore::with_body_policy(
        temp.path.join("document-versions"),
        cabinet_domain::document::DocumentBodyPolicy::new(10 * 1024 * 1024).unwrap(),
    );
    let document = DocumentId::new("doc-1").unwrap();
    let history = versions
        .list_history(
            &workspace,
            &document,
            HistoryPageRequest::first(100).unwrap(),
        )
        .unwrap();
    assert_eq!(
        history.entries().len(),
        4,
        "legacy create/update plus link/unlink only; retries append nothing"
    );
    for entry in history.entries() {
        let snapshot = versions
            .get_version_snapshot(&workspace, &document, entry.version_id())
            .unwrap()
            .unwrap();
        let expected_body = if entry.version_id().as_str() == "version-1" {
            "raw body"
        } else {
            "raw body\nupdated"
        };
        assert_eq!(snapshot.body().as_str(), expected_body);
    }
    let legacy_after = asset_mutation_snapshot(&temp.path)
        .into_iter()
        .filter(|(path, _)| {
            path.starts_with("authoring-versions") || path.starts_with("authoring-current-version")
        })
        .collect::<std::collections::BTreeMap<_, _>>();
    assert_eq!(
        legacy_after, legacy_before,
        "legacy history/pointer bytes are immutable"
    );
}

#[test]
fn native_asset_link_and_unlink_pending_target_are_no_write_guards() {
    let temp = TempRoot::new("pending-target");
    seed_document_id(&temp.path, "doc-1");
    seed_document_id(&temp.path, "doc-2");
    seed_asset(&temp.path);
    reserve_original(&temp.path, 'a');
    let before = asset_mutation_snapshot(&temp.path);
    let runtime = DesktopDocumentAssetsRuntime::new(temp.path.clone(), 10 * 1024 * 1024).unwrap();
    let linked = runtime.link(asset_link_request("doc-2"));
    let unlinked = runtime.unlink(asset_unlink_request("doc-1"));
    assert!(!linked.ok && !linked.linked, "{linked:?}");
    assert!(!unlinked.ok && !unlinked.removed, "{unlinked:?}");
    assert_eq!(
        linked.error_code.as_deref(),
        Some("workspace_asset_mutation.asset_reserved")
    );
    assert_eq!(
        unlinked.error_code.as_deref(),
        Some("workspace_asset_mutation.asset_reserved")
    );
    assert!(linked.retryable && unlinked.retryable);
    assert_eq!(asset_mutation_snapshot(&temp.path), before);
    assert!(
        LocalWorkspaceMutationClaim::new(temp.path.clone())
            .acquire(&WorkspaceId::new("workspace-1").unwrap())
            .is_ok()
    );
}

#[test]
fn native_asset_claim_conflict_precedes_journal_reads_and_canonical_mutation() {
    let temp = TempRoot::new("workspace-claim-conflict");
    seed_document_id(&temp.path, "doc-1");
    seed_document_id(&temp.path, "doc-2");
    seed_asset(&temp.path);
    let unreadable_records = temp.path.join("operations/asset-original-deletion/records");
    fs::write(&unreadable_records, b"must not inspect reservation records while Root is busy").unwrap();
    let before = asset_mutation_snapshot(&temp.path);
    let claim = LocalWorkspaceMutationClaim::new(temp.path.clone());
    let lease = claim
        .acquire(&WorkspaceId::new("workspace-1").unwrap())
        .unwrap();
    let runtime = DesktopDocumentAssetsRuntime::new(temp.path.clone(), 10 * 1024 * 1024).unwrap();
    let linked = runtime.link(asset_link_request("doc-2"));
    let unlinked = runtime.unlink(asset_unlink_request("doc-1"));
    assert_eq!(
        linked.error_code.as_deref(),
        Some("workspace_mutation_claim.conflict")
    );
    assert_eq!(
        unlinked.error_code.as_deref(),
        Some("workspace_mutation_claim.conflict")
    );
    assert!(!linked.ok && !unlinked.ok && linked.retryable && unlinked.retryable);
    assert_eq!(fs::read(&unreadable_records).unwrap(), b"must not inspect reservation records while Root is busy");
    assert_eq!(asset_mutation_snapshot(&temp.path), before);
    drop(lease);
    // Release alone cannot repair deliberately corrupt evidence. Restore the exact
    // synthetic namespace before checking that the same request can succeed.
    fs::remove_file(&unreadable_records).unwrap();
    let retried = runtime.link(asset_link_request("doc-2"));
    assert!(retried.ok, "{retried:?}");
}

#[test]
fn native_asset_unrelated_pending_reservation_keeps_link_unlink_functional() {
    let temp = TempRoot::new("unrelated-reservation");
    seed_document_id(&temp.path, "doc-1");
    seed_document_id(&temp.path, "doc-2");
    seed_asset(&temp.path);
    reserve_original(&temp.path, 'b');
    let runtime = DesktopDocumentAssetsRuntime::new(temp.path.clone(), 10 * 1024 * 1024).unwrap();
    assert!(runtime.link(asset_link_request("doc-2")).ok);
    assert!(runtime.unlink(asset_unlink_request("doc-2")).ok);
    assert_eq!(
        DurableAssetOriginalDeletionOperationRepository::new(temp.path.clone())
            .list_active(&WorkspaceId::new("workspace-1").unwrap(), 10)
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn native_asset_corrupt_reservation_has_safe_error_no_write_and_releases_claim() {
    let temp = TempRoot::new("corrupt-reservation");
    seed_document_id(&temp.path, "doc-1");
    seed_document_id(&temp.path, "doc-2");
    seed_asset(&temp.path);
    reserve_original(&temp.path, 'b');
    let records = temp.path.join("operations/asset-original-deletion/records");
    let workspace = fs::read_dir(records)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let record = fs::read_dir(workspace)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    fs::write(record, "private-corrupt-reservation").unwrap();
    let before = asset_mutation_snapshot(&temp.path);
    let runtime = DesktopDocumentAssetsRuntime::new(temp.path.clone(), 10 * 1024 * 1024).unwrap();
    let linked = runtime.link(asset_link_request("doc-2"));
    let unlinked = runtime.unlink(asset_unlink_request("doc-1"));
    assert_eq!(
        linked.error_code.as_deref(),
        Some("asset_original_deletion_repository.corrupted")
    );
    assert_eq!(
        unlinked.error_code.as_deref(),
        Some("asset_original_deletion_repository.corrupted")
    );
    assert!(!linked.ok && !unlinked.ok && !linked.retryable && !unlinked.retryable);
    let public =
        serde_json::to_string(&linked).unwrap() + &serde_json::to_string(&unlinked).unwrap();
    assert!(
        !public.contains("private-corrupt")
            && !public.contains(temp.path.to_string_lossy().as_ref())
    );
    assert_eq!(asset_mutation_snapshot(&temp.path), before);
    assert!(
        LocalWorkspaceMutationClaim::new(temp.path.clone())
            .acquire(&WorkspaceId::new("workspace-1").unwrap())
            .is_ok()
    );
}

fn asset_link_request(document: &str) -> DesktopAssetLinkRequestDto {
    DesktopAssetLinkRequestDto {
        workspace_id: "workspace-1".into(),
        document_id: document.into(),
        asset_id: "a".repeat(64),
        label: "Fixture".into(),
    }
}
fn asset_unlink_request(document: &str) -> DesktopAssetUnlinkRequestDto {
    DesktopAssetUnlinkRequestDto {
        workspace_id: "workspace-1".into(),
        document_id: document.into(),
        asset_id: "a".repeat(64),
    }
}
fn reserve_original(root: &PathBuf, asset: char) {
    let operation = AssetOriginalDeletionOperation::restore(
        AssetOriginalDeletionOperationId::new("fixture-original-delete").unwrap(),
        WorkspaceId::new("workspace-1").unwrap(),
        AssetId::from_sha256_hex(&asset.to_string().repeat(64)).unwrap(),
        1,
        AssetOriginalDeletionState::Reserving,
        None,
    )
    .unwrap();
    DurableAssetOriginalDeletionOperationRepository::new(root.clone())
        .reserve(operation)
        .unwrap();
}
fn asset_mutation_snapshot(root: &PathBuf) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
    let mut pending = vec![root.clone()];
    let mut files = std::collections::BTreeMap::new();
    while let Some(path) = pending.pop() {
        for entry in fs::read_dir(path).unwrap() {
            let entry = entry.unwrap();
            if entry.file_name() == "workspace-mutation-locks" {
                continue;
            }
            if entry.file_type().unwrap().is_dir() {
                pending.push(entry.path());
            } else {
                files.insert(
                    entry.path().strip_prefix(root).unwrap().to_path_buf(),
                    fs::read(entry.path()).unwrap(),
                );
            }
        }
    }
    files
}

#[test]
fn native_workspace_asset_page_and_existing_link_survive_restart() {
    let temp = TempRoot::new("workspace-link");
    seed_document_id(&temp.path, "doc-1");
    seed_document_id(&temp.path, "doc-2");
    seed_asset(&temp.path);
    let runtime =
        DesktopDocumentAssetsRuntime::new(temp.path.clone(), 10 * 1024 * 1024).expect("runtime");

    let page = runtime.list_workspace(DesktopWorkspaceAssetsRequestDto {
        workspace_id: "workspace-1".into(),
        cursor: None,
        limit: 25,
    });
    assert!(page.ok, "page={page:?}");
    let data = page.data.expect("page data");
    assert_eq!(data.assets.len(), 1);
    assert_eq!(data.assets[0].file_name, "spec.pdf");
    assert!(data.next_cursor.is_none());

    let linked = runtime.link(DesktopAssetLinkRequestDto {
        workspace_id: "workspace-1".into(),
        document_id: "doc-2".into(),
        asset_id: "a".repeat(64),
        label: "Spec for doc 2".into(),
    });
    assert!(linked.ok, "link={linked:?}");
    assert!(linked.linked);
    assert_eq!(linked.reference_count, 2);

    let restarted =
        DesktopDocumentAssetsRuntime::new(temp.path.clone(), 10 * 1024 * 1024).expect("restart");
    let doc_two = restarted.execute(request("doc-2"));
    assert!(doc_two.ok, "doc two={doc_two:?}");
    assert_eq!(doc_two.data.expect("doc two data").assets.len(), 1);
    let detail = restarted.detail(DesktopAssetDetailRequestDto {
        workspace_id: "workspace-1".into(),
        asset_id: "a".repeat(64),
    });
    assert_eq!(detail.data.expect("detail").reference_count, 2);
}
use cabinet_domain::asset::{
    AssetAssociation, AssetCatalogRecord, AssetExtractionStatus, AssetFileName, AssetId,
    AssetMediaType, AssetMetadata, AssetPreviewCapability,
};
use cabinet_domain::document::DocumentId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::asset_association_catalog::AssetAssociationCatalog;
use cabinet_ports::asset_external_open::{AssetExternalOpenError, AssetExternalOpener};
use cabinet_ports::asset_metadata_catalog::AssetMetadataCatalog;
use sha2::{Digest, Sha256};

#[test]
fn native_document_assets_runtime_returns_durable_safe_metadata() {
    let temp = TempRoot::new("ready");
    seed_document(&temp.path);
    seed_asset(&temp.path);
    let runtime =
        DesktopDocumentAssetsRuntime::new(temp.path.clone(), 10 * 1024 * 1024).expect("runtime");

    let response = runtime.execute(request("doc-1"));
    let json = serde_json::to_string(&response).expect("json");

    assert!(response.ok);
    let data = response.data.expect("data");
    assert_eq!(data.assets.len(), 1);
    assert_eq!(data.assets[0].file_name, "spec.pdf");
    assert!(json.contains("\"queryName\":\"list-document-assets\""));
    assert!(!json.contains("raw body"));
    assert!(!json.contains(&temp.path.display().to_string()));
}

#[test]
fn native_asset_preview_returns_bounded_matching_content_without_storage_path() {
    let temp = TempRoot::new("bounded-preview");
    let content = b"safe preview";
    let asset_id = seed_text_asset_with_object(&temp.path, content);
    let runtime = DesktopDocumentAssetsRuntime::with_preview_limit(
        temp.path.clone(),
        10 * 1024 * 1024,
        content.len() + 1,
    )
    .expect("runtime");

    let preview = runtime.preview(DesktopAssetDetailRequestDto {
        workspace_id: "workspace-1".into(),
        asset_id: asset_id.as_str().into(),
    });

    assert!(preview.ok, "preview={preview:?}");
    let data = preview.data.as_ref().expect("preview data");
    assert_eq!(data.asset_id, asset_id.as_str());
    assert_eq!(data.capability, "text");
    assert_eq!(data.presentation, "text");
    assert_eq!(data.content.as_deref(), Some("safe preview"));
    let serialized = serde_json::to_string(&preview).expect("serialized preview");
    assert!(!serialized.contains(temp.path.to_string_lossy().as_ref()));
    assert!(!serialized.contains("assets/objects"));
}

#[test]
fn native_asset_preview_rejects_content_over_runtime_bound() {
    let temp = TempRoot::new("oversized-preview");
    let asset_id = seed_text_asset_with_object(&temp.path, b"too many bytes");
    let runtime =
        DesktopDocumentAssetsRuntime::with_preview_limit(temp.path.clone(), 10 * 1024 * 1024, 4)
            .expect("runtime");

    let preview = runtime.preview(DesktopAssetDetailRequestDto {
        workspace_id: "workspace-1".into(),
        asset_id: asset_id.as_str().into(),
    });

    assert!(!preview.ok, "preview={preview:?}");
    assert_eq!(
        preview.error_code.as_deref(),
        Some("asset_preview.too_large")
    );
    assert!(!preview.retryable);
    assert!(preview.data.is_none());
}

#[test]
fn native_asset_search_runtime_finds_metadata_without_exposing_root_path() {
    let temp = TempRoot::new("asset-search");
    let catalog_record = seed_asset(&temp.path);
    let record = AssetCatalogRecord::new(
        AssetMetadata::new(
            catalog_record.metadata().id().clone(),
            AssetFileName::new("projection-only.pdf").expect("file"),
            AssetMediaType::new("application/pdf").expect("media"),
            42,
        )
        .expect("metadata"),
        1,
        AssetPreviewCapability::Pdf,
        AssetExtractionStatus::NotRequested,
    )
    .expect("projection record");
    let mut index = Fts5SearchIndex::open(&temp.path.join("search-projection.sqlite"))
        .expect("selected search projection");
    index
        .upsert_asset_projection(&WorkspaceId::new("workspace-1").expect("workspace"), record)
        .expect("asset projection");
    let runtime = DesktopAssetSearchRuntime::new(temp.path.clone()).expect("runtime");

    let response = runtime.execute(DesktopAssetSearchRequestDto {
        workspace_id: "workspace-1".into(),
        text: "projection-only".into(),
        limit: 10,
    });
    let json = serde_json::to_string(&response).expect("json");

    assert!(response.ok, "response={response:?}");
    let data = response.data.expect("data");
    assert_eq!(data.query_name, "search-assets");
    assert_eq!(data.workspace_id, "workspace-1");
    assert_eq!(data.results.len(), 1);
    assert_eq!(data.results[0].file_name, "projection-only.pdf");
    assert_eq!(data.results[0].media_type, "application/pdf");
    assert!(!json.contains(&temp.path.display().to_string()));
}

#[test]
fn native_document_assets_runtime_returns_empty_missing_and_corrupt_states() {
    let temp = TempRoot::new("states");
    seed_document(&temp.path);
    let runtime =
        DesktopDocumentAssetsRuntime::new(temp.path.clone(), 10 * 1024 * 1024).expect("runtime");
    let empty = runtime.execute(request("doc-1"));
    let missing = runtime.execute(request("missing-doc"));
    assert!(empty.ok);
    assert!(empty.data.expect("empty").assets.is_empty());
    assert_eq!(
        missing.error_code.as_deref(),
        Some("asset_query.document_not_found")
    );

    seed_asset(&temp.path);
    let asset_id = "a".repeat(64);
    let path = temp
        .path
        .join("assets/metadata")
        .join(hex("workspace-1"))
        .join(format!("{asset_id}.asset"));
    fs::create_dir_all(path.parent().expect("parent")).expect("dir");
    fs::write(path, "private-corrupt-metadata\n").expect("corrupt");
    let corrupt = runtime.execute(request("doc-1"));
    assert_eq!(
        corrupt.error_code.as_deref(),
        Some("asset_metadata.corrupted")
    );
    assert!(!format!("{corrupt:?}").contains("private-corrupt-metadata"));
}

#[cfg(unix)]
#[test]
fn native_asset_queries_reject_invalid_association_authority_after_reopen() {
    for case in ["dangling", "redirect", "mismatch"] {
        let temp = TempRoot::new(case);
        seed_document(&temp.path);
        seed_document_id(&temp.path, "doc-2");
        seed_asset(&temp.path);
        let namespace = temp.path.join("assets/associations").join(hex("workspace-1"));
        let path = namespace.join("by-asset").join("a".repeat(64)).join(format!("{}.link", hex("doc-1")));
        let target = temp.path.join("owned-native-target");
        let readback = match case {
            "dangling" => {
                fs::remove_file(&path).unwrap();
                std::os::unix::fs::symlink(&target, &path).unwrap();
                path.clone()
            }
            "redirect" => {
                fs::rename(&namespace, &target).unwrap();
                std::os::unix::fs::symlink(&target, &namespace).unwrap();
                target.join("by-asset").join("a".repeat(64)).join(format!("{}.link", hex("doc-1")))
            }
            "mismatch" => {
                let workspace = WorkspaceId::new("workspace-1").unwrap();
                let asset = AssetId::from_sha256_hex(&"a".repeat(64)).unwrap();
                DurableAssetAssociationCatalog::new(temp.path.clone()).link(&workspace,
                    AssetAssociation::new(asset, DocumentId::new("doc-2").unwrap(), "Other").unwrap(),
                ).unwrap();
                let other = path.parent().unwrap().join(format!("{}.link", hex("doc-2")));
                fs::write(&path, fs::read(other).unwrap()).unwrap();
                path.clone()
            }
            _ => unreachable!(),
        };
        let before = fs::read(&readback).ok();
        for _ in 0..2 {
            let runtime = DesktopDocumentAssetsRuntime::new(temp.path.clone(), 10 * 1024 * 1024).unwrap();
            let list = runtime.execute(request("doc-1"));
            let detail = runtime.detail(DesktopAssetDetailRequestDto {
                workspace_id: "workspace-1".into(), asset_id: "a".repeat(64),
            });
            assert!(!list.ok && list.data.is_none(), "case={case} list={list:?}");
            assert!(!detail.ok && detail.data.is_none(), "case={case} detail={detail:?}");
            assert_eq!(list.error_code.as_deref(), Some("asset_association.corrupted"));
            assert_eq!(detail.error_code.as_deref(), Some("asset_association.corrupted"));
            assert!(!format!("{list:?}{detail:?}").contains("owned-native-target"));
            assert_eq!(fs::read(&readback).ok(), before);
            if case == "dangling" {
                assert!(fs::symlink_metadata(&path).unwrap().file_type().is_symlink());
                assert!(!target.exists());
            }
        }
    }
}

#[test]
fn native_asset_detail_and_unlink_return_capability_and_durable_readback() {
    let temp = TempRoot::new("detail-unlink");
    seed_document(&temp.path);
    seed_asset(&temp.path);
    let object_path = temp
        .path
        .join("assets/objects")
        .join(hex("workspace-1"))
        .join("aa")
        .join(format!("{}.bin", "a".repeat(64)));
    fs::create_dir_all(object_path.parent().expect("object parent")).expect("object dir");
    fs::write(&object_path, b"synthetic-source-bytes").expect("object bytes");
    let original_bytes = fs::read(&object_path).expect("original bytes");
    let runtime =
        DesktopDocumentAssetsRuntime::new(temp.path.clone(), 10 * 1024 * 1024).expect("runtime");

    let detail = runtime.detail(DesktopAssetDetailRequestDto {
        workspace_id: "workspace-1".into(),
        asset_id: "a".repeat(64),
    });
    assert!(detail.ok, "detail={detail:?}");
    let data = detail.data.expect("detail data");
    assert_eq!(data.preview_capability, "pdf");
    assert_eq!(data.extraction_status, "not_requested");
    assert_eq!(data.version, 1);
    assert_eq!(data.reference_count, 1);

    let unlinked = runtime.unlink(DesktopAssetUnlinkRequestDto {
        workspace_id: "workspace-1".into(),
        document_id: "doc-1".into(),
        asset_id: "a".repeat(64),
    });
    assert!(unlinked.ok);
    assert!(unlinked.removed);
    assert_eq!(unlinked.remaining_references, 0);
    let restarted =
        DesktopDocumentAssetsRuntime::new(temp.path.clone(), 10 * 1024 * 1024).expect("restart");
    assert!(
        restarted
            .execute(request("doc-1"))
            .data
            .expect("readback")
            .assets
            .is_empty()
    );
    assert!(
        restarted
            .detail(DesktopAssetDetailRequestDto {
                workspace_id: "workspace-1".into(),
                asset_id: "a".repeat(64),
            })
            .ok
    );
    assert_eq!(
        fs::read(&object_path).expect("source survives unlink and restart"),
        original_bytes,
        "unlink must not perform explicit original-object removal, even when the last reference is gone"
    );
}

#[test]
fn native_external_open_response_contains_no_internal_path() {
    let temp = TempRoot::new("external-open");
    seed_asset(&temp.path);
    let opener = Arc::new(RecordingExternalOpener::default());
    let runtime = DesktopDocumentAssetsRuntime::with_preview_limit_and_opener(
        temp.path.clone(),
        10 * 1024 * 1024,
        2 * 1024 * 1024,
        opener.clone(),
    )
    .expect("runtime");

    let response = runtime.open_external(DesktopAssetDetailRequestDto {
        workspace_id: "workspace-1".into(),
        asset_id: "a".repeat(64),
    });
    let json = serde_json::to_string(&response).expect("json");

    assert!(response.ok);
    assert!(response.opened);
    assert_eq!(
        opener.calls.lock().expect("calls").as_slice(),
        &[("workspace-1".into(), "a".repeat(64), "spec.pdf".into())]
    );
    assert!(!json.contains(&temp.path.display().to_string()));
    assert!(!json.contains("path"));
}

#[derive(Default)]
struct RecordingExternalOpener {
    calls: Mutex<Vec<(String, String, String)>>,
}

impl AssetExternalOpener for RecordingExternalOpener {
    fn open(
        &self,
        workspace: &WorkspaceId,
        asset: &AssetId,
        file_name: &AssetFileName,
    ) -> Result<(), AssetExternalOpenError> {
        self.calls.lock().expect("calls").push((
            workspace.as_str().into(),
            asset.as_str().into(),
            file_name.as_str().into(),
        ));
        Ok(())
    }
}

#[test]
fn native_asset_link_and_unlink_reindex_graph_attachment_edge_across_restart() {
    let temp = TempRoot::new("graph-association");
    seed_document_id(&temp.path, "doc-1");
    seed_document_id(&temp.path, "doc-2");
    // Projection admission now requires original bytes for the complete current
    // physical/canonical asset scope, not metadata-only association fixtures.
    let asset = seed_text_asset_with_object(&temp.path, b"synthetic graph attachment original");
    DurableAssetAssociationCatalog::new(temp.path.clone()).link(
        &WorkspaceId::new("workspace-1").unwrap(),
        AssetAssociation::new(asset.clone(), DocumentId::new("doc-1").unwrap(), "Spec").unwrap(),
    ).unwrap();
    let assets =
        DesktopDocumentAssetsRuntime::new(temp.path.clone(), 10 * 1024 * 1024).expect("assets");

    let linked = assets.link(DesktopAssetLinkRequestDto {
        workspace_id: "workspace-1".into(),
        document_id: "doc-2".into(),
        asset_id: asset.as_str().to_string(),
        label: "Graph fixture".into(),
    });
    assert!(linked.ok, "linked={linked:?}");

    let projection = DesktopProjectionRuntime::new(temp.path.clone(), 10 * 1024 * 1024, 20, 3)
        .expect("projection");
    let projected = projection.run_once();
    assert!(projected.ok, "projected={projected:?}");
    assert_eq!(attachment_edge_count(&temp.path, "doc-2"), 1);

    let unlinked = assets.unlink(DesktopAssetUnlinkRequestDto {
        workspace_id: "workspace-1".into(),
        document_id: "doc-2".into(),
        asset_id: asset.as_str().to_string(),
    });
    assert!(unlinked.ok, "unlinked={unlinked:?}");
    let reprojected = projection.run_once();
    assert!(reprojected.ok, "reprojected={reprojected:?}");
    assert_eq!(attachment_edge_count(&temp.path, "doc-2"), 0);

    drop(projection);
    let restarted =
        DesktopProjectionRuntime::new(temp.path.clone(), 10 * 1024 * 1024, 20, 3).expect("restart");
    assert!(restarted.run_once().ok);
    assert_eq!(attachment_edge_count(&temp.path, "doc-2"), 0);
}

fn attachment_edge_count(root: &PathBuf, document_id: &str) -> usize {
    DurableLocalGraphProjectionStore::new(root.clone())
        .get_projection(
            &WorkspaceId::new("workspace-1").expect("workspace"),
            &DocumentId::new(document_id).expect("document"),
        )
        .expect("graph read")
        .expect("graph projection")
        .graph()
        .edges()
        .iter()
        .filter(|edge| edge.kind() == GraphEdgeKind::AttachmentReference)
        .count()
}

fn request(document_id: &str) -> DesktopLocalCommandRequestDto {
    DesktopLocalCommandRequestDto {
        command_name: "list_document_assets".to_string(),
        payload: DesktopLocalCommandPayloadDto::DocumentIdentity {
            workspace_id: "workspace-1".to_string(),
            document_id: document_id.to_string(),
        },
    }
}

fn seed_document(root: &PathBuf) {
    seed_document_id(root, "doc-1");
}

fn seed_document_id(root: &PathBuf, document_id: &str) {
    use cabinet_adapters::local_document_repository::LocalDocumentRepository;
    use cabinet_adapters::local_current_document_version_pointer::LocalCurrentDocumentVersionPointer;
    use cabinet_adapters::local_version_store::LocalVersionStore;
    use cabinet_domain::document::{DocumentBody, DocumentBodyPolicy, DocumentMetadata, DocumentPath, DocumentTitle};
    use cabinet_domain::version::{AttachmentSnapshotState, CurrentDocumentSnapshot, DocumentRevisionNumber, DocumentSnapshotRef, VersionAuthor, VersionEntry, VersionId, VersionSummary};
    use cabinet_ports::current_document_version::CurrentDocumentVersionPointerPort;
    use cabinet_ports::version_store::{VersionRecord, VersionSnapshot, VersionStore};
    use cabinet_ports::document_repository::{CurrentDocumentRecord, DocumentRepository};

    // Raw association fixtures model supported legacy Unknown metadata, not a new
    // canonical Known-empty document. Native Create now correctly creates the latter.
    let policy = DocumentBodyPolicy::new(10 * 1024 * 1024).unwrap();
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let document = DocumentId::new(document_id).unwrap();
    let version = VersionId::new("version-1").unwrap();
    let snapshot = DocumentSnapshotRef::new("snapshot-1").unwrap();
    let entry = VersionEntry::new(version.clone(), document.clone(), snapshot.clone(),
        VersionAuthor::new("local-user").unwrap(), VersionSummary::new("Legacy fixture").unwrap())
        .unwrap().with_created_at_epoch_ms(1).unwrap()
        .with_revision_number(DocumentRevisionNumber::new(1).unwrap()).unwrap();
    let record = VersionRecord::new(entry, VersionSnapshot::with_attachment_state(
        document.clone(), snapshot, DocumentBody::new("raw body", policy).unwrap(),
        AttachmentSnapshotState::legacy_unknown(),
    )).unwrap();
    LocalVersionStore::with_body_policy(root.join("authoring-versions"), policy)
        .append_version(&workspace, record.clone()).unwrap();
    LocalCurrentDocumentVersionPointer::new(root.join("authoring-current-version"))
        .compare_and_set_current_version(&workspace, &document, None, version).unwrap();
    let body = record.snapshot().body().clone();
    let metadata = DocumentMetadata::new(document.clone(), DocumentTitle::from_markdown_body(&body),
        DocumentPath::new(&format!("notes/{document_id}.md")).unwrap()).unwrap();
    LocalDocumentRepository::with_body_policy(root.join("authoring-current"), policy)
        .put_current(&workspace, CurrentDocumentRecord::new(metadata,
            CurrentDocumentSnapshot::new(document, body)).unwrap()).unwrap();
}

fn seed_asset(root: &PathBuf) -> AssetCatalogRecord {
    prepare_app_bootstrap(root);
    let id = AssetId::from_sha256_hex(&"a".repeat(64)).expect("id");
    let metadata = AssetMetadata::new(
        id.clone(),
        AssetFileName::new("spec.pdf").expect("file"),
        AssetMediaType::new("application/pdf").expect("media"),
        42,
    )
    .expect("metadata");
    let record = AssetCatalogRecord::new(
        metadata,
        1,
        AssetPreviewCapability::Pdf,
        AssetExtractionStatus::NotRequested,
    )
    .expect("record");
    DurableAssetMetadataCatalog::new(root.clone())
        .put(
            &WorkspaceId::new("workspace-1").expect("workspace"),
            record.clone(),
        )
        .expect("metadata");
    DurableAssetAssociationCatalog::new(root.clone())
        .link(
            &WorkspaceId::new("workspace-1").expect("workspace"),
            AssetAssociation::new(id, DocumentId::new("doc-1").expect("doc"), "Spec")
                .expect("association"),
        )
        .expect("association link");
    record
}

fn seed_text_asset_with_object(root: &PathBuf, bytes: &[u8]) -> AssetId {
    prepare_app_bootstrap(root);
    let hash = format!("{:x}", Sha256::digest(bytes));
    let asset_id = AssetId::from_sha256_hex(&hash).expect("content hash");
    let metadata = AssetMetadata::new(
        asset_id.clone(),
        AssetFileName::new("notes.txt").expect("file"),
        AssetMediaType::new("text/plain").expect("media"),
        bytes.len() as u64,
    )
    .expect("metadata");
    let record = AssetCatalogRecord::new(
        metadata,
        1,
        AssetPreviewCapability::Text,
        AssetExtractionStatus::NotRequested,
    )
    .expect("record");
    DurableAssetMetadataCatalog::new(root.to_path_buf())
        .put(&WorkspaceId::new("workspace-1").expect("workspace"), record)
        .expect("persist metadata");
    let object_path = root
        .join("assets/objects")
        .join(hex("workspace-1"))
        .join(&asset_id.as_str()[..2])
        .join(format!("{}.bin", asset_id.as_str()));
    fs::create_dir_all(object_path.parent().expect("object parent")).expect("object dir");
    fs::write(object_path, bytes).expect("object bytes");
    asset_id
}

// Mirror main.rs: legacy fixtures are migrated once before composing current-only runtimes.
fn prepare_app_bootstrap(root: &PathBuf) {
    cabinet_adapters::local_document_store_migration::LocalDocumentStoreMigration::new(
        root.clone(), cabinet_domain::document::DocumentBodyPolicy::new(10 * 1024 * 1024).unwrap(),
    ).execute().expect("synthetic app bootstrap");
}

fn hex(value: &str) -> String {
    value
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

struct TempRoot {
    path: PathBuf,
}
impl TempRoot {
    fn new(label: &str) -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "sponzey-phase012-assets-{label}-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("root");
        Self { path }
    }
}
impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}
