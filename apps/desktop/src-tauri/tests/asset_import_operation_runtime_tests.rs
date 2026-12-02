use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use cabinet_adapters::durable_asset_association_catalog::DurableAssetAssociationCatalog;
use cabinet_adapters::durable_asset_import_operation_repository::DurableAssetImportOperationRepository;
use cabinet_adapters::durable_asset_metadata_catalog::DurableAssetMetadataCatalog;
use cabinet_adapters::durable_asset_search_projection_recovery_repository::DurableAssetSearchProjectionRecoveryRepository;
use cabinet_adapters::durable_asset_search_projection_work_repository::DurableAssetSearchProjectionWorkRepository;
use cabinet_adapters::durable_local_graph_projection::DurableLocalGraphProjectionStore;
use cabinet_adapters::durable_projection_work_repository::DurableProjectionWorkRepository;
use cabinet_adapters::local_asset_preview_reader::LocalAssetPreviewReader;
use cabinet_adapters::local_asset_staging_writer::LocalAssetStagingWriter;
use cabinet_adapters::local_create_document_revision_runtime::{
    LOCAL_DOCUMENT_POINTER_ROOT, LOCAL_DOCUMENT_VERSION_ROOT,
};
use cabinet_adapters::local_current_document_revision_projection::LocalCurrentDocumentRevisionProjectionWriter;
use cabinet_adapters::local_current_document_version_pointer::LocalCurrentDocumentVersionPointer;
use cabinet_adapters::local_document_repository::LocalDocumentRepository;
use cabinet_adapters::local_imported_asset_document_revision_linker::LocalImportedAssetDocumentRevisionLinker;
use cabinet_adapters::local_mutate_document_attachments_runtime::LocalMutateDocumentAttachmentsRuntime;
use cabinet_adapters::local_version_store::{LocalVersionStore, VERSION_ATTACHMENTS_FILE};
use cabinet_desktop_shell::{
    DesktopAssetImportRequestDto, DesktopAssetImportSelectionRuntime, DesktopAssetSearchRequestDto,
    DesktopAssetSearchRuntime, DesktopDocumentAssetsRuntime, DesktopDocumentAuthoringRequestDto,
    DesktopDocumentAuthoringRuntime, DesktopInlineImageAssetImportRequestDto,
    DesktopLocalCommandPayloadDto, DesktopLocalCommandRequestDto, DesktopProjectionRuntime,
    DesktopRevisionGuardedAssetImportRequestDto, DesktopWorkspaceAssetsRequestDto,
};
use cabinet_domain::access_context::{AccessAudience, TrustedAccessContext};
use cabinet_domain::asset::{
    AssetAssociation, AssetCatalogRecord, AssetExtractionStatus, AssetFileName, AssetId,
    AssetMediaType, AssetMetadata, AssetPreviewCapability,
};
use cabinet_domain::asset_import_operation::{
    AssetImportEvent, AssetImportOperation, AssetImportOperationId, AssetImportState,
};
use cabinet_domain::document::{
    DocumentBody, DocumentBodyPolicy, DocumentId, DocumentMetadata, DocumentPath, DocumentTitle,
};
use cabinet_domain::graph::GraphEdgeKind;
use cabinet_domain::version::{
    AttachmentSnapshotState, CurrentDocumentSnapshot, DocumentRevisionNumber, DocumentSnapshotRef,
    VersionAuthor, VersionEntry, VersionId, VersionSummary,
};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_domain::{tool::ToolScope, user::UserId};
use cabinet_platform::fts5_search_index::Fts5SearchIndex;
use cabinet_ports::asset_association_catalog::AssetAssociationCatalog;
use cabinet_ports::asset_import_operation_repository::AssetImportOperationRepository;
use cabinet_ports::asset_metadata_catalog::AssetMetadataCatalog;
use cabinet_ports::asset_preview::AssetPreviewReader;
use cabinet_ports::asset_search_index::{AssetSearchIndex, AssetSearchQuery};
use cabinet_ports::asset_staging::AssetStagingWriter;
use cabinet_ports::current_document_version::CurrentDocumentVersionPointerPort;
use cabinet_ports::document_repository::{CurrentDocumentRecord, DocumentRepository};
use cabinet_ports::graph_projection::GraphProjectionStore;
use cabinet_ports::imported_asset_document_link::ImportedAssetDocumentLinkPort;
use cabinet_ports::knowledge_search::{
    KnowledgeSearchPort, KnowledgeSearchQuery, KnowledgeSourceKind,
};
use cabinet_ports::projection_work::ProjectionWorkRepository;
use cabinet_ports::version_store::{HistoryPageRequest, VersionStore};
use cabinet_usecases::asset_lifecycle::{RemoveAssetMetadataInput, RemoveAssetMetadataUsecase};
use cabinet_usecases::project_current_document_revision::{
    ProjectCurrentDocumentRevisionInput, ProjectCurrentDocumentRevisionUsecase,
};

#[test]
#[cfg(unix)]
fn revision_guarded_import_rejects_redirected_metadata_without_foreign_publication() {
    use std::os::unix::fs::symlink;
    use sha2::{Digest, Sha256};
    let root = temp_root("import-redirected-metadata");
    let foreign = temp_root("import-redirected-metadata-foreign");
    seed_revisioned_document(&root, "doc-revisioned");
    fs::create_dir_all(root.join("assets")).unwrap();
    assert!(!root.join("assets/metadata").exists());
    symlink(&foreign, root.join("assets/metadata")).unwrap();
    let selected_path = root.join("synthetic-selected.txt");
    let bytes = b"synthetic metadata authority fixture";
    let digest = format!("{:x}", Sha256::digest(bytes));
    fs::write(&selected_path, bytes).unwrap();
    let runtime = DesktopAssetImportSelectionRuntime::with_app_data_root_and_body_policy(
        root.clone(), "workspace-1", 4, DocumentBodyPolicy::new(10 * 1024 * 1024).unwrap(),
    ).unwrap();
    let selected = runtime.register_selected_paths(vec![selected_path]);
    let response = runtime.import_revision_guarded(DesktopRevisionGuardedAssetImportRequestDto {
        import: DesktopAssetImportRequestDto {
            workspace_id: "workspace-1".into(), document_id: "doc-revisioned".into(),
            handle: selected.data.unwrap().files[0].handle.clone(), label: "Synthetic".into(),
        },
        attachment_operation_id: "attachment-import-redirected-metadata".into(),
        expected_current_version_token: "version-graph-1".into(),
    });
    assert!(!response.ok, "metadata publication followed a foreign namespace: {response:?}");
    assert!(fs::read_dir(&foreign).unwrap().next().is_none(), "foreign root must stay untouched");
    assert!(!root.join("assets/objects").join(hex("workspace-1")).join(&digest[..2]).join(format!("{digest}.bin")).exists(),
        "invalid metadata namespace must be rejected before original publication");
    assert_eq!(LocalCurrentDocumentVersionPointer::new(root.join(LOCAL_DOCUMENT_POINTER_ROOT))
        .load_current_version(&WorkspaceId::new("workspace-1").unwrap(), &DocumentId::new("doc-revisioned").unwrap())
        .unwrap().unwrap().as_str(), "version-graph-1");
    assert!(DurableAssetAssociationCatalog::new(root).list_assets(
        &WorkspaceId::new("workspace-1").unwrap(), &DocumentId::new("doc-revisioned").unwrap(), 10,
    ).unwrap().is_empty());
}

#[test]
fn revision_guarded_import_does_not_republish_reserved_original_digest() {
    use cabinet_adapters::durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository;
    use cabinet_domain::asset_original_deletion_operation::{
        AssetOriginalDeletionOperation, AssetOriginalDeletionOperationId, AssetOriginalDeletionState,
    };
    use cabinet_ports::asset_original_deletion_operation_repository::AssetOriginalDeletionOperationRepository;
    use sha2::{Digest, Sha256};
    let root = temp_root("import-reserved-original");
    seed_revisioned_document(&root, "doc-revisioned");
    let bytes = b"reserved original fixture";
    let asset = AssetId::from_sha256_hex(&format!("{:x}", Sha256::digest(bytes))).unwrap();
    let selected_path = root.join("fixture.txt");
    fs::write(&selected_path, bytes).unwrap();
    let runtime = DesktopAssetImportSelectionRuntime::with_app_data_root_and_body_policy(
        root.clone(), "workspace-1", 4, DocumentBodyPolicy::new(10 * 1024 * 1024).unwrap(),
    ).unwrap();
    let selected = runtime.register_selected_paths(vec![selected_path]);
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    DurableAssetOriginalDeletionOperationRepository::new(root.clone()).reserve(
        AssetOriginalDeletionOperation::restore(
            AssetOriginalDeletionOperationId::new("fixture-original-delete").unwrap(),
            workspace.clone(), asset.clone(), 1, AssetOriginalDeletionState::Reserving, None,
        ).unwrap(),
    ).unwrap();
    let response = runtime.import_revision_guarded(DesktopRevisionGuardedAssetImportRequestDto {
        import: DesktopAssetImportRequestDto {
            workspace_id: "workspace-1".into(), document_id: "doc-revisioned".into(),
            handle: selected.data.unwrap().files[0].handle.clone(), label: "Fixture".into(),
        },
        attachment_operation_id: "attachment-import-reserved".into(),
        expected_current_version_token: "version-graph-1".into(),
    });
    assert!(!response.ok, "pending original was republished: {response:?}");
    assert!(DurableAssetMetadataCatalog::new(root.clone()).get(&workspace, &asset).unwrap().is_none());
    assert!(DurableAssetAssociationCatalog::new(root.clone())
        .list_assets(&workspace, &DocumentId::new("doc-revisioned").unwrap(), 10).unwrap().is_empty());
    assert!(LocalAssetPreviewReader::new(root).read(&workspace, &asset, 1024).is_err());
}

