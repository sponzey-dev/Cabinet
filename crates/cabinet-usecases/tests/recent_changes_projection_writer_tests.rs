use cabinet_domain::{
    document::{DocumentBody, DocumentBodyPolicy, DocumentId},
    projection_work::{ProjectionChangeKind, ProjectionKind, ProjectionWorkIdentity},
    version::VersionId,
    workspace::WorkspaceId,
};
use cabinet_ports::{
    current_document_version::{
        CurrentDocumentVersionPointerError, CurrentDocumentVersionPointerPort,
    },
    knowledge_recent_changes_projection::{
        KnowledgeRecentChangesProjectionPort, KnowledgeRecentChangesProjectionPortError,
    },
    markdown_parser::ParsedMarkdown,
    projection_writer::{ProjectionWriteError, VersionedProjectionWriter},
};
use cabinet_usecases::recent_changes_projection_writer::RecentChangesProjectionWriter;

#[test]
fn writer_projects_only_current_work_with_a_canonical_change_time() {
    let pointer = Pointer;
    let mut projection = Projection::default();
    let mut writer = RecentChangesProjectionWriter::new(&pointer, &mut projection);
    let timed_identity = identity()
        .with_occurred_at_epoch_ms(1_723_960_000_123)
        .unwrap();

    assert_eq!(
        writer.write(
            &timed_identity,
            &body(),
            &ParsedMarkdown::new(vec![], vec![], vec![])
        ),
        Ok(())
    );
    assert_eq!(
        writer.write(
            &identity(),
            &body(),
            &ParsedMarkdown::new(vec![], vec![], vec![])
        ),
        Err(ProjectionWriteError::Permanent)
    );
    drop(writer);
    assert_eq!(projection.writes, 1);
}

struct Pointer;
impl CurrentDocumentVersionPointerPort for Pointer {
    fn load_current_version(
        &self,
        _: &WorkspaceId,
        _: &DocumentId,
    ) -> Result<Option<VersionId>, CurrentDocumentVersionPointerError> {
        Ok(Some(VersionId::new("version-1").unwrap()))
    }
    fn compare_and_set_current_version(
        &mut self,
        _: &WorkspaceId,
        _: &DocumentId,
        _: Option<&VersionId>,
        _: VersionId,
    ) -> Result<(), CurrentDocumentVersionPointerError> {
        Ok(())
    }
}
#[derive(Default)]
struct Projection {
    writes: usize,
}
impl KnowledgeRecentChangesProjectionPort for Projection {
    fn replace_current_document_change(
        &mut self,
        _: ProjectionWorkIdentity,
    ) -> Result<(), KnowledgeRecentChangesProjectionPortError> {
        self.writes += 1;
        Ok(())
    }
    fn remove_current_document_change(
        &mut self,
        _: &WorkspaceId,
        _: &DocumentId,
    ) -> Result<(), KnowledgeRecentChangesProjectionPortError> {
        Ok(())
    }
    fn replace_current_asset_change(
        &mut self,
        _: &WorkspaceId,
        _: &cabinet_domain::asset::AssetId,
        _: cabinet_ports::knowledge_recent_changes_projection::KnowledgeRecentAssetChangeKind,
        _: u64,
    ) -> Result<(), KnowledgeRecentChangesProjectionPortError> {
        Ok(())
    }
    fn remove_current_asset_change(
        &mut self,
        _: &WorkspaceId,
        _: &cabinet_domain::asset::AssetId,
    ) -> Result<(), KnowledgeRecentChangesProjectionPortError> {
        Ok(())
    }
}
fn identity() -> ProjectionWorkIdentity {
    ProjectionWorkIdentity::for_change(
        WorkspaceId::new("workspace-1").unwrap(),
        DocumentId::new("document-1").unwrap(),
        VersionId::new("version-1").unwrap(),
        ProjectionKind::Search,
        ProjectionChangeKind::Updated,
    )
}
fn body() -> DocumentBody {
    DocumentBody::new("body", DocumentBodyPolicy::new(1024).unwrap()).unwrap()
}
