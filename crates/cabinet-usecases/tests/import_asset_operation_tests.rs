use cabinet_domain::asset::{
    AssetAssociation, AssetCatalogRecord, AssetId, AssetImportDescriptor, AssetImportHandle,
};
use cabinet_domain::asset_import_operation::{
    AssetImportOperation, AssetImportOperationId, AssetImportState,
};
use cabinet_domain::asset_search_projection_work::{
    AssetSearchProjectionWork, AssetSearchProjectionWorkState,
};
use cabinet_domain::document::DocumentId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::asset_association_catalog::{
    AssetAssociationCatalog, AssetAssociationCatalogError, AssetAssociationLinkOutcome,
    AssetAssociationUnlinkOutcome,
};
use cabinet_ports::asset_import_operation_repository::{
    AssetImportOperationCreateOutcome, AssetImportOperationRepository,
    AssetImportOperationRepositoryError,
};
use cabinet_ports::asset_import_source::{
    AssetImportChunk, AssetImportSource, AssetImportSourceError,
};
use cabinet_ports::asset_metadata_catalog::{
    AssetMetadataCatalog, AssetMetadataCatalogError, AssetMetadataPage, AssetMetadataPutOutcome,
    AssetMetadataRemoveOutcome,
};
use cabinet_ports::asset_object_publisher::{
    AssetObjectPublishError, AssetObjectPublishOutcome, AssetObjectPublisher, PublishedAssetObject,
};
use cabinet_ports::asset_search_projection_recovery::{
    AssetSearchProjectionRecoveryError, AssetSearchProjectionRecoveryRecordOutcome,
    AssetSearchProjectionRecoveryRepository,
};
use cabinet_ports::asset_search_projection_work::{
    AssetSearchProjectionEnqueueOutcome, AssetSearchProjectionWorkRepository,
    AssetSearchProjectionWorkRepositoryError,
};
use cabinet_ports::asset_staging::{AssetStagingError, AssetStagingWriter, StagedAsset};
use cabinet_ports::document_existence::{DocumentExistenceError, DocumentExistenceReader};
use cabinet_ports::imported_asset_document_link::{
    ImportedAssetDocumentLinkError, ImportedAssetDocumentLinkOutcome, ImportedAssetDocumentLinkPort,
};
use cabinet_usecases::asset_import::{
    AssetSearchProjectionHandoff, ImportAssetInput, ImportAssetProductEvent,
    ImportAssetProductLogger, ImportAssetUsecase, ImportAssetWithSearchProjectionUsecase,
};

const HASH: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

#[test]
fn import_usecase_completes_object_metadata_association_operation_and_log() {
    let source = Source;
    let mut writer = Writer::default();
    let mut publisher = Publisher { fail: false };
    let mut metadata = Metadata::default();
    let mut associations = Associations::default();
    let mut operations = Operations::default();
    let mut logger = Logger::default();
    let output = ImportAssetUsecase::new()
        .execute(
            input(),
            &Documents,
            &source,
            &mut writer,
            &mut publisher,
            &mut metadata,
            &mut associations,
            &mut operations,
            &mut logger,
        )
        .expect("import");
    assert_eq!(output.asset_id().as_str(), HASH);
    assert_eq!(
        operations.current.as_ref().expect("operation").state(),
        AssetImportState::Completed
    );
    assert_eq!(metadata.records.len(), 1);
    assert_eq!(associations.records.len(), 1);
    assert_eq!(
        logger.events,
        vec![ImportAssetProductEvent::Completed {
            operation_id: "import-1".into(),
            document_id: "doc-1".into()
        }]
    );
}

