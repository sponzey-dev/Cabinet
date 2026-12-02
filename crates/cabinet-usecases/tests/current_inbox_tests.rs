use cabinet_domain::{
    capture_note::{
        CaptureFacts, CaptureInboxMetadata, CaptureInboxStatus, CaptureMetadataRevision,
        CaptureOrigin, CaptureTimestamp,
    },
    document::{DocumentBody, DocumentBodyPolicy, DocumentId},
    document_revision::DocumentOperationId,
    version::{DocumentSnapshotRef, VersionAuthor, VersionEntry, VersionId, VersionSummary},
    workspace::WorkspaceId,
};
use cabinet_ports::{
    capture_inbox_metadata::*,
    capture_inbox_query::*,
    committed_version_record_reader::*,
    current_document_version::*,
    document_existence::*,
    version_store::{VersionRecord, VersionSnapshot},
};
use cabinet_usecases::{current_inbox::*, list_inbox::ListInboxInput};
use std::cell::Cell;

struct Memory {
    live: bool,
    corrupt: bool,
    reads: Cell<usize>,
    metadata: CaptureInboxMetadata,
}
impl Memory {
    fn new(live: bool) -> Self {
        Self {
            live,
            corrupt: false,
            reads: Cell::new(0),
            metadata: CaptureInboxMetadata::pending(CaptureFacts::new(
                DocumentOperationId::new("capture-op").unwrap(),
                doc(),
                CaptureTimestamp::new(10).unwrap(),
                CaptureOrigin::GlobalShortcut,
            )),
        }
    }
}
fn doc() -> DocumentId {
    DocumentId::new("doc-1").unwrap()
}
impl CaptureInboxMetadataPageReader for Memory {
    fn list_inbox_metadata(
        &self,
        _: &WorkspaceId,
        _: Option<&str>,
        _: Option<CaptureInboxStatus>,
        _: usize,
    ) -> Result<CaptureInboxMetadataPage, CaptureInboxQueryError> {
        Ok(CaptureInboxMetadataPage::new(
            vec![self.metadata.clone()],
            Some("next-page".into()),
        ))
    }
}
impl CaptureInboxMetadataRepositoryPort for Memory {
    fn load_current(
        &self,
        _: &WorkspaceId,
        _: &DocumentId,
    ) -> Result<Option<CaptureInboxMetadata>, CaptureInboxMetadataRepositoryError> {
        Ok(Some(self.metadata.clone()))
    }
    fn create_pending(
        &mut self,
        _: &WorkspaceId,
        _: CaptureInboxMetadata,
    ) -> Result<CaptureInboxMetadataCreate, CaptureInboxMetadataRepositoryError> {
        panic!("query wrote metadata")
    }
    fn compare_and_replace(
        &mut self,
        _: &WorkspaceId,
        _: &DocumentId,
        _: CaptureMetadataRevision,
        _: CaptureInboxMetadata,
    ) -> Result<CaptureInboxMetadataCompareAndReplace, CaptureInboxMetadataRepositoryError> {
        panic!("query wrote metadata")
    }
}
impl DocumentExistenceReader for Memory {
    fn exists(&self, _: &WorkspaceId, _: &DocumentId) -> Result<bool, DocumentExistenceError> {
        Ok(self.live)
    }
}
impl CurrentDocumentVersionPointerPort for Memory {
    fn load_current_version(
        &self,
        _: &WorkspaceId,
        _: &DocumentId,
    ) -> Result<Option<VersionId>, CurrentDocumentVersionPointerError> {
        Ok(Some(VersionId::new("current-v2").unwrap()))
    }
    fn compare_and_set_current_version(
        &mut self,
        _: &WorkspaceId,
        _: &DocumentId,
        _: Option<&VersionId>,
        _: VersionId,
    ) -> Result<(), CurrentDocumentVersionPointerError> {
        panic!("query wrote pointer")
    }
}
impl CommittedVersionRecordReader for Memory {
    fn get_committed_version_record(
        &self,
        _: &WorkspaceId,
        document: &DocumentId,
        version: &VersionId,
    ) -> Result<Option<VersionRecord>, CommittedVersionRecordReadError> {
        self.reads.set(self.reads.get() + 1);
        assert_eq!(document, &doc());
        assert_eq!(version.as_str(), "current-v2");
        if self.corrupt {
            return Err(CommittedVersionRecordReadError::CorruptedRecord);
        }
        let snapshot = DocumentSnapshotRef::new("snapshot-v2").unwrap();
        let entry = VersionEntry::new(
            version.clone(),
            doc(),
            snapshot.clone(),
            VersionAuthor::new("local").unwrap(),
            VersionSummary::new("synthetic").unwrap(),
        )
        .unwrap();
        Ok(Some(
            VersionRecord::new(
                entry,
                VersionSnapshot::new(
                    doc(),
                    snapshot,
                    DocumentBody::new(
                        "# 새 제목\n본문 비공개",
                        DocumentBodyPolicy::new(4096).unwrap(),
                    )
                    .unwrap(),
                ),
            )
            .unwrap(),
        ))
    }
}
fn read(memory: &Memory, revision: u64) -> Result<CurrentInboxDocument, CurrentInboxError> {
    ReadCurrentInboxDocumentUsecase::new().execute(
        CurrentInboxDocumentInput::new("workspace-1", "doc-1", revision),
        memory,
        memory,
        memory,
        memory,
    )
}
#[test]
fn reads_exact_current_version_title_without_history_or_write_ports() {
    let memory = Memory::new(true);
    let output = read(&memory, 1).unwrap();
    assert_eq!(output.document_id(), &doc());
    assert_eq!(output.title().as_str(), "새 제목");
    assert_eq!(memory.reads.get(), 1);
    let page = ListCurrentInboxUsecase::new()
        .execute(
            ListInboxInput::new("workspace-1", None, None, 20),
            &memory,
            &memory,
            &memory,
            &memory,
        )
        .unwrap();
    assert_eq!(page.items()[0].title().as_str(), "새 제목");
    assert_eq!(page.items()[0].item().document_id(), &doc());
}
#[test]
fn deleted_current_is_hidden_even_when_pointer_and_history_remain_and_cursor_is_preserved() {
    let memory = Memory::new(false);
    assert_eq!(read(&memory, 1).err(), Some(CurrentInboxError::NotFound));
    let page = ListCurrentInboxUsecase::new()
        .execute(
            ListInboxInput::new("workspace-1", None, None, 20),
            &memory,
            &memory,
            &memory,
            &memory,
        )
        .unwrap();
    assert!(page.items().is_empty());
    assert_eq!(page.next_cursor(), Some("next-page"));
    assert_eq!(memory.reads.get(), 0);
}
#[test]
fn stale_token_and_invalid_revision_fail_before_reading_current_body() {
    let memory = Memory::new(true);
    assert_eq!(
        read(&memory, 2).err(),
        Some(CurrentInboxError::StaleRevision)
    );
    assert_eq!(
        read(&memory, 0).err(),
        Some(CurrentInboxError::InvalidInput)
    );
    assert_eq!(memory.reads.get(), 0);
}
#[test]
fn corrupt_current_version_returns_no_title_or_identity_in_output() {
    let mut memory = Memory::new(true);
    memory.corrupt = true;
    assert_eq!(
        read(&memory, 1).err(),
        Some(CurrentInboxError::CorruptedData)
    );
}
