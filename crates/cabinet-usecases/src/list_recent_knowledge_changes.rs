use cabinet_domain::{access_context::TrustedAccessContext, tool::ToolScope};
use cabinet_ports::knowledge_recent_changes::{
    KnowledgeRecentChangesPage, KnowledgeRecentChangesPort, KnowledgeRecentChangesPortError,
    KnowledgeRecentChangesRequest,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListRecentKnowledgeChangesInput {
    context: TrustedAccessContext,
    request: KnowledgeRecentChangesRequest,
}
impl ListRecentKnowledgeChangesInput {
    pub fn new(context: TrustedAccessContext, request: KnowledgeRecentChangesRequest) -> Self {
        Self { context, request }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListRecentKnowledgeChangesOutput {
    page: KnowledgeRecentChangesPage,
}
impl ListRecentKnowledgeChangesOutput {
    pub fn page(&self) -> &KnowledgeRecentChangesPage {
        &self.page
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ListRecentKnowledgeChangesUsecase;
impl ListRecentKnowledgeChangesUsecase {
    pub const fn new() -> Self {
        Self
    }
    pub fn execute(
        &self,
        input: ListRecentKnowledgeChangesInput,
        port: &(impl KnowledgeRecentChangesPort + ?Sized),
    ) -> Result<ListRecentKnowledgeChangesOutput, ListRecentKnowledgeChangesError> {
        if !input.context.allows(ToolScope::Query) {
            return Err(ListRecentKnowledgeChangesError::AccessDenied);
        }
        let page = port
            .list_recent_current_changes(&input.context, input.request)
            .map_err(ListRecentKnowledgeChangesError::from_port_error)?;
        Ok(ListRecentKnowledgeChangesOutput { page })
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListRecentKnowledgeChangesError {
    AccessDenied,
    IndexStale,
    StorageUnavailable,
    CorruptedProjection,
}
impl ListRecentKnowledgeChangesError {
    fn from_port_error(error: KnowledgeRecentChangesPortError) -> Self {
        match error {
            KnowledgeRecentChangesPortError::IndexStale => Self::IndexStale,
            KnowledgeRecentChangesPortError::StorageUnavailable => Self::StorageUnavailable,
            KnowledgeRecentChangesPortError::CorruptedProjection => Self::CorruptedProjection,
        }
    }
}
