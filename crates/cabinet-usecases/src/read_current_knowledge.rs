use cabinet_domain::access_context::TrustedAccessContext;
use cabinet_domain::tool::ToolScope;
use cabinet_ports::knowledge_read::{
    KnowledgeCurrentDocument, KnowledgeReadPort, KnowledgeReadPortError,
};
use cabinet_ports::knowledge_search::KnowledgeResourceHandle;

/// Application request for one current knowledge resource with trusted authority.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadCurrentKnowledgeInput {
    context: TrustedAccessContext,
    resource: KnowledgeResourceHandle,
}

impl ReadCurrentKnowledgeInput {
    pub fn new(context: TrustedAccessContext, resource: KnowledgeResourceHandle) -> Self {
        Self { context, resource }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadCurrentKnowledgeOutput {
    document: KnowledgeCurrentDocument,
}

impl ReadCurrentKnowledgeOutput {
    pub fn document(&self) -> &KnowledgeCurrentDocument {
        &self.document
    }
}

/// Reads only the current canonical Markdown representation, never version history.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadCurrentKnowledgeUsecase;

impl ReadCurrentKnowledgeUsecase {
    pub const fn new() -> Self {
        Self
    }

    pub fn execute(
        &self,
        input: ReadCurrentKnowledgeInput,
        read_port: &(impl KnowledgeReadPort + ?Sized),
    ) -> Result<ReadCurrentKnowledgeOutput, ReadCurrentKnowledgeError> {
        if !input.context.allows(ToolScope::Read) {
            return Err(ReadCurrentKnowledgeError::AccessDenied);
        }
        let document = read_port
            .read_current(&input.context, &input.resource)
            .map_err(ReadCurrentKnowledgeError::from_port_error)?;
        Ok(ReadCurrentKnowledgeOutput { document })
    }
}

impl Default for ReadCurrentKnowledgeUsecase {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadCurrentKnowledgeError {
    AccessDenied,
    NotFound,
    IndexStale,
    StorageUnavailable,
    CorruptedProjection,
}

impl ReadCurrentKnowledgeError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::AccessDenied => "read_current_knowledge.access_denied",
            Self::NotFound => "read_current_knowledge.not_found",
            Self::IndexStale => "read_current_knowledge.index_stale",
            Self::StorageUnavailable => "read_current_knowledge.storage_unavailable",
            Self::CorruptedProjection => "read_current_knowledge.corrupted_projection",
        }
    }

    fn from_port_error(error: KnowledgeReadPortError) -> Self {
        match error {
            KnowledgeReadPortError::NotFound => Self::NotFound,
            KnowledgeReadPortError::IndexStale => Self::IndexStale,
            KnowledgeReadPortError::StorageUnavailable => Self::StorageUnavailable,
            KnowledgeReadPortError::CorruptedProjection => Self::CorruptedProjection,
        }
    }
}