#[test]
fn import_with_search_projection_enqueues_after_metadata_commit_without_rollback_on_failure() {
    let mut success_queue = ProjectionQueue::default();
    let mut success_metadata = Metadata::default();
    let output = ImportAssetWithSearchProjectionUsecase::new()
        .execute(
            input(),
            &Documents,
            &Source,
            &mut Writer::default(),
            &mut Publisher { fail: false },
            &mut success_metadata,
            &mut Associations::default(),
            &mut Operations::default(),
            &mut Logger::default(),
            &mut success_queue,
            &mut Recovery::default(),
        )
        .expect("import completes");
    assert_eq!(output.handoff(), AssetSearchProjectionHandoff::Enqueued);
    assert_eq!(success_queue.work.len(), 1);

    let mut failed_queue = ProjectionQueue {
        fail: true,
        ..ProjectionQueue::default()
    };
    let mut failed_metadata = Metadata::default();
    let mut failed_recovery = Recovery::default();
    let output = ImportAssetWithSearchProjectionUsecase::new()
        .execute(
            input(),
            &Documents,
            &Source,
            &mut Writer::default(),
            &mut Publisher { fail: false },
            &mut failed_metadata,
            &mut Associations::default(),
            &mut Operations::default(),
            &mut Logger::default(),
            &mut failed_queue,
            &mut failed_recovery,
        )
        .expect("canonical import remains successful");
    assert_eq!(
        output.handoff(),
        AssetSearchProjectionHandoff::RecoveryRequired
    );
    assert_eq!(failed_metadata.records.len(), 1);
    assert_eq!(failed_recovery.records.len(), 1);
}

#[test]
fn import_usecase_persists_publish_failure_and_safe_product_log() {
    let mut operations = Operations::default();
    let mut logger = Logger::default();
    let error = ImportAssetUsecase::new()
        .execute(
            input(),
            &Documents,
            &Source,
            &mut Writer::default(),
            &mut Publisher { fail: true },
            &mut Metadata::default(),
            &mut Associations::default(),
            &mut operations,
            &mut logger,
        )
        .expect_err("publish failure");
    assert_eq!(error.code(), "asset_publish.storage_unavailable");
    assert_eq!(
        operations.current.expect("operation").state(),
        AssetImportState::ObjectPublishFailed
    );
    assert_eq!(
        logger.events,
        vec![ImportAssetProductEvent::Failed {
            operation_id: "import-1".into(),
            error_code: "asset_publish.storage_unavailable"
        }]
    );
}

#[test]
fn import_usecase_maps_staging_metadata_and_link_failures_to_exact_states() {
    let mut staging_operations = Operations::default();
    let mut staging_logs = Logger::default();
    ImportAssetUsecase::new()
        .execute(
            input(),
            &Documents,
            &Source,
            &mut Writer {
                fail: true,
                ..Writer::default()
            },
            &mut Publisher { fail: false },
            &mut Metadata::default(),
            &mut Associations::default(),
            &mut staging_operations,
            &mut staging_logs,
        )
        .expect_err("staging");
    assert_eq!(
        staging_operations
            .current
            .expect("staging operation")
            .state(),
        AssetImportState::StagingFailed
    );

    let mut metadata_operations = Operations::default();
    let mut metadata_logs = Logger::default();
    ImportAssetUsecase::new()
        .execute(
            input(),
            &Documents,
            &Source,
            &mut Writer::default(),
            &mut Publisher { fail: false },
            &mut Metadata {
                fail: true,
                ..Metadata::default()
            },
            &mut Associations::default(),
            &mut metadata_operations,
            &mut metadata_logs,
        )
        .expect_err("metadata");
    assert_eq!(
        metadata_operations
            .current
            .expect("metadata operation")
            .state(),
        AssetImportState::MetadataPersistFailed
    );

    let mut link_operations = Operations::default();
    let mut link_logs = Logger::default();
    ImportAssetUsecase::new()
        .execute(
            input(),
            &Documents,
            &Source,
            &mut Writer::default(),
            &mut Publisher { fail: false },
            &mut Metadata::default(),
            &mut Associations {
                fail: true,
                ..Associations::default()
            },
            &mut link_operations,
            &mut link_logs,
        )
        .expect_err("link");
    assert_eq!(
        link_operations.current.expect("link operation").state(),
        AssetImportState::LinkFailed
    );
    assert_eq!(staging_logs.events.len(), 1);
    assert_eq!(metadata_logs.events.len(), 1);
    assert_eq!(link_logs.events.len(), 1);
}