#[test]
fn revision_guarded_import_claim_conflict_prevents_publication_and_unrelated_reservation_allows_it() {
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;
    let root = temp_root("import-claim-and-independent");
    seed_revisioned_document(&root, "doc-revisioned");
    let selected_path = root.join("fixture.txt");
    fs::write(&selected_path, b"independent import fixture").unwrap();
    let runtime = DesktopAssetImportSelectionRuntime::with_app_data_root_and_body_policy(
        root.clone(), "workspace-1", 4, DocumentBodyPolicy::new(10 * 1024 * 1024).unwrap(),
    ).unwrap();
    let selected = runtime.register_selected_paths(vec![selected_path]);
    let request = DesktopRevisionGuardedAssetImportRequestDto {
        import: DesktopAssetImportRequestDto {
            workspace_id: "workspace-1".into(), document_id: "doc-revisioned".into(),
            handle: selected.data.unwrap().files[0].handle.clone(), label: "Fixture".into(),
        },
        attachment_operation_id: "attachment-import-conflict".into(),
        expected_current_version_token: "version-graph-1".into(),
    };
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let claims = LocalWorkspaceMutationClaim::new(root.clone());
    let lease = claims.acquire(&workspace).unwrap();
    let blocked = runtime.import_revision_guarded(request.clone());
    assert!(!blocked.ok && blocked.retryable, "{blocked:?}");
    assert_eq!(blocked.error_code.as_deref(), Some("workspace_mutation_claim.conflict"));
    assert!(!root.join("assets/objects").exists());
    drop(lease);
    reserve_import_original(&root, AssetId::from_sha256_hex(&"a".repeat(64)).unwrap());
    let response = runtime.import_revision_guarded(request);
    assert!(response.ok, "{response:?}");
    assert_eq!(response.state.as_deref(), Some("completed"));
    assert!(claims.acquire(&workspace).is_ok());
}

#[test]
fn revision_guarded_import_reserved_old_reference_is_blocked_before_new_object_publication() {
    let root = temp_root("import-reserved-old-reference");
    seed_revisioned_document(&root, "doc-revisioned");
    let runtime = DesktopAssetImportSelectionRuntime::with_app_data_root_and_body_policy(
        root.clone(), "workspace-1", 4, DocumentBodyPolicy::new(10 * 1024 * 1024).unwrap(),
    ).unwrap();
    let old_path = root.join("old.txt");
    fs::write(&old_path, b"old import fixture").unwrap();
    let old_selection = runtime.register_selected_paths(vec![old_path]);
    let old = runtime.import_revision_guarded(DesktopRevisionGuardedAssetImportRequestDto {
        import: DesktopAssetImportRequestDto {
            workspace_id: "workspace-1".into(), document_id: "doc-revisioned".into(),
            handle: old_selection.data.unwrap().files[0].handle.clone(), label: "Old".into(),
        },
        attachment_operation_id: "attachment-import-old".into(),
        expected_current_version_token: "version-graph-1".into(),
    });
    assert!(old.ok, "{old:?}");
    let old_asset = AssetId::from_sha256_hex(old.asset_id.as_ref().unwrap()).unwrap();
    reserve_import_original(&root, old_asset.clone());
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let document = DocumentId::new("doc-revisioned").unwrap();
    let current = LocalCurrentDocumentVersionPointer::new(root.join(LOCAL_DOCUMENT_POINTER_ROOT))
        .load_current_version(&workspace, &document).unwrap().unwrap();
    let new_path = root.join("new.txt");
    let bytes = b"new import fixture";
    fs::write(&new_path, bytes).unwrap();
    let selected = runtime.register_selected_paths(vec![new_path]);
    let blocked = runtime.import_revision_guarded(DesktopRevisionGuardedAssetImportRequestDto {
        import: DesktopAssetImportRequestDto {
            workspace_id: "workspace-1".into(), document_id: "doc-revisioned".into(),
            handle: selected.data.unwrap().files[0].handle.clone(), label: "New".into(),
        },
        attachment_operation_id: "attachment-import-new".into(), expected_current_version_token: current.as_str().into(),
    });
    assert!(!blocked.ok && blocked.retryable, "{blocked:?}");
    assert_eq!(blocked.error_code.as_deref(), Some("workspace_asset_mutation.asset_reserved"));
    use sha2::{Digest, Sha256};
    let new_asset = AssetId::from_sha256_hex(&format!("{:x}", Sha256::digest(bytes))).unwrap();
    assert!(LocalAssetPreviewReader::new(root.clone()).read(&workspace, &new_asset, 1024).is_err());
    assert!(DurableAssetMetadataCatalog::new(root.clone()).get(&workspace, &new_asset).unwrap().is_none());
    let associations = DurableAssetAssociationCatalog::new(root)
        .list_assets(&workspace, &document, 10).unwrap();
    assert_eq!(associations.len(), 1);
    assert_eq!(associations[0].asset_id(), &old_asset);
}

fn reserve_import_original(root: &PathBuf, asset: AssetId) {
    use cabinet_adapters::durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository;
    use cabinet_domain::asset_original_deletion_operation::{
        AssetOriginalDeletionOperation, AssetOriginalDeletionOperationId, AssetOriginalDeletionState,
    };
    use cabinet_ports::asset_original_deletion_operation_repository::AssetOriginalDeletionOperationRepository;
    DurableAssetOriginalDeletionOperationRepository::new(root.clone()).reserve(
        AssetOriginalDeletionOperation::restore(
            AssetOriginalDeletionOperationId::new("fixture-original-delete").unwrap(),
            WorkspaceId::new("workspace-1").unwrap(), asset, 1, AssetOriginalDeletionState::Reserving, None,
        ).unwrap(),
    ).unwrap();
}

