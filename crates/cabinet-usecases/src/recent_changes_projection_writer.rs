use cabinet_domain::document::DocumentBody;
use cabinet_domain::projection_work::{ProjectionKind, ProjectionWorkIdentity};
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

/// Writes current document changes only after the canonical current-version guard passes.
pub struct RecentChangesProjectionWriter<'a, P, R> {
    pointer: &'a P,
    projection: &'a mut R,
}
impl<'a, P, R> RecentChangesProjectionWriter<'a, P, R> {
    pub fn new(pointer: &'a P, projection: &'a mut R) -> Self {
        Self {
            pointer,
            projection,
        }
    }
}
impl<P: CurrentDocumentVersionPointerPort, R: KnowledgeRecentChangesProjectionPort>
    VersionedProjectionWriter for RecentChangesProjectionWriter<'_, P, R>
{
    fn write(
        &mut self,
        identity: &ProjectionWorkIdentity,
        _: &DocumentBody,
        _: &ParsedMarkdown,
    ) -> Result<(), ProjectionWriteError> {
        if identity.kind() != ProjectionKind::Search || identity.occurred_at_epoch_ms().is_none() {
            return Err(ProjectionWriteError::Permanent);
        }
        let current = self
            .pointer
            .load_current_version(identity.workspace_id(), identity.document_id())
            .map_err(map_pointer)?;
        if current.as_ref() != Some(identity.version_id()) {
            return Err(ProjectionWriteError::Permanent);
        }
        self.projection
            .replace_current_document_change(identity.clone())
            .map_err(map_projection)
    }
    fn delete(&mut self, identity: &ProjectionWorkIdentity) -> Result<(), ProjectionWriteError> {
        if identity.kind() != ProjectionKind::Search {
            return Err(ProjectionWriteError::Permanent);
        }
        self.projection
            .remove_current_document_change(identity.workspace_id(), identity.document_id())
            .map_err(map_projection)
    }
}
const fn map_pointer(error: CurrentDocumentVersionPointerError) -> ProjectionWriteError {
    match error {
        CurrentDocumentVersionPointerError::StorageUnavailable => ProjectionWriteError::Retryable,
        CurrentDocumentVersionPointerError::Conflict
        | CurrentDocumentVersionPointerError::CorruptedPointer => ProjectionWriteError::Permanent,
    }
}
const fn map_projection(error: KnowledgeRecentChangesProjectionPortError) -> ProjectionWriteError {
    match error {
        KnowledgeRecentChangesProjectionPortError::StorageUnavailable => {
            ProjectionWriteError::Retryable
        }
        KnowledgeRecentChangesProjectionPortError::MissingOccurredAt
        | KnowledgeRecentChangesProjectionPortError::CorruptedProjection => {
            ProjectionWriteError::Permanent
        }
    }
}