#[test]
fn definite_link_conflict_removes_only_metadata_created_by_this_import() {
    let mut new_metadata = Metadata::default();
    let failed = ImportAssetUsecase::new()
        .execute(
            input(),
            &Documents,
            &Source,
            &mut Writer::default(),
            &mut Publisher { fail: false },
            &mut new_metadata,
            &mut FailingLinker(ImportedAssetDocumentLinkError::CurrentConflict),
            &mut Operations::default(),
            &mut Logger::default(),
        )
        .expect_err("current conflict");
    assert_eq!(failed.code(), "imported_asset_link.current_conflict");
    assert!(new_metadata.records.is_empty());

    let mut existing_metadata = Metadata::default();
    ImportAssetUsecase::new()
        .execute(
            input(),
            &Documents,
            &Source,
            &mut Writer::default(),
            &mut Publisher { fail: false },
            &mut existing_metadata,
            &mut LinkOnlyDocumentPort::default(),
            &mut Operations::default(),
            &mut Logger::default(),
        )
        .expect("existing asset setup");
    assert_eq!(existing_metadata.records.len(), 1);

    let failed = ImportAssetUsecase::new()
        .execute(
            input(),
            &Documents,
            &Source,
            &mut Writer::default(),
            &mut Publisher { fail: false },
            &mut existing_metadata,
            &mut FailingLinker(ImportedAssetDocumentLinkError::CurrentConflict),
            &mut Operations::default(),
            &mut Logger::default(),
        )
        .expect_err("current conflict on existing metadata");
    assert_eq!(failed.code(), "imported_asset_link.current_conflict");
    assert_eq!(existing_metadata.records.len(), 1);

    let mut recovery_metadata = Metadata::default();
    let failed = ImportAssetUsecase::new()
        .execute(
            input(),
            &Documents,
            &Source,
            &mut Writer::default(),
            &mut Publisher { fail: false },
            &mut recovery_metadata,
            &mut FailingLinker(ImportedAssetDocumentLinkError::RecoveryRequired),
            &mut Operations::default(),
            &mut Logger::default(),
        )
        .expect_err("link recovery required");
    assert_eq!(failed.code(), "imported_asset_link.recovery_required");
    assert_eq!(recovery_metadata.records.len(), 1);
}

#[test]
fn failed_metadata_compensation_keeps_operation_retryable() {
    let mut operations = Operations::default();
    let mut metadata = Metadata {
        fail_remove: true,
        ..Metadata::default()
    };

    let error = ImportAssetUsecase::new()
        .execute(
            input(),
            &Documents,
            &Source,
            &mut Writer::default(),
            &mut Publisher { fail: false },
            &mut metadata,
            &mut FailingLinker(ImportedAssetDocumentLinkError::CurrentConflict),
            &mut operations,
            &mut Logger::default(),
        )
        .expect_err("metadata compensation failure");

    assert_eq!(error.code(), "asset_metadata.storage_unavailable");
    assert_eq!(metadata.records.len(), 1, "failed cleanup leaves metadata");
    let operation = operations.current.expect("durable operation");
    assert!(
        !operation.state().is_terminal(),
        "failed compensation must remain recoverable, state={:?}",
        operation.state()
    );
    assert_eq!(operation.state(), AssetImportState::MetadataCleanupRequired);
    assert_eq!(operation.asset_id().map(AssetId::as_str), Some(HASH));
}

#[test]
fn import_usecase_rejects_missing_document_before_storage_mutation() {
    let mut operations = Operations::default();
    let mut logger = Logger::default();
    let error = ImportAssetUsecase::new()
        .execute(
            input(),
            &MissingDocuments,
            &Source,
            &mut Writer::default(),
            &mut Publisher { fail: false },
            &mut Metadata::default(),
            &mut Associations::default(),
            &mut operations,
            &mut logger,
        )
        .expect_err("missing document");
    assert_eq!(error.code(), "asset_import.document_not_found");
    assert!(operations.current.is_none());
    assert_eq!(logger.events.len(), 1);
}

#[test]
fn import_usecase_accepts_a_link_only_document_port() {
    let mut linker = LinkOnlyDocumentPort::default();
    let output = ImportAssetUsecase::new()
        .execute(
            input(),
            &Documents,
            &Source,
            &mut Writer::default(),
            &mut Publisher { fail: false },
            &mut Metadata::default(),
            &mut linker,
            &mut Operations::default(),
            &mut Logger::default(),
        )
        .expect("import through narrow link port");

    assert_eq!(output.asset_id().as_str(), HASH);
    assert_eq!(linker.records.len(), 1);
    assert_eq!(linker.records[0].document_id().as_str(), "doc-1");
}