#[test]
fn native_import_runtime_persists_completed_operation_metadata_and_association_across_restart() {
    let root = temp_root("complete");
    seed_document(&root, "doc-1");
    let selected_path = root.join("source.pdf");
    fs::write(&selected_path, b"durable-pdf-content").expect("source");
    let runtime =
        DesktopAssetImportSelectionRuntime::with_app_data_root(root.clone(), "workspace-1", 4)
            .expect("runtime");
    let selection = runtime.register_selected_paths(vec![selected_path]);
    let descriptor = &selection.data.expect("selection").files[0];

    let response = runtime.import(DesktopAssetImportRequestDto {
        workspace_id: "workspace-1".into(),
        document_id: "doc-1".into(),
        handle: descriptor.handle.clone(),
        label: "Design PDF".into(),
    });

    assert!(response.ok, "response={response:?}");
    assert_eq!(response.state.as_deref(), Some("recovery_required"));
    assert!(response.repair_required);
    assert_eq!(
        response.error_code.as_deref(),
        Some("asset_graph_reindex.current_version_not_found")
    );
    let workspace = WorkspaceId::new("workspace-1").expect("workspace");
    let document = DocumentId::new("doc-1").expect("document");
    let asset = AssetId::from_sha256_hex(response.asset_id.as_deref().expect("asset id"))
        .expect("asset id");
    assert_eq!(
        LocalAssetPreviewReader::new(root.clone())
            .read(&workspace, &asset, 1024)
            .expect("published object readback"),
        b"durable-pdf-content"
    );
    let operation_id = response.operation_id.clone().expect("operation id");
    let operation = AssetImportOperationId::new(&operation_id).expect("operation id");

    let metadata = DurableAssetMetadataCatalog::new(root.clone())
        .get(&workspace, &asset)
        .expect("metadata read")
        .expect("metadata");
    let links = DurableAssetAssociationCatalog::new(root.clone())
        .list_assets(&workspace, &document, 10)
        .expect("links");
    let operation = DurableAssetImportOperationRepository::new(root.clone())
        .get(&operation)
        .expect("operation read")
        .expect("operation");

    assert_eq!(metadata.metadata().id(), &asset);
    assert_eq!(links.len(), 1);
    assert_eq!(links[0].asset_id(), &asset);
    assert_eq!(operation.state(), AssetImportState::Completed);
    let query = DesktopDocumentAssetsRuntime::new(root.clone(), 10 * 1024 * 1024)
        .expect("query runtime")
        .execute(DesktopLocalCommandRequestDto {
            command_name: "list_document_assets".into(),
            payload: DesktopLocalCommandPayloadDto::DocumentIdentity {
                workspace_id: "workspace-1".into(),
                document_id: "doc-1".into(),
            },
        });
    assert!(query.ok, "query={query:?}");
    let queried = query.data.expect("query data");
    assert_eq!(queried.assets.len(), 1);
    assert_eq!(queried.assets[0].asset_id, asset.as_str());
    assert_eq!(queried.assets[0].status, "available");
    drop(runtime);
    let restarted_import =
        DesktopAssetImportSelectionRuntime::with_app_data_root(root.clone(), "workspace-1", 4)
            .expect("restart import runtime");
    let restarted_status = restarted_import.status("workspace-1", &operation_id);
    assert!(restarted_status.ok, "restart status={restarted_status:?}");
    assert_eq!(restarted_status.state.as_deref(), Some("recovery_required"));
    let restarted_query = DesktopDocumentAssetsRuntime::new(root.clone(), 10 * 1024 * 1024)
        .expect("restart query runtime")
        .execute(DesktopLocalCommandRequestDto {
            command_name: "list_document_assets".into(),
            payload: DesktopLocalCommandPayloadDto::DocumentIdentity {
                workspace_id: "workspace-1".into(),
                document_id: "doc-1".into(),
            },
        });
    assert!(restarted_query.ok, "restart query={restarted_query:?}");
    assert_eq!(restarted_query.data.expect("restart data").assets.len(), 1);
    assert_eq!(
        LocalAssetPreviewReader::new(root.clone())
            .read(&workspace, &asset, 1024)
            .expect("published object restart readback"),
        b"durable-pdf-content"
    );
    let serialized = serde_json::to_string(&response).expect("response json");
    assert!(!serialized.contains(root.to_string_lossy().as_ref()));
    assert!(!serialized.contains("durable-pdf-content"));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn revision_guarded_import_creates_attachment_revision_and_rejects_stale_second_link() {
    let root = temp_root("revision-guarded");
    seed_revisioned_document(&root, "doc-revisioned");
    let first_source = root.join("first.txt");
    fs::write(&first_source, b"first imported asset").unwrap();
    let runtime = DesktopAssetImportSelectionRuntime::with_app_data_root_and_body_policy(
        root.clone(),
        "workspace-1",
        4,
        DocumentBodyPolicy::new(10 * 1024 * 1024).unwrap(),
    )
    .unwrap();
    let first = runtime.register_selected_paths(vec![first_source]);
    let first_response =
        runtime.import_revision_guarded(DesktopRevisionGuardedAssetImportRequestDto {
            import: DesktopAssetImportRequestDto {
                workspace_id: "workspace-1".into(),
                document_id: "doc-revisioned".into(),
                handle: first.data.unwrap().files[0].handle.clone(),
                label: "First".into(),
            },
            attachment_operation_id: "attachment-import-first".into(),
            expected_current_version_token: "version-graph-1".into(),
        });
    assert!(first_response.ok, "first={first_response:?}");
    assert_eq!(first_response.state.as_deref(), Some("completed"));
    assert!(!first_response.repair_required);
    let first_operation_id = first_response.operation_id.clone().expect("operation id");
    let first_status = runtime.status("workspace-1", &first_operation_id);
    assert!(first_status.ok, "first status={first_status:?}");
    assert_eq!(first_status.state.as_deref(), Some("completed"));
    assert!(!first_status.repair_required);

    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let document = DocumentId::new("doc-revisioned").unwrap();
    let history = LocalVersionStore::new(root.join(LOCAL_DOCUMENT_VERSION_ROOT))
        .list_history(
            &workspace,
            &document,
            HistoryPageRequest::first(10).unwrap(),
        )
        .unwrap();
    assert_eq!(history.entries().len(), 2);
    assert_eq!(
        DurableAssetAssociationCatalog::new(root.clone())
            .list_assets(&workspace, &document, 10)
            .unwrap()
            .len(),
        1
    );

    let second_source = root.join("second.txt");
    fs::write(&second_source, b"second imported asset").unwrap();
    let second = runtime.register_selected_paths(vec![second_source]);
    let stale = runtime.import_revision_guarded(DesktopRevisionGuardedAssetImportRequestDto {
        import: DesktopAssetImportRequestDto {
            workspace_id: "workspace-1".into(),
            document_id: "doc-revisioned".into(),
            handle: second.data.unwrap().files[0].handle.clone(),
            label: "Second".into(),
        },
        attachment_operation_id: "attachment-import-second".into(),
        expected_current_version_token: "version-graph-1".into(),
    });
    assert!(!stale.ok);
    assert_eq!(
        stale.error_code.as_deref(),
        Some("imported_asset_link.current_conflict")
    );
    let history = LocalVersionStore::new(root.join(LOCAL_DOCUMENT_VERSION_ROOT))
        .list_history(
            &workspace,
            &document,
            HistoryPageRequest::first(10).unwrap(),
        )
        .unwrap();
    assert_eq!(history.entries().len(), 2);
    assert_eq!(
        DurableAssetAssociationCatalog::new(root.clone())
            .list_assets(&workspace, &document, 10)
            .unwrap()
            .len(),
        1
    );
    let workspace_assets = DesktopDocumentAssetsRuntime::new(root.clone(), 10 * 1024 * 1024)
        .expect("workspace asset query")
        .list_workspace(DesktopWorkspaceAssetsRequestDto {
            workspace_id: "workspace-1".into(),
            cursor: None,
            limit: 25,
        });
    assert!(workspace_assets.ok, "workspace_assets={workspace_assets:?}");
    let workspace_assets = workspace_assets.data.expect("workspace assets");
    assert_eq!(
        workspace_assets.assets.len(),
        1,
        "stale import must not leave orphan metadata"
    );
    assert_eq!(
        workspace_assets.assets[0].asset_id,
        first_response.asset_id.as_deref().unwrap()
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn revision_guarded_inline_image_import_publishes_bytes_and_document_association() {
    let root = temp_root("inline-image-import");
    seed_revisioned_document(&root, "doc-inline-image");
    let runtime = DesktopAssetImportSelectionRuntime::with_app_data_root_and_body_policy(
        root.clone(),
        "workspace-1",
        4,
        DocumentBodyPolicy::new(10 * 1024 * 1024).unwrap(),
    )
    .expect("runtime");
    let source_bytes = b"synthetic-inline-png";
    let request = DesktopInlineImageAssetImportRequestDto {
        workspace_id: "workspace-1".into(),
        document_id: "doc-inline-image".into(),
        file_name: "pasted.png".into(),
        media_type: "image/png".into(),
        data_base64: BASE64.encode(source_bytes),
        label: "Pasted image".into(),
        attachment_operation_id: "inline-image-import-once".into(),
        expected_current_version_token: "version-graph-1".into(),
    };

    let guarded = runtime
        .prepare_inline_image_import(request)
        .expect("validated inline-image source");
    let imported = runtime.import_revision_guarded(guarded);
    assert!(imported.ok, "imported={imported:?}");
    assert_eq!(imported.state.as_deref(), Some("completed"));
    let asset_id =
        AssetId::from_sha256_hex(imported.asset_id.as_deref().unwrap()).expect("asset identity");
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let document = DocumentId::new("doc-inline-image").unwrap();
    assert_eq!(
        LocalAssetPreviewReader::new(root.clone())
            .read(&workspace, &asset_id, 1024)
            .expect("durable inline object bytes"),
        source_bytes
    );
    let links = DurableAssetAssociationCatalog::new(root.clone())
        .list_assets(&workspace, &document, 10)
        .expect("durable inline association");
    assert_eq!(links.len(), 1);
    assert_eq!(links[0].asset_id(), &asset_id);
    let history = LocalVersionStore::new(root.join(LOCAL_DOCUMENT_VERSION_ROOT))
        .list_history(
            &workspace,
            &document,
            HistoryPageRequest::first(10).unwrap(),
        )
        .unwrap();
    assert_eq!(history.entries().len(), 2);
}

#[test]
fn revision_guarded_import_replays_same_operation_without_duplicate_revision_or_association() {
    let root = temp_root("revision-guarded-replay");
    seed_revisioned_document(&root, "doc-revisioned");
    let source = root.join("replay.txt");
    fs::write(&source, b"same operation attachment bytes").expect("source");
    let runtime = DesktopAssetImportSelectionRuntime::with_app_data_root_and_body_policy(
        root.clone(),
        "workspace-1",
        4,
        DocumentBodyPolicy::new(10 * 1024 * 1024).unwrap(),
    )
    .expect("runtime");
    let selected = runtime.register_selected_paths(vec![source]);
    let handle = selected.data.expect("selection").files[0].handle.clone();
    let request = DesktopRevisionGuardedAssetImportRequestDto {
        import: DesktopAssetImportRequestDto {
            workspace_id: "workspace-1".into(),
            document_id: "doc-revisioned".into(),
            handle,
            label: "Replay attachment".into(),
        },
        attachment_operation_id: "attachment-import-replay-once".into(),
        expected_current_version_token: "version-graph-1".into(),
    };

    let first = runtime.import_revision_guarded(request.clone());
    assert!(first.ok, "first={first:?}");
    assert_eq!(first.state.as_deref(), Some("completed"));
    let first_asset_id = first.asset_id.clone().expect("first asset");
    let first_operation_id = first.operation_id.clone().expect("first operation");
    assert_eq!(first_operation_id, "attachment-import-replay-once");
    let restarted = DesktopAssetImportSelectionRuntime::with_app_data_root_and_body_policy(
        root.clone(),
        "workspace-1",
        4,
        DocumentBodyPolicy::new(10 * 1024 * 1024).unwrap(),
    )
    .expect("restarted runtime");
    let readback = restarted.status("workspace-1", &first_operation_id);
    assert!(readback.ok, "readback={readback:?}");
    assert_eq!(readback.state.as_deref(), Some("completed"));
    assert_eq!(readback.asset_id.as_deref(), Some(first_asset_id.as_str()));

    let replay = runtime.import_revision_guarded(request);

    assert!(replay.ok, "replay={replay:?}");
    assert_eq!(replay.state.as_deref(), Some("completed"));
    assert_eq!(replay.asset_id.as_deref(), Some(first_asset_id.as_str()));
    assert_eq!(
        replay.operation_id.as_deref(),
        Some(first_operation_id.as_str())
    );

    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let document = DocumentId::new("doc-revisioned").unwrap();
    let history = LocalVersionStore::new(root.join(LOCAL_DOCUMENT_VERSION_ROOT))
        .list_history(
            &workspace,
            &document,
            HistoryPageRequest::first(10).unwrap(),
        )
        .unwrap();
    assert_eq!(
        history.entries().len(),
        2,
        "replay must not append a revision"
    );
    assert_eq!(
        DurableAssetAssociationCatalog::new(root.clone())
            .list_assets(&workspace, &document, 10)
            .unwrap()
            .len(),
        1,
        "replay must not duplicate the document association"
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn post_commit_recovery_resumes_same_operation_after_restart_without_duplicate_revision() {
    let root = temp_root("post-commit-import-recovery");
    seed_revisioned_document(&root, "doc-recovery");
    let workspace = WorkspaceId::new("workspace-1").expect("workspace");
    let document = DocumentId::new("doc-recovery").expect("document");
    let operation_id =
        AssetImportOperationId::new("attachment-recovery-once").expect("operation id");
    let asset_id = AssetId::from_sha256_hex(&"c".repeat(64)).expect("asset id");
    let source_path = root.join("recovery.txt");
    let source_bytes = b"recovered asset bytes";
    fs::write(&source_path, source_bytes).expect("source");

    let mut import_operation = AssetImportOperation::new(
        operation_id.clone(),
        workspace.clone(),
        document.clone(),
        source_bytes.len() as u64,
    )
    .expect("operation");
    for event in [
        AssetImportEvent::Begin,
        AssetImportEvent::ValidationSucceeded,
        AssetImportEvent::StagingSucceeded,
        AssetImportEvent::HashingSucceeded,
        AssetImportEvent::ObjectPublished,
    ] {
        import_operation.apply(event, 0).expect("advance");
    }
    import_operation
        .record_published_asset(asset_id.clone())
        .expect("published identity");
    import_operation
        .apply(AssetImportEvent::MetadataPersisted, 0)
        .expect("metadata persisted");
    import_operation
        .apply(AssetImportEvent::LinkRecoveryRequired, 0)
        .expect("uncertain post-commit state");
    DurableAssetImportOperationRepository::new(root.clone())
        .create(import_operation)
        .expect("persist uncertain import");
    let media_type = AssetMediaType::new("text/plain").expect("media type");
    DurableAssetMetadataCatalog::new(root.clone())
        .put(
            &workspace,
            AssetCatalogRecord::new(
                AssetMetadata::new(
                    asset_id.clone(),
                    AssetFileName::new("recovery.txt").expect("file name"),
                    media_type.clone(),
                    source_bytes.len() as u64,
                )
                .expect("metadata"),
                1,
                AssetPreviewCapability::for_media_type(&media_type),
                AssetExtractionStatus::NotRequested,
            )
            .expect("record"),
        )
        .expect("persist metadata");

    // Simulate the document/link commit succeeding just before the import operation
    // can record completion; the import journal therefore still says RecoveryRequired.
    let mut linker = LocalImportedAssetDocumentRevisionLinker::new(
        LocalMutateDocumentAttachmentsRuntime::new(
            root.clone(),
            DocumentBodyPolicy::new(10 * 1024 * 1024).expect("body policy"),
        ),
        operation_id.as_str(),
        "version-graph-1",
        "local-user",
        "첨부 파일 가져오기",
    );
    linker
        .link_imported_asset(
            &workspace,
            AssetAssociation::new(asset_id.clone(), document.clone(), "Recovery attachment")
                .expect("association"),
        )
        .expect("post-commit link");

    let runtime = DesktopAssetImportSelectionRuntime::with_app_data_root_and_body_policy(
        root.clone(),
        "workspace-1",
        4,
        DocumentBodyPolicy::new(10 * 1024 * 1024).expect("body policy"),
    )
    .expect("restart runtime");
    assert_eq!(
        runtime
            .status("workspace-1", operation_id.as_str())
            .state
            .as_deref(),
        Some("recovery_required")
    );
    let selection = runtime.register_selected_paths(vec![source_path]);
    let handle = selection.data.expect("selection").files[0].handle.clone();
    let response = runtime.import_revision_guarded(DesktopRevisionGuardedAssetImportRequestDto {
        import: DesktopAssetImportRequestDto {
            workspace_id: "workspace-1".into(),
            document_id: "doc-recovery".into(),
            handle,
            label: "Recovery attachment".into(),
        },
        attachment_operation_id: operation_id.as_str().into(),
        expected_current_version_token: "version-graph-1".into(),
    });

    assert!(response.ok, "resume={response:?}");
    assert_eq!(response.state.as_deref(), Some("completed"));
    assert_eq!(response.asset_id.as_deref(), Some(asset_id.as_str()));
    let history = LocalVersionStore::new(root.join(LOCAL_DOCUMENT_VERSION_ROOT))
        .list_history(
            &workspace,
            &document,
            HistoryPageRequest::first(10).expect("history request"),
        )
        .expect("history");
    assert_eq!(
        history.entries().len(),
        2,
        "resume must not duplicate current version"
    );
    let links = DurableAssetAssociationCatalog::new(root.clone())
        .list_assets(&workspace, &document, 10)
        .expect("associations");
    assert_eq!(links.len(), 1, "resume must not duplicate association");
    assert_eq!(links[0].asset_id(), &asset_id);
    let completed = DurableAssetImportOperationRepository::new(root.clone())
        .get(&operation_id)
        .expect("operation readback")
        .expect("operation");
    assert_eq!(completed.state(), AssetImportState::Completed);
    assert_eq!(completed.asset_id(), Some(&asset_id));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn revision_guarded_import_upgrades_legacy_attachment_baseline_without_rewriting_history() {
    let root = temp_root("revision-guarded-legacy");
    seed_legacy_revisioned_document(&root, "doc-legacy");
    let source = root.join("legacy-source.txt");
    fs::write(&source, b"legacy document imported asset").unwrap();
    let legacy_snapshot = root
        .join(LOCAL_DOCUMENT_VERSION_ROOT)
        .join("workspace-1/documents/doc-legacy/snapshots/version-graph-1");
    let legacy_body = fs::read(legacy_snapshot.join("body.md")).unwrap();
    assert!(!legacy_snapshot.join(VERSION_ATTACHMENTS_FILE).exists());

    let runtime = DesktopAssetImportSelectionRuntime::with_app_data_root_and_body_policy(
        root.clone(),
        "workspace-1",
        4,
        DocumentBodyPolicy::new(10 * 1024 * 1024).unwrap(),
    )
    .unwrap();
    let selection = runtime.register_selected_paths(vec![source]);
    let response = runtime.import_revision_guarded(DesktopRevisionGuardedAssetImportRequestDto {
        import: DesktopAssetImportRequestDto {
            workspace_id: "workspace-1".into(),
            document_id: "doc-legacy".into(),
            handle: selection.data.unwrap().files[0].handle.clone(),
            label: "Legacy import".into(),
        },
        attachment_operation_id: "attachment-import-legacy".into(),
        expected_current_version_token: "version-graph-1".into(),
    });

    assert!(response.ok, "response={response:?}");
    assert_eq!(response.state.as_deref(), Some("completed"));
    assert_eq!(
        fs::read(legacy_snapshot.join("body.md")).unwrap(),
        legacy_body
    );
    assert!(!legacy_snapshot.join(VERSION_ATTACHMENTS_FILE).exists());
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let document = DocumentId::new("doc-legacy").unwrap();
    let history = LocalVersionStore::new(root.join(LOCAL_DOCUMENT_VERSION_ROOT))
        .list_history(
            &workspace,
            &document,
            HistoryPageRequest::first(10).unwrap(),
        )
        .unwrap();
    assert_eq!(history.entries().len(), 2);
    assert_eq!(
        DurableAssetAssociationCatalog::new(root.clone())
            .list_assets(&workspace, &document, 10)
            .unwrap()
            .len(),
        1
    );
    drop(runtime);
    let restarted = DesktopDocumentAssetsRuntime::new(root.clone(), 10 * 1024 * 1024)
        .unwrap()
        .execute(DesktopLocalCommandRequestDto {
            command_name: "list_document_assets".into(),
            payload: DesktopLocalCommandPayloadDto::DocumentIdentity {
                workspace_id: "workspace-1".into(),
                document_id: "doc-legacy".into(),
            },
        });
    assert!(restarted.ok, "restarted={restarted:?}");
    assert_eq!(restarted.data.unwrap().assets.len(), 1);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn completed_import_status_does_not_repair_graph_while_workspace_is_busy() {
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;
    let root = temp_root("status-graph-claim");
    seed_authored_document(&root, "doc-graph");
    let selected_path = root.join("status-source.txt");
    fs::write(&selected_path, b"status graph fixture").unwrap();
    let runtime = DesktopAssetImportSelectionRuntime::with_app_data_root(root.clone(), "workspace-1", 4).unwrap();
    let selected = runtime.register_selected_paths(vec![selected_path]);
    let imported = runtime.import(DesktopAssetImportRequestDto {
        workspace_id: "workspace-1".into(), document_id: "doc-graph".into(),
        handle: selected.data.unwrap().files[0].handle.clone(), label: "Graph fixture".into(),
    });
    assert!(imported.ok && !imported.repair_required, "{imported:?}");
    let operation_id = imported.operation_id.unwrap();
    let graph_records = fs::read_dir(root.join("operations/projection")).unwrap()
        .map(|entry| entry.unwrap().path()).filter(|path| {
            fs::read_to_string(path).is_ok_and(|text|
                text.lines().any(|line| line == "kind\tgraph"))
        }).collect::<Vec<_>>();
    assert!(!graph_records.is_empty(), "seed Graph work");
    for path in graph_records { fs::remove_file(path).unwrap(); }
    let graph_count = || DurableProjectionWorkRepository::new(root.clone()).list_resumable(1000).unwrap()
        .iter().filter(|work| work.identity().kind() == cabinet_domain::projection_work::ProjectionKind::Graph).count();
    assert_eq!(graph_count(), 0);
    let claims = LocalWorkspaceMutationClaim::new(root.clone());
    let lease = claims.acquire(&WorkspaceId::new("workspace-1").unwrap()).unwrap();
    let blocked = runtime.status("workspace-1", &operation_id);
    assert_eq!(graph_count(), 0, "status repaired Graph queue while another writer owned the workspace");
    assert!(blocked.repair_required && blocked.retryable, "{blocked:?}");
    drop(lease);
    let retried = runtime.status("workspace-1", &operation_id);
    assert!(retried.ok && !retried.repair_required, "{retried:?}");
    assert_eq!(graph_count(), 1);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn completed_import_status_respects_store_document_and_asset_admission() {
    use cabinet_adapters::local_document_mutation_lock::LocalDocumentMutationLock;
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    for scenario in ["store-busy", "document-busy", "related-reserved", "independent-reserved",
        "corrupt-reservations", "deleted-current"] {
        let root = temp_root(scenario);
        seed_authored_document(&root, "doc-graph");
        let selected_path = root.join("status-source.txt");
        fs::write(&selected_path, b"status admission fixture").unwrap();
        let runtime = DesktopAssetImportSelectionRuntime::with_app_data_root(
            root.clone(), "workspace-1", 4,
        ).unwrap();
        let selected = runtime.register_selected_paths(vec![selected_path]);
        let imported = runtime.import(DesktopAssetImportRequestDto {
            workspace_id: "workspace-1".into(), document_id: "doc-graph".into(),
            handle: selected.data.unwrap().files[0].handle.clone(), label: "Status fixture".into(),
        });
        assert!(imported.ok && !imported.repair_required, "{scenario}: {imported:?}");
        let operation_id = imported.operation_id.unwrap();
        let id = AssetImportOperationId::new(&operation_id).unwrap();
        let operations = DurableAssetImportOperationRepository::new(root.clone());
        let before = operations.get(&id).unwrap().unwrap();
        let graph_records = fs::read_dir(root.join("operations/projection")).unwrap()
            .map(|entry| entry.unwrap().path()).filter(|path| {
                fs::read_to_string(path).is_ok_and(|text|
                    text.lines().any(|line| line == "kind\tgraph"))
            }).collect::<Vec<_>>();
        assert!(!graph_records.is_empty(), "{scenario}: seed Graph work");
        for path in graph_records { fs::remove_file(path).unwrap(); }
        let graph_count = || DurableProjectionWorkRepository::new(root.clone())
            .list_resumable(1000).unwrap().iter()
            .filter(|work| work.identity().kind() == cabinet_domain::projection_work::ProjectionKind::Graph).count();
        let workspace = WorkspaceId::new("workspace-1").unwrap();
        let document = DocumentId::new("doc-graph").unwrap();
        let claims = LocalWorkspaceMutationClaim::new(root.clone());
        let locks = LocalDocumentMutationLock::new(root.clone());
        let store_lease = if scenario == "store-busy" {
            Some(claims.acquire_store_exclusive().unwrap())
        } else { None };
        let document_lease = if scenario == "document-busy" {
            Some(locks.acquire(&workspace, &document).unwrap())
        } else { None };
        if scenario == "related-reserved" {
            reserve_import_original(&root, before.asset_id().unwrap().clone());
        } else if scenario == "independent-reserved" {
            reserve_import_original(&root, AssetId::from_sha256_hex(&"a".repeat(64)).unwrap());
        } else if scenario == "corrupt-reservations" {
            let namespace = root.join("operations/asset-original-deletion/records");
            fs::create_dir_all(namespace.parent().unwrap()).unwrap();
            fs::write(namespace, b"not a directory").unwrap();
        } else if scenario == "deleted-current" {
            LocalDocumentRepository::new(root.join("authoring-current"))
                .delete_current(&workspace, &document).unwrap();
            assert!(LocalCurrentDocumentVersionPointer::new(root.join(LOCAL_DOCUMENT_POINTER_ROOT))
                .load_current_version(&workspace, &document).unwrap().is_some(),
                "fixture must retain a pointer to history without current authority");
        }
        let result = runtime.status("workspace-1", &operation_id);
        assert_eq!(operations.get(&id).unwrap().unwrap(), before,
            "{scenario}: status must not alter the completed import journal");
        if scenario == "independent-reserved" {
            assert!(result.ok && !result.repair_required, "{scenario}: {result:?}");
            assert_eq!(graph_count(), 1, "independent reservation must permit repair");
        } else {
            assert!(result.repair_required, "{scenario}: {result:?}");
            if scenario.ends_with("busy") || scenario == "related-reserved" {
                assert!(result.retryable, "{scenario}: {result:?}");
            }
            assert_eq!(graph_count(), 0, "{scenario}: repair must not enqueue Graph work");
        }
        if scenario == "deleted-current" {
            assert!(LocalDocumentRepository::new(root.join("authoring-current"))
                .get_current_by_id(&workspace, &document).unwrap().is_none(),
                "status must not reconstruct deleted current from a history pointer");
            assert!(LocalCurrentDocumentVersionPointer::new(root.join(LOCAL_DOCUMENT_POINTER_ROOT))
                .load_current_version(&workspace, &document).unwrap().is_some(),
                "read-only refusal must preserve the retained history pointer");
        } else if scenario == "corrupt-reservations" {
            assert_eq!(fs::read(root.join("operations/asset-original-deletion/records")).unwrap(),
                b"not a directory", "invalid evidence must be preserved without repair writes");
        }
        drop(document_lease);
        drop(store_lease);
        if scenario.ends_with("busy") {
            let retried = runtime.status("workspace-1", &operation_id);
            assert!(retried.ok && !retried.repair_required, "{scenario}: retry {retried:?}");
            assert_eq!(graph_count(), 1);
            assert_eq!(operations.get(&id).unwrap().unwrap(), before);
        }
        fs::remove_dir_all(root).unwrap();
    }
}

#[test]
fn native_import_hands_completed_association_to_graph_projection_idempotently() {
    let root = temp_root("graph-handoff");
    seed_authored_document(&root, "doc-graph");
    let selected_path = root.join("graph-source.txt");
    fs::write(&selected_path, b"graph asset").expect("source");
    let runtime =
        DesktopAssetImportSelectionRuntime::with_app_data_root(root.clone(), "workspace-1", 4)
            .expect("runtime");
    let projection =
        DesktopProjectionRuntime::new(root.clone(), 10 * 1024 * 1024, 20, 3).expect("projection");
    assert!(projection.run_once().ok);
    assert_eq!(imported_attachment_edges(&root, "doc-graph"), 0);
    let selection = runtime.register_selected_paths(vec![selected_path]);
    let handle = selection.data.expect("selection").files[0].handle.clone();

    let imported = runtime.import(DesktopAssetImportRequestDto {
        workspace_id: "workspace-1".into(),
        document_id: "doc-graph".into(),
        handle,
        label: "Graph import".into(),
    });
    assert!(imported.ok, "imported={imported:?}");
    assert_eq!(imported.state.as_deref(), Some("completed"));
    assert!(!imported.repair_required);
    let operation_id = imported.operation_id.clone().expect("operation");

    assert!(projection.run_once().ok);
    assert_eq!(imported_attachment_edges(&root, "doc-graph"), 1);

    let status = runtime.status("workspace-1", &operation_id);
    assert!(status.ok, "status={status:?}");
    let first_pending = DurableProjectionWorkRepository::new(root.clone())
        .list_resumable(20)
        .expect("work");
    assert!(first_pending.is_empty());
    let repeated = runtime.status("workspace-1", &operation_id);
    assert!(repeated.ok, "repeated={repeated:?}");
    let second_pending = DurableProjectionWorkRepository::new(root.clone())
        .list_resumable(20)
        .expect("work");
    assert_eq!(second_pending.len(), first_pending.len());

    drop(projection);
    assert_eq!(imported_attachment_edges(&root, "doc-graph"), 1);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn native_import_projects_asset_search_work_to_selected_fts5_without_catalog_enumeration() {
    let root = temp_root("fts5-search-handoff");
    seed_authored_document(&root, "doc-search");
    let selected_path = root.join("indexed-handbook.pdf");
    fs::write(&selected_path, b"indexed asset").expect("source");
    let runtime =
        DesktopAssetImportSelectionRuntime::with_app_data_root(root.clone(), "workspace-1", 4)
            .expect("runtime");
    let selection = runtime.register_selected_paths(vec![selected_path]);
    let handle = selection.data.expect("selection").files[0].handle.clone();
    let imported = runtime.import(DesktopAssetImportRequestDto {
        workspace_id: "workspace-1".into(),
        document_id: "doc-search".into(),
        handle,
        label: "Indexed handbook".into(),
    });
    assert!(imported.ok, "imported={imported:?}");

    let projection =
        DesktopProjectionRuntime::new(root.clone(), 10 * 1024 * 1024, 20, 3).expect("projection");
    let projected = projection.run_once();
    assert!(projected.ok, "projected={projected:?}");
    assert!(projected.ready_count >= 1);

    let search = DesktopAssetSearchRuntime::new(root.clone())
        .expect("selected FTS5 search runtime")
        .execute(DesktopAssetSearchRequestDto {
            workspace_id: "workspace-1".into(),
            text: "indexed-handbook".into(),
            limit: 10,
        });
    assert!(search.ok, "search={search:?}");
    assert_eq!(search.data.expect("search data").results.len(), 1);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn complete_asset_removal_tombstones_selected_fts5_search_across_reopen() {
    let root = temp_root("fts5-search-tombstone");
    seed_authored_document(&root, "doc-delete");
    let selected_path = root.join("retired-handbook.pdf");
    fs::write(&selected_path, b"retired asset").expect("source");
    let importer =
        DesktopAssetImportSelectionRuntime::with_app_data_root(root.clone(), "workspace-1", 4)
            .expect("runtime");
    let handle = importer
        .register_selected_paths(vec![selected_path])
        .data
        .expect("selection")
        .files[0]
        .handle
        .clone();
    let imported = importer.import(DesktopAssetImportRequestDto {
        workspace_id: "workspace-1".into(),
        document_id: "doc-delete".into(),
        handle,
        label: "Retired handbook".into(),
    });
    let asset_id = imported.asset_id.expect("asset id");
    let projection =
        DesktopProjectionRuntime::new(root.clone(), 10 * 1024 * 1024, 20, 3).expect("projection");
    assert!(projection.run_once().ok);
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let context = TrustedAccessContext::new(
        UserId::new("desktop-local-user").unwrap(),
        workspace.clone(),
        AccessAudience::new("desktop").unwrap(),
        vec![ToolScope::Search],
    )
    .unwrap();
    let index = Fts5SearchIndex::open(&root.join("search-projection.sqlite")).unwrap();
    let resource = index
        .search_current(
            &context,
            KnowledgeSearchQuery::new(
                "retired-handbook",
                vec![KnowledgeSourceKind::AssetMetadata],
                10,
                None,
            )
            .unwrap(),
        )
        .unwrap()
        .results()[0]
        .resource()
        .clone();
    assert_eq!(
        index.resolve_asset_resource(&workspace, &resource).unwrap(),
        Some(AssetId::from_sha256_hex(&asset_id).unwrap())
    );
    drop(index);

    let assets = DesktopDocumentAssetsRuntime::new(root.clone(), 10 * 1024 * 1024).unwrap();
    let unlinked = assets.unlink(cabinet_desktop_shell::DesktopAssetUnlinkRequestDto {
        workspace_id: "workspace-1".into(),
        document_id: "doc-delete".into(),
        asset_id: asset_id.clone(),
    });
    assert!(unlinked.ok, "{unlinked:?}");
    let mut metadata = DurableAssetMetadataCatalog::new(root.clone());
    let mut work = DurableAssetSearchProjectionWorkRepository::new(root.clone());
    let mut recovery = DurableAssetSearchProjectionRecoveryRepository::new(root.clone());
    let removed = RemoveAssetMetadataUsecase::new()
        .execute(
            RemoveAssetMetadataInput::new("workspace-1", &asset_id).unwrap(),
            &mut metadata,
            &DurableAssetAssociationCatalog::new(root.clone()),
            &mut work,
            &mut recovery,
        )
        .expect("remove");
    assert!(removed.removed());
    assert!(projection.run_once().ok);
    drop(projection);

    let index = Fts5SearchIndex::open(&root.join("search-projection.sqlite")).unwrap();
    assert!(
        index
            .search_assets(
                &WorkspaceId::new("workspace-1").unwrap(),
                AssetSearchQuery::new("retired-handbook", 10).unwrap(),
            )
            .unwrap()
            .results()
            .is_empty()
    );
    assert_eq!(
        index.resolve_asset_resource(&workspace, &resource).unwrap(),
        None
    );
    let _ = fs::remove_dir_all(root);
}

fn imported_attachment_edges(root: &PathBuf, document_id: &str) -> usize {
    DurableLocalGraphProjectionStore::new(root.clone())
        .get_projection(
            &WorkspaceId::new("workspace-1").expect("workspace"),
            &DocumentId::new(document_id).expect("document"),
        )
        .expect("graph read")
        .expect("graph")
        .graph()
        .edges()
        .iter()
        .filter(|edge| edge.kind() == GraphEdgeKind::AttachmentReference)
        .count()
}

fn seed_authored_document(root: &PathBuf, document_id: &str) {
    let runtime =
        DesktopDocumentAuthoringRuntime::new(root.clone(), 10 * 1024 * 1024).expect("authoring");
    let response = runtime.execute(DesktopDocumentAuthoringRequestDto::Create {
        workspace_id: "workspace-1".into(),
        document_id: document_id.into(),
        path: format!("{document_id}.md"),
        body: "# Graph import target".into(),
        version_id: "version-graph-1".into(),
        snapshot_ref: "snapshot-graph-1".into(),
        author: "local-user".into(),
        summary: "Created".into(),
    });
    assert!(response.ok, "authoring={response:?}");
    cabinet_adapters::local_document_store_migration::LocalDocumentStoreMigration::new(
        root.clone(), DocumentBodyPolicy::new(10 * 1024 * 1024).unwrap(),
    ).execute().expect("normal app bootstrap before current-only runtimes");
}

fn seed_revisioned_document(root: &PathBuf, document_id: &str) {
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let document = DocumentId::new(document_id).unwrap();
    let version = VersionId::new("version-graph-1").unwrap();
    let snapshot_ref = DocumentSnapshotRef::new("snapshot-import-base").unwrap();
    let policy = DocumentBodyPolicy::new(10 * 1024 * 1024).unwrap();
    let entry = VersionEntry::new(
        version.clone(),
        document.clone(),
        snapshot_ref.clone(),
        VersionAuthor::new("local-user").unwrap(),
        VersionSummary::new("Seed import target").unwrap(),
    )
    .unwrap()
    .with_created_at_epoch_ms(1)
    .unwrap()
    .with_revision_number(DocumentRevisionNumber::new(1).unwrap())
    .unwrap();
    let record = cabinet_ports::version_store::VersionRecord::new(
        entry,
        cabinet_ports::version_store::VersionSnapshot::with_attachment_state(
            document.clone(),
            snapshot_ref,
            DocumentBody::new("# Revisioned import target\n", policy).unwrap(),
            AttachmentSnapshotState::known(Vec::new()).unwrap(),
        ),
    )
    .unwrap();
    LocalVersionStore::with_body_policy(root.join(LOCAL_DOCUMENT_VERSION_ROOT), policy)
        .append_version(&workspace, record.clone())
        .unwrap();
    LocalCurrentDocumentVersionPointer::new(root.join(LOCAL_DOCUMENT_POINTER_ROOT))
        .compare_and_set_current_version(&workspace, &document, None, version)
        .unwrap();
    ProjectCurrentDocumentRevisionUsecase::new()
        .execute(
            ProjectCurrentDocumentRevisionInput::new(
                "workspace-1",
                &format!("{document_id}.md"),
                record,
            ),
            &mut LocalCurrentDocumentRevisionProjectionWriter::new(root.clone(), policy),
        )
        .unwrap();
}

fn seed_legacy_revisioned_document(root: &PathBuf, document_id: &str) {
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let document = DocumentId::new(document_id).unwrap();
    let version = VersionId::new("version-graph-1").unwrap();
    let snapshot_ref = DocumentSnapshotRef::new("snapshot-import-base").unwrap();
    let policy = DocumentBodyPolicy::new(10 * 1024 * 1024).unwrap();
    let entry = VersionEntry::new(
        version.clone(),
        document.clone(),
        snapshot_ref.clone(),
        VersionAuthor::new("local-user").unwrap(),
        VersionSummary::new("Legacy import target").unwrap(),
    )
    .unwrap()
    .with_created_at_epoch_ms(1)
    .unwrap()
    .with_revision_number(DocumentRevisionNumber::new(1).unwrap())
    .unwrap();
    let record = cabinet_ports::version_store::VersionRecord::new(
        entry,
        cabinet_ports::version_store::VersionSnapshot::new(
            document.clone(),
            snapshot_ref,
            DocumentBody::new("# Legacy import target\n", policy).unwrap(),
        ),
    )
    .unwrap();
    LocalVersionStore::with_body_policy(root.join(LOCAL_DOCUMENT_VERSION_ROOT), policy)
        .append_version(&workspace, record.clone())
        .unwrap();
    LocalCurrentDocumentVersionPointer::new(root.join(LOCAL_DOCUMENT_POINTER_ROOT))
        .compare_and_set_current_version(&workspace, &document, None, version)
        .unwrap();
    ProjectCurrentDocumentRevisionUsecase::new()
        .execute(
            ProjectCurrentDocumentRevisionInput::new(
                "workspace-1",
                &format!("{document_id}.md"),
                record,
            ),
            &mut LocalCurrentDocumentRevisionProjectionWriter::new(root.clone(), policy),
        )
        .unwrap();
}

#[test]
fn native_import_runtime_rejects_scope_mismatch_before_creating_operation() {
    let root = temp_root("scope");
    let source = root.join("source.txt");
    fs::write(&source, b"content").expect("source");
    let runtime =
        DesktopAssetImportSelectionRuntime::with_app_data_root(root.clone(), "workspace-1", 4)
            .expect("runtime");
    let selection = runtime.register_selected_paths(vec![source]);
    let handle = selection.data.expect("selection").files[0].handle.clone();

    let response = runtime.import(DesktopAssetImportRequestDto {
        workspace_id: "workspace-2".into(),
        document_id: "doc-1".into(),
        handle,
        label: "Source".into(),
    });

    assert!(!response.ok);
    assert_eq!(
        response.error_code.as_deref(),
        Some("asset_import.workspace_scope_mismatch")
    );
    let active = DurableAssetImportOperationRepository::new(root.clone())
        .list_active(&WorkspaceId::new("workspace-2").expect("workspace"), 10)
        .expect("active operations");
    assert!(active.is_empty());
    assert!(!root.join("staging/assets").exists());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn native_import_runtime_rejects_unknown_handle_before_storage_mutation() {
    let root = temp_root("unknown-handle");
    seed_document(&root, "doc-1");
    let runtime =
        DesktopAssetImportSelectionRuntime::with_app_data_root(root.clone(), "workspace-1", 4)
            .expect("runtime");

    let response = runtime.import(DesktopAssetImportRequestDto {
        workspace_id: "workspace-1".into(),
        document_id: "doc-1".into(),
        handle: "picker:unknown".into(),
        label: "Unknown".into(),
    });

    assert!(!response.ok);
    assert_eq!(
        response.error_code.as_deref(),
        Some("asset_import.handle_not_found")
    );
    let active = DurableAssetImportOperationRepository::new(root.clone())
        .list_active(&WorkspaceId::new("workspace-1").expect("workspace"), 10)
        .expect("active operations");
    assert!(active.is_empty());
    assert!(!root.join("staging/assets").exists());
    assert!(!root.join("assets/objects").exists());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn native_import_runtime_startup_recovers_active_staging_operation() {
    let root = temp_root("startup-recovery");
    let workspace = WorkspaceId::new("workspace-1").expect("workspace");
    let operation_id = AssetImportOperationId::new("interrupted-op").expect("operation id");
    let mut operation = AssetImportOperation::new(
        operation_id.clone(),
        workspace.clone(),
        DocumentId::new("doc-1").expect("document"),
        10,
    )
    .expect("operation");
    operation.apply(AssetImportEvent::Begin, 0).expect("begin");
    operation
        .apply(AssetImportEvent::ValidationSucceeded, 0)
        .expect("validated");
    DurableAssetImportOperationRepository::new(root.clone())
        .create(operation)
        .expect("create operation");
    let mut staging = LocalAssetStagingWriter::new(root.clone());
    staging
        .begin(&workspace, &operation_id)
        .expect("staging begin");
    staging
        .append(&workspace, &operation_id, 0, b"partial")
        .expect("staging append");

    let _runtime =
        DesktopAssetImportSelectionRuntime::with_app_data_root(root.clone(), "workspace-1", 4)
            .expect("runtime recovery");

    let recovered = DurableAssetImportOperationRepository::new(root.clone())
        .get(&operation_id)
        .expect("get")
        .expect("operation");
    assert_eq!(recovered.state(), AssetImportState::Cancelled);
    assert!(
        !root
            .join("staging/assets")
            .join(hex("workspace-1"))
            .join(format!("{}.part", hex("interrupted-op")))
            .exists()
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn startup_import_cleanup_preserves_original_deletion_reserved_metadata_and_intent() {
    let root = temp_root("startup-reserved-metadata-cleanup");
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let asset = AssetId::from_sha256_hex(&"a".repeat(64)).unwrap();
    let operation_id = AssetImportOperationId::new("startup-reserved-cleanup").unwrap();
    let mut operation = AssetImportOperation::new(
        operation_id.clone(),
        workspace.clone(),
        DocumentId::new("doc-1").unwrap(),
        10,
    )
    .unwrap();
    for event in [
        AssetImportEvent::Begin,
        AssetImportEvent::ValidationSucceeded,
        AssetImportEvent::StagingSucceeded,
        AssetImportEvent::HashingSucceeded,
        AssetImportEvent::ObjectPublished,
    ] {
        operation.apply(event, 0).unwrap();
    }
    operation.record_published_asset(asset.clone()).unwrap();
    operation
        .apply(AssetImportEvent::MetadataPersisted, 0)
        .unwrap();
    operation
        .apply(AssetImportEvent::LinkCleanupFailed, 0)
        .unwrap();
    DurableAssetImportOperationRepository::new(root.clone())
        .create(operation)
        .unwrap();
    let record = AssetCatalogRecord::new(
        AssetMetadata::new(
            asset.clone(),
            AssetFileName::new("fixture.pdf").unwrap(),
            AssetMediaType::new("application/pdf").unwrap(),
            10,
        )
        .unwrap(),
        1,
        AssetPreviewCapability::Pdf,
        AssetExtractionStatus::NotRequested,
    )
    .unwrap();
    DurableAssetMetadataCatalog::new(root.clone())
        .put_import_owned(&workspace, record.clone(), &operation_id)
        .unwrap();
    reserve_import_original(&root, asset.clone());
    let runtime =
        DesktopAssetImportSelectionRuntime::with_app_data_root(root.clone(), "workspace-1", 4)
            .expect("reserved cleanup must stay pending without blocking app start");
    assert_eq!(
        DurableAssetMetadataCatalog::new(root.clone())
            .get(&workspace, &asset)
            .unwrap(),
        Some(record),
        "startup cleanup bypassed the original-deletion reservation"
    );
    assert_eq!(
        DurableAssetImportOperationRepository::new(root)
            .get(&operation_id)
            .unwrap()
            .unwrap()
            .state(),
        AssetImportState::MetadataCleanupRequired
    );
    let pending = runtime.status("workspace-1", operation_id.as_str());
    assert!(pending.ok && pending.retryable, "{pending:?}");
    assert_eq!(pending.state.as_deref(), Some("metadata_cleanup_required"));
}

#[test]
fn startup_cleanup_retains_metadata_referenced_by_archived_canvas() {
    use cabinet_adapters::durable_canvas_repository::DurableCanvasRepository;
    use cabinet_domain::canvas::{
        Canvas, CanvasId, CanvasLifecycleState, CanvasNode, CanvasNodeId, CanvasNodeTarget,
        CanvasPosition,
    };
    use cabinet_ports::canvas_repository::{CanvasRecord, CanvasRepository};
    let root = temp_root("startup-archived-canvas-cleanup");
    let (workspace, asset, operation, record) = seed_startup_cleanup(&root);
    let canvas = Canvas::new(
        CanvasId::new("fixture-canvas").unwrap(),
        vec![CanvasNode::new(
            CanvasNodeId::new("fixture-node").unwrap(),
            CanvasNodeTarget::Attachment(asset.clone()),
            CanvasPosition::new(0, 0),
        )
        .unwrap()],
        vec![],
        CanvasLifecycleState::Archived,
    )
    .unwrap();
    DurableCanvasRepository::new(root.clone())
        .create_canvas(&workspace, CanvasRecord::new(canvas).unwrap())
        .unwrap();
    let _runtime =
        DesktopAssetImportSelectionRuntime::with_app_data_root(root.clone(), "workspace-1", 4)
            .unwrap();
    assert_eq!(
        DurableAssetMetadataCatalog::new(root.clone())
            .get(&workspace, &asset)
            .unwrap(),
        Some(record)
    );
    assert_eq!(
        DurableAssetImportOperationRepository::new(root)
            .get(&operation)
            .unwrap()
            .unwrap()
            .state(),
        AssetImportState::LinkFailed
    );
}

#[test]
fn startup_cleanup_claim_conflict_and_unknown_current_projection_are_preserved_for_retry() {
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;
    for unknown in [false, true] {
        let root = temp_root(if unknown {
            "startup-unknown-current"
        } else {
            "startup-claim-busy"
        });
        let (workspace, asset, operation, record) = seed_startup_cleanup(&root);
        if unknown {
            seed_document(&root, "doc-other");
        }
        let claims = LocalWorkspaceMutationClaim::new(root.clone());
        let lease = if unknown {
            None
        } else {
            Some(claims.acquire(&workspace).unwrap())
        };
        let runtime =
            DesktopAssetImportSelectionRuntime::with_app_data_root(root.clone(), "workspace-1", 4)
                .expect("deferred cleanup must not block application startup");
        assert_eq!(
            DurableAssetMetadataCatalog::new(root.clone())
                .get(&workspace, &asset)
                .unwrap(),
            Some(record)
        );
        assert_eq!(
            DurableAssetImportOperationRepository::new(root.clone())
                .get(&operation)
                .unwrap()
                .unwrap()
                .state(),
            AssetImportState::MetadataCleanupRequired
        );
        assert!(runtime.status("workspace-1", operation.as_str()).retryable);
        drop(lease);
        if !unknown {
            let _next = DesktopAssetImportSelectionRuntime::with_app_data_root(
                root.clone(),
                "workspace-1",
                4,
            )
            .unwrap();
            assert!(DurableAssetMetadataCatalog::new(root)
                .get(&workspace, &asset)
                .unwrap()
                .is_none());
        }
    }
}

fn seed_startup_cleanup(
    root: &PathBuf,
) -> (
    WorkspaceId,
    AssetId,
    AssetImportOperationId,
    AssetCatalogRecord,
) {
    let workspace = WorkspaceId::new("workspace-1").unwrap();
    let asset = AssetId::from_sha256_hex(&"a".repeat(64)).unwrap();
    let operation_id = AssetImportOperationId::new("startup-cleanup-intent").unwrap();
    let mut operation = AssetImportOperation::new(
        operation_id.clone(),
        workspace.clone(),
        DocumentId::new("doc-1").unwrap(),
        10,
    )
    .unwrap();
    for event in [
        AssetImportEvent::Begin,
        AssetImportEvent::ValidationSucceeded,
        AssetImportEvent::StagingSucceeded,
        AssetImportEvent::HashingSucceeded,
        AssetImportEvent::ObjectPublished,
    ] {
        operation.apply(event, 0).unwrap();
    }
    operation.record_published_asset(asset.clone()).unwrap();
    operation
        .apply(AssetImportEvent::MetadataPersisted, 0)
        .unwrap();
    operation
        .apply(AssetImportEvent::LinkCleanupFailed, 0)
        .unwrap();
    DurableAssetImportOperationRepository::new(root.clone())
        .create(operation)
        .unwrap();
    let record = AssetCatalogRecord::new(
        AssetMetadata::new(
            asset.clone(),
            AssetFileName::new("fixture.pdf").unwrap(),
            AssetMediaType::new("application/pdf").unwrap(),
            10,
        )
        .unwrap(),
        1,
        AssetPreviewCapability::Pdf,
        AssetExtractionStatus::NotRequested,
    )
    .unwrap();
    DurableAssetMetadataCatalog::new(root.clone())
        .put_import_owned(&workspace, record.clone(), &operation_id)
        .unwrap();
    (workspace, asset, operation_id, record)
}

#[test]
fn startup_cleanup_does_not_delete_metadata_changed_after_import_intent() {
    let root = temp_root("startup-cleanup-metadata-drift");
    let (workspace, asset, operation, _) = seed_startup_cleanup(&root);
    let mut catalog = DurableAssetMetadataCatalog::new(root.clone());
    catalog.archive(&workspace, &asset).unwrap();
    let changed = catalog.get(&workspace, &asset).unwrap().unwrap();
    let staged_path = root.join("staging/assets").join(hex("workspace-1"))
        .join(format!("{}.part", hex(operation.as_str())));
    fs::create_dir_all(staged_path.parent().unwrap()).unwrap();
    fs::write(&staged_path, b"kept staged fixture").unwrap();
    let before_intent = DurableAssetImportOperationRepository::new(root.clone()).get(&operation).unwrap();
    assert_eq!(changed.lifecycle(), cabinet_domain::asset::AssetLifecycleState::Archived);
    DesktopAssetImportSelectionRuntime::with_app_data_root(root.clone(), "workspace-1", 4)
        .expect("metadata drift must defer cleanup without blocking app startup");
    assert_eq!(catalog.get(&workspace, &asset).unwrap(), Some(changed),
        "old import cleanup intent must not delete a subsequently changed metadata record");
    assert_eq!(fs::read(&staged_path).unwrap(), b"kept staged fixture");
    assert_eq!(DurableAssetImportOperationRepository::new(root.clone()).get(&operation).unwrap(), before_intent);
    assert_eq!(DurableAssetImportOperationRepository::new(root)
        .get(&operation).unwrap().unwrap().state(), AssetImportState::MetadataCleanupRequired);
}

#[test]
fn startup_cleanup_preserves_legacy_or_reimported_metadata_without_owner_proof() {
    for legacy in [true, false] {
        let root = temp_root("startup-cleanup-foreign-owner");
        let (workspace, asset, operation, record) = seed_startup_cleanup(&root);
        let mut catalog = DurableAssetMetadataCatalog::new(root.clone());
        catalog.remove(&workspace, &asset).unwrap();
        if legacy {
            catalog.put(&workspace, record.clone()).unwrap();
        } else {
            catalog.put_import_owned(&workspace, record.clone(),
                &AssetImportOperationId::new("newer-import-same-hash").unwrap()).unwrap();
        }
        let before = DurableAssetImportOperationRepository::new(root.clone()).get(&operation).unwrap();
        DesktopAssetImportSelectionRuntime::with_app_data_root(root.clone(), "workspace-1", 4).unwrap();
        assert_eq!(catalog.get(&workspace, &asset).unwrap(), Some(record));
        assert_eq!(DurableAssetImportOperationRepository::new(root).get(&operation).unwrap(), before);
    }
}

#[test]
fn native_import_runtime_startup_finishes_persisted_metadata_cleanup() {
    let root = temp_root("metadata-cleanup-recovery");
    let workspace = WorkspaceId::new("workspace-1").expect("workspace");
    let operation_id = AssetImportOperationId::new("metadata-cleanup-op").expect("operation id");
    let asset_id = AssetId::from_sha256_hex(&"a".repeat(64)).expect("asset id");
    let mut operation = AssetImportOperation::new(
        operation_id.clone(),
        workspace.clone(),
        DocumentId::new("doc-1").expect("document"),
        10,
    )
    .expect("operation");
    for event in [
        AssetImportEvent::Begin,
        AssetImportEvent::ValidationSucceeded,
        AssetImportEvent::StagingSucceeded,
        AssetImportEvent::HashingSucceeded,
        AssetImportEvent::ObjectPublished,
    ] {
        operation.apply(event, 0).expect("advance");
    }
    operation
        .record_published_asset(asset_id.clone())
        .expect("published asset");
    operation
        .apply(AssetImportEvent::MetadataPersisted, 0)
        .expect("metadata persisted");
    operation
        .apply(AssetImportEvent::LinkCleanupFailed, 0)
        .expect("cleanup intent");
    DurableAssetImportOperationRepository::new(root.clone())
        .create(operation)
        .expect("persist cleanup intent");
    DurableAssetMetadataCatalog::new(root.clone())
        .put_import_owned(
            &workspace,
            AssetCatalogRecord::new(
                AssetMetadata::new(
                    asset_id.clone(),
                    AssetFileName::new("orphan.pdf").expect("file name"),
                    AssetMediaType::new("application/pdf").expect("media type"),
                    10,
                )
                .expect("metadata"),
                1,
                AssetPreviewCapability::Pdf,
                AssetExtractionStatus::NotRequested,
            )
            .expect("record"),
            &operation_id,
        )
        .expect("persist metadata");

    let _runtime =
        DesktopAssetImportSelectionRuntime::with_app_data_root(root.clone(), "workspace-1", 4)
            .expect("startup recovery");

    let recovered = DurableAssetImportOperationRepository::new(root.clone())
        .get(&operation_id)
        .expect("read operation")
        .expect("operation");
    assert_eq!(recovered.state(), AssetImportState::LinkFailed);
    assert_eq!(recovered.asset_id(), Some(&asset_id));
    assert_eq!(
        DurableAssetMetadataCatalog::new(root.clone())
            .get(&workspace, &asset_id)
            .expect("read metadata"),
        None
    );
    assert_eq!(
        DurableAssetAssociationCatalog::new(root.clone())
            .reference_count(&workspace, &asset_id)
            .expect("reference count"),
        0
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn native_import_runtime_reports_pending_cleanup_and_retries_after_next_restart() {
    let root = temp_root("metadata-cleanup-pending");
    let workspace = WorkspaceId::new("workspace-1").expect("workspace");
    let operation_id =
        AssetImportOperationId::new("metadata-cleanup-pending-op").expect("operation id");
    let asset_id = AssetId::from_sha256_hex(&"b".repeat(64)).expect("asset id");
    let mut operation = AssetImportOperation::new(
        operation_id.clone(),
        workspace.clone(),
        DocumentId::new("doc-1").expect("document"),
        10,
    )
    .expect("operation");
    for event in [
        AssetImportEvent::Begin,
        AssetImportEvent::ValidationSucceeded,
        AssetImportEvent::StagingSucceeded,
        AssetImportEvent::HashingSucceeded,
        AssetImportEvent::ObjectPublished,
    ] {
        operation.apply(event, 0).expect("advance");
    }
    operation
        .record_published_asset(asset_id.clone())
        .expect("published asset");
    operation
        .apply(AssetImportEvent::MetadataPersisted, 0)
        .expect("metadata persisted");
    operation
        .apply(AssetImportEvent::LinkCleanupFailed, 0)
        .expect("cleanup intent");
    DurableAssetImportOperationRepository::new(root.clone())
        .create(operation)
        .expect("persist cleanup intent");
    let metadata_path = root
        .join("assets/metadata")
        .join(hex("workspace-1"))
        .join(format!("{}.asset", asset_id.as_str()));
    fs::create_dir_all(&metadata_path).expect("simulate metadata removal failure");

    let runtime =
        DesktopAssetImportSelectionRuntime::with_app_data_root(root.clone(), "workspace-1", 4)
            .expect("startup leaves cleanup intent retryable");
    let pending = runtime.status("workspace-1", operation_id.as_str());
    assert!(pending.ok, "pending={pending:?}");
    assert_eq!(pending.state.as_deref(), Some("metadata_cleanup_required"));
    assert_eq!(
        pending.error_code.as_deref(),
        Some("asset.import.metadata_cleanup_required")
    );
    assert!(pending.retryable);
    assert!(!pending.repair_required);
    assert_eq!(
        DurableAssetImportOperationRepository::new(root.clone())
            .get(&operation_id)
            .expect("read operation")
            .expect("operation")
            .state(),
        AssetImportState::MetadataCleanupRequired
    );

    drop(runtime);
    fs::remove_dir(&metadata_path).expect("remove failure fixture");
    let _restarted =
        DesktopAssetImportSelectionRuntime::with_app_data_root(root.clone(), "workspace-1", 4)
            .expect("retry startup recovery");
    assert_eq!(
        DurableAssetImportOperationRepository::new(root.clone())
            .get(&operation_id)
            .expect("read terminal operation")
            .expect("operation")
            .state(),
        AssetImportState::LinkFailed
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn native_import_runtime_cancel_removes_staging_and_replays_terminal_result() {
    use cabinet_adapters::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
    use cabinet_ports::workspace_mutation_claim::WorkspaceMutationClaimPort;
    let root = temp_root("explicit-cancel");
    let runtime =
        DesktopAssetImportSelectionRuntime::with_app_data_root(root.clone(), "workspace-1", 4)
            .expect("runtime");
    let workspace = WorkspaceId::new("workspace-1").expect("workspace");
    let operation_id = AssetImportOperationId::new("cancel-import-once").expect("operation id");
    let operation = AssetImportOperation::new(
        operation_id.clone(),
        workspace.clone(),
        DocumentId::new("doc-1").expect("document"),
        10,
    )
    .expect("operation");
    DurableAssetImportOperationRepository::new(root.clone())
        .create(operation)
        .expect("create operation");
    let mut staging = LocalAssetStagingWriter::new(root.clone());
    staging
        .begin(&workspace, &operation_id)
        .expect("begin staging");
    staging
        .append(&workspace, &operation_id, 0, b"partial")
        .expect("write partial bytes");
    let staging_path = root
        .join("staging/assets")
        .join(hex("workspace-1"))
        .join(format!("{}.part", hex("cancel-import-once")));
    assert!(staging_path.is_file());

    let before = DurableAssetImportOperationRepository::new(root.clone())
        .get(&operation_id)
        .unwrap();
    let claims = LocalWorkspaceMutationClaim::new(root.clone());
    let lease = claims.acquire(&workspace).unwrap();
    let busy = runtime.cancel("workspace-1", "cancel-import-once");
    assert!(!busy.ok && busy.retryable, "busy={busy:?}");
    assert_eq!(fs::read(&staging_path).unwrap(), b"partial");
    assert_eq!(
        DurableAssetImportOperationRepository::new(root.clone())
            .get(&operation_id)
            .unwrap(),
        before,
    );
    drop(lease);

    let bad_records = root.join("operations/asset-original-deletion/records");
    fs::create_dir_all(bad_records.parent().unwrap()).unwrap();
    fs::write(&bad_records, b"invalid namespace").unwrap();
    let unknown = runtime.cancel("workspace-1", "cancel-import-once");
    assert!(!unknown.ok, "unknown={unknown:?}");
    assert_eq!(fs::read(&staging_path).unwrap(), b"partial");
    assert_eq!(
        DurableAssetImportOperationRepository::new(root.clone())
            .get(&operation_id)
            .unwrap(),
        before,
    );
    fs::remove_file(&bad_records).unwrap();
    reserve_import_original(&root, AssetId::from_sha256_hex(&"a".repeat(64)).unwrap());

    let cancelled = runtime.cancel("workspace-1", "cancel-import-once");
    assert!(cancelled.ok, "cancelled={cancelled:?}");
    assert_eq!(cancelled.state.as_deref(), Some("cancelled"));
    assert!(!staging_path.exists());
    let replay = runtime.cancel("workspace-1", "cancel-import-once");
    assert!(replay.ok, "replay={replay:?}");
    assert_eq!(replay.state.as_deref(), Some("cancelled"));
    assert!(!root.join("assets/objects").exists());
    assert!(!root.join("assets/metadata").exists());
    assert!(!root.join("assets/associations").exists());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn native_import_cancel_requires_an_explicit_app_root() {
    let runtime = DesktopAssetImportSelectionRuntime::new(4).unwrap();
    let response = runtime.cancel("workspace-1", "cancel-without-root");
    assert!(!response.ok && !response.retryable);
    assert_eq!(
        response.error_code.as_deref(),
        Some("asset_import.runtime_unavailable"),
    );
}

#[test]
fn native_import_runtime_start_returns_durable_selected_status_before_execution() {
    let root = temp_root("start-status");
    seed_document(&root, "doc-1");
    let source = root.join("source.txt");
    fs::write(&source, b"status-content").expect("source");
    let runtime =
        DesktopAssetImportSelectionRuntime::with_app_data_root(root.clone(), "workspace-1", 4)
            .expect("runtime");
    let selected = runtime.register_selected_paths(vec![source]);
    let request = DesktopAssetImportRequestDto {
        workspace_id: "workspace-1".into(),
        document_id: "doc-1".into(),
        handle: selected.data.expect("selection").files[0].handle.clone(),
        label: "Source".into(),
    };

    let started = runtime.start(request.clone());
    assert!(started.ok);
    assert_eq!(started.state.as_deref(), Some("selected"));
    let operation_id = started.operation_id.expect("operation id");
    assert_eq!(
        runtime
            .status("workspace-1", &operation_id)
            .state
            .as_deref(),
        Some("selected")
    );

    let completed = runtime.run_started(request, &operation_id);
    assert!(completed.ok, "completed={completed:?}");
    let status = runtime.status("workspace-1", &operation_id);
    assert_eq!(status.state.as_deref(), Some("recovery_required"));
    assert!(status.repair_required);
    let _ = fs::remove_dir_all(root);
}

fn seed_document(root: &std::path::Path, id: &str) {
    let document_id = DocumentId::new(id).expect("document id");
    let metadata = DocumentMetadata::new(
        document_id.clone(),
        DocumentTitle::new("Asset Host").expect("title"),
        DocumentPath::new("asset-host.md").expect("path"),
    )
    .expect("metadata");
    let snapshot = CurrentDocumentSnapshot::new(
        document_id,
        DocumentBody::new(
            "# Asset Host",
            DocumentBodyPolicy::new(1024).expect("body policy"),
        )
        .expect("body"),
    );
    let mut repository = LocalDocumentRepository::new(root.join("authoring-current"));
    repository
        .put_current(
            &WorkspaceId::new("workspace-1").expect("workspace"),
            CurrentDocumentRecord::new(metadata, snapshot).expect("record"),
        )
        .expect("put document");
}

fn temp_root(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let root = std::env::temp_dir().join(format!(
        "sponzey-asset-operation-runtime-{name}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&root).expect("root");
    root
}

fn hex(value: &str) -> String {
    value
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
