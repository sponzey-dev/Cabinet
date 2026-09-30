use cabinet_domain::{
    document::DocumentId,
    projection_work::{ProjectionChangeKind, ProjectionKind, ProjectionWorkIdentity},
    version::VersionId,
    workspace::WorkspaceId,
};
use cabinet_ports::knowledge_recent_changes_projection::{
    KnowledgeRecentChangesProjectionPort, KnowledgeRecentChangesProjectionPortError,
};

#[test]
fn current_recent_changes_projection_requires_canonical_change_time() {
    let work_identity = identity(ProjectionChangeKind::Updated);
    let mut projection = FakeProjection::default();

    assert_eq!(
        projection.replace_current_document_change(work_identity),
        Err(KnowledgeRecentChangesProjectionPortError::MissingOccurredAt)
    );

    projection
        .replace_current_document_change(
            identity(ProjectionChangeKind::Restored)
                .with_occurred_at_epoch_ms(1_723_960_000_123)
                .unwrap(),
        )
        .unwrap();
    assert_eq!(projection.writes, 1);
}

#[derive(Default)]
struct FakeProjection {
    writes: usize,
}

impl KnowledgeRecentChangesProjectionPort for FakeProjection {
    fn replace_current_document_change(
        &mut self,
        identity: ProjectionWorkIdentity,
    ) -> Result<(), KnowledgeRecentChangesProjectionPortError> {
        if identity.occurred_at_epoch_ms().is_none() {
            return Err(KnowledgeRecentChangesProjectionPortError::MissingOccurredAt);
        }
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

fn identity(change_kind: ProjectionChangeKind) -> ProjectionWorkIdentity {
    ProjectionWorkIdentity::for_change(
        WorkspaceId::new("workspace-1").unwrap(),
        DocumentId::new("document-1").unwrap(),
        VersionId::new("version-1").unwrap(),
        ProjectionKind::Search,
        change_kind,
    )
}