struct Source;
struct Documents;
struct MissingDocuments;
impl DocumentExistenceReader for Documents {
    fn exists(&self, _: &WorkspaceId, _: &DocumentId) -> Result<bool, DocumentExistenceError> {
        Ok(true)
    }
}
impl DocumentExistenceReader for MissingDocuments {
    fn exists(&self, _: &WorkspaceId, _: &DocumentId) -> Result<bool, DocumentExistenceError> {
        Ok(false)
    }
}
impl AssetImportSource for Source {
    fn describe(
        &self,
        handle: &AssetImportHandle,
    ) -> Result<AssetImportDescriptor, AssetImportSourceError> {
        AssetImportDescriptor::new(handle.clone(), "notes.txt", "text/plain", 3)
            .map_err(|_| AssetImportSourceError::UnsafeSource)
    }
    fn read_chunk(
        &self,
        _handle: &AssetImportHandle,
        offset: u64,
        max: usize,
    ) -> Result<AssetImportChunk, AssetImportSourceError> {
        let bytes: Vec<u8> = b"abc"[offset as usize..]
            .iter()
            .copied()
            .take(max)
            .collect();
        let eof = offset + bytes.len() as u64 == 3;
        AssetImportChunk::new(offset, bytes, eof, max)
    }
}
#[derive(Default)]
struct Writer {
    bytes: Vec<u8>,
    fail: bool,
}
impl AssetStagingWriter for Writer {
    fn begin(
        &mut self,
        _: &WorkspaceId,
        _: &AssetImportOperationId,
    ) -> Result<(), AssetStagingError> {
        if self.fail {
            return Err(AssetStagingError::StorageUnavailable);
        }
        self.bytes.clear();
        Ok(())
    }
    fn append(
        &mut self,
        _: &WorkspaceId,
        _: &AssetImportOperationId,
        _: u64,
        bytes: &[u8],
    ) -> Result<(), AssetStagingError> {
        self.bytes.extend_from_slice(bytes);
        Ok(())
    }
    fn finalize(
        &mut self,
        _: &WorkspaceId,
        op: &AssetImportOperationId,
        expected: u64,
    ) -> Result<StagedAsset, AssetStagingError> {
        StagedAsset::new(op.clone(), self.bytes.len() as u64, expected)
    }
    fn cleanup(
        &mut self,
        _: &WorkspaceId,
        _: &AssetImportOperationId,
    ) -> Result<(), AssetStagingError> {
        Ok(())
    }
}
struct Publisher {
    fail: bool,
}
impl AssetObjectPublisher for Publisher {
    fn publish(
        &mut self,
        _: &WorkspaceId,
        _: &AssetImportOperationId,
        size: u64,
    ) -> Result<PublishedAssetObject, AssetObjectPublishError> {
        if self.fail {
            Err(AssetObjectPublishError::StorageUnavailable)
        } else {
            PublishedAssetObject::new(
                AssetId::from_sha256_hex(HASH).unwrap(),
                size,
                AssetObjectPublishOutcome::Created,
            )
        }
    }
}
#[derive(Default)]
struct Metadata {
    records: Vec<AssetCatalogRecord>,
    owners: Vec<(AssetId, AssetImportOperationId)>,
    fail: bool,
    fail_remove: bool,
}

#[derive(Default)]
struct ProjectionQueue {
    work: Vec<AssetSearchProjectionWork>,
    fail: bool,
}

#[derive(Default)]
struct Recovery {
    records: Vec<cabinet_domain::asset_search_projection_work::AssetSearchProjectionRecovery>,
}
impl AssetSearchProjectionRecoveryRepository for Recovery {
    fn record(
        &mut self,
        recovery: cabinet_domain::asset_search_projection_work::AssetSearchProjectionRecovery,
    ) -> Result<AssetSearchProjectionRecoveryRecordOutcome, AssetSearchProjectionRecoveryError>
    {
        self.records.push(recovery);
        Ok(AssetSearchProjectionRecoveryRecordOutcome::Recorded)
    }
    fn list_pending(
        &self,
        _: usize,
    ) -> Result<
        Vec<cabinet_domain::asset_search_projection_work::AssetSearchProjectionRecovery>,
        AssetSearchProjectionRecoveryError,
    > {
        Ok(Vec::new())
    }
    fn complete(
        &mut self,
        _: cabinet_domain::asset_search_projection_work::AssetSearchProjectionRecovery,
    ) -> Result<(), AssetSearchProjectionRecoveryError> {
        Ok(())
    }
}

impl AssetSearchProjectionWorkRepository for ProjectionQueue {
    fn enqueue(
        &mut self,
        work: AssetSearchProjectionWork,
    ) -> Result<AssetSearchProjectionEnqueueOutcome, AssetSearchProjectionWorkRepositoryError> {
        if self.fail {
            return Err(AssetSearchProjectionWorkRepositoryError::StorageUnavailable);
        }
        self.work.push(work);
        Ok(AssetSearchProjectionEnqueueOutcome::Enqueued)
    }

    fn get(
        &self,
        _: &AssetSearchProjectionWork,
    ) -> Result<Option<AssetSearchProjectionWork>, AssetSearchProjectionWorkRepositoryError> {
        Ok(None)
    }

    fn replace(
        &mut self,
        _: AssetSearchProjectionWork,
        _: AssetSearchProjectionWorkState,
    ) -> Result<(), AssetSearchProjectionWorkRepositoryError> {
        unreachable!()
    }

    fn list_resumable(
        &self,
        _: usize,
    ) -> Result<Vec<AssetSearchProjectionWork>, AssetSearchProjectionWorkRepositoryError> {
        Ok(Vec::new())
    }
}
impl AssetMetadataCatalog for Metadata {
    fn put_import_owned(
        &mut self,
        workspace: &WorkspaceId,
        record: AssetCatalogRecord,
        operation: &AssetImportOperationId,
    ) -> Result<AssetMetadataPutOutcome, AssetMetadataCatalogError> {
        let id = record.metadata().id().clone();
        let outcome = self.put(workspace, record)?;
        if outcome == AssetMetadataPutOutcome::Created {
            self.owners.push((id, operation.clone()));
        }
        Ok(outcome)
    }
    fn remove_import_owned(
        &mut self,
        workspace: &WorkspaceId,
        id: &AssetId,
        operation: &AssetImportOperationId,
    ) -> Result<AssetMetadataRemoveOutcome, AssetMetadataCatalogError> {
        if !self
            .owners
            .iter()
            .any(|(asset, owner)| asset == id && owner == operation)
        {
            return Err(AssetMetadataCatalogError::Conflict);
        }
        let result = self.remove(workspace, id)?;
        self.owners.retain(|(asset, _)| asset != id);
        Ok(result)
    }
    fn put(
        &mut self,
        _: &WorkspaceId,
        record: AssetCatalogRecord,
    ) -> Result<AssetMetadataPutOutcome, AssetMetadataCatalogError> {
        if self.fail {
            return Err(AssetMetadataCatalogError::StorageUnavailable);
        }
        if self
            .records
            .iter()
            .any(|existing| existing.metadata().id() == record.metadata().id())
        {
            return Ok(AssetMetadataPutOutcome::AlreadyPresent);
        }
        self.records.push(record);
        Ok(AssetMetadataPutOutcome::Created)
    }
    fn get(
        &self,
        _: &WorkspaceId,
        asset_id: &AssetId,
    ) -> Result<Option<AssetCatalogRecord>, AssetMetadataCatalogError> {
        Ok(self
            .records
            .iter()
            .find(|record| record.metadata().id() == asset_id)
            .cloned())
    }
    fn list(
        &self,
        _: &WorkspaceId,
        _: Option<&str>,
        _: usize,
    ) -> Result<AssetMetadataPage, AssetMetadataCatalogError> {
        Ok(AssetMetadataPage::new(vec![], None))
    }
    fn remove(
        &mut self,
        _: &WorkspaceId,
        asset_id: &AssetId,
    ) -> Result<AssetMetadataRemoveOutcome, AssetMetadataCatalogError> {
        if self.fail_remove {
            return Err(AssetMetadataCatalogError::StorageUnavailable);
        }
        let before = self.records.len();
        self.records
            .retain(|record| record.metadata().id() != asset_id);
        Ok(if self.records.len() == before {
            AssetMetadataRemoveOutcome::NotPresent
        } else {
            AssetMetadataRemoveOutcome::Removed
        })
    }
}
#[derive(Default)]
struct Associations {
    records: Vec<AssetAssociation>,
    fail: bool,
}

#[derive(Default)]
struct LinkOnlyDocumentPort {
    records: Vec<AssetAssociation>,
}
struct FailingLinker(ImportedAssetDocumentLinkError);
impl ImportedAssetDocumentLinkPort for FailingLinker {
    fn link_imported_asset(
        &mut self,
        _: &WorkspaceId,
        _: AssetAssociation,
    ) -> Result<ImportedAssetDocumentLinkOutcome, ImportedAssetDocumentLinkError> {
        Err(self.0)
    }
}
impl ImportedAssetDocumentLinkPort for LinkOnlyDocumentPort {
    fn link_imported_asset(
        &mut self,
        _: &WorkspaceId,
        association: AssetAssociation,
    ) -> Result<ImportedAssetDocumentLinkOutcome, ImportedAssetDocumentLinkError> {
        self.records.push(association);
        Ok(ImportedAssetDocumentLinkOutcome::Linked)
    }
}
impl AssetAssociationCatalog for Associations {
    fn link(
        &mut self,
        _: &WorkspaceId,
        record: AssetAssociation,
    ) -> Result<AssetAssociationLinkOutcome, AssetAssociationCatalogError> {
        if self.fail {
            return Err(AssetAssociationCatalogError::StorageUnavailable);
        }
        self.records.push(record);
        Ok(AssetAssociationLinkOutcome::Linked)
    }
    fn unlink(
        &mut self,
        _: &WorkspaceId,
        _: &AssetId,
        _: &DocumentId,
    ) -> Result<AssetAssociationUnlinkOutcome, AssetAssociationCatalogError> {
        Ok(AssetAssociationUnlinkOutcome::NotLinked)
    }
    fn list_documents(
        &self,
        _: &WorkspaceId,
        _: &AssetId,
        _: usize,
    ) -> Result<Vec<AssetAssociation>, AssetAssociationCatalogError> {
        Ok(vec![])
    }
    fn list_assets(
        &self,
        _: &WorkspaceId,
        _: &DocumentId,
        _: usize,
    ) -> Result<Vec<AssetAssociation>, AssetAssociationCatalogError> {
        Ok(vec![])
    }
    fn reference_count(
        &self,
        _: &WorkspaceId,
        _: &AssetId,
    ) -> Result<u64, AssetAssociationCatalogError> {
        Ok(0)
    }
}
#[derive(Default)]
struct Operations {
    current: Option<AssetImportOperation>,
    history: Vec<AssetImportState>,
}
impl AssetImportOperationRepository for Operations {
    fn create(
        &mut self,
        op: AssetImportOperation,
    ) -> Result<AssetImportOperationCreateOutcome, AssetImportOperationRepositoryError> {
        self.history.push(op.state());
        self.current = Some(op);
        Ok(AssetImportOperationCreateOutcome::Created)
    }
    fn get(
        &self,
        _: &AssetImportOperationId,
    ) -> Result<Option<AssetImportOperation>, AssetImportOperationRepositoryError> {
        Ok(self.current.clone())
    }
    fn replace(
        &mut self,
        op: AssetImportOperation,
        expected: AssetImportState,
    ) -> Result<(), AssetImportOperationRepositoryError> {
        if self.current.as_ref().map(|v| v.state()) != Some(expected) {
            return Err(AssetImportOperationRepositoryError::Conflict);
        }
        self.history.push(op.state());
        self.current = Some(op);
        Ok(())
    }
    fn list_active(
        &self,
        _: &WorkspaceId,
        _: usize,
    ) -> Result<Vec<AssetImportOperation>, AssetImportOperationRepositoryError> {
        Ok(vec![])
    }
}
#[derive(Default)]
struct Logger {
    events: Vec<ImportAssetProductEvent>,
}
impl ImportAssetProductLogger for Logger {
    fn write_product(&mut self, event: ImportAssetProductEvent) {
        self.events.push(event);
    }
}
fn input() -> ImportAssetInput {
    ImportAssetInput::new("workspace-1", "doc-1", "import-1", "picker:1", "Notes", 2)
        .expect("input")
}
