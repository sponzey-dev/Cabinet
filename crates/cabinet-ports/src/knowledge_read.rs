use cabinet_domain::access_context::TrustedAccessContext;

use crate::knowledge_search::{
    KnowledgePresentationTitle, KnowledgeResourceHandle, KnowledgeSourceRevision,
};

pub const MAX_KNOWLEDGE_DOCUMENT_BYTES: usize = 1_048_576;

/// Canonical current Markdown returned only after the port applies the trusted read scope.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeDocumentMarkdown(String);

impl KnowledgeDocumentMarkdown {
    pub fn new(value: &str) -> Result<Self, KnowledgeReadError> {
        if value.len() > MAX_KNOWLEDGE_DOCUMENT_BYTES
            || value
                .chars()
                .any(|character| character.is_control() && !matches!(character, '\n' | '\r' | '\t'))
        {
            return Err(KnowledgeReadError::InvalidMarkdown);
        }
        Ok(Self(value.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Public-safe current document representation with no path, version pointer or storage identity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeCurrentDocument {
    resource: KnowledgeResourceHandle,
    title: KnowledgePresentationTitle,
    markdown: KnowledgeDocumentMarkdown,
    source_revision: KnowledgeSourceRevision,
}

impl KnowledgeCurrentDocument {
    pub fn new(
        resource: KnowledgeResourceHandle,
        title: KnowledgePresentationTitle,
        markdown: KnowledgeDocumentMarkdown,
        source_revision: KnowledgeSourceRevision,
    ) -> Self {
        Self {
            resource,
            title,
            markdown,
            source_revision,
        }
    }

    pub fn resource(&self) -> &KnowledgeResourceHandle {
        &self.resource
    }

    pub fn title(&self) -> &KnowledgePresentationTitle {
        &self.title
    }

    pub fn markdown(&self) -> &KnowledgeDocumentMarkdown {
        &self.markdown
    }

    pub fn source_revision(&self) -> &KnowledgeSourceRevision {
        &self.source_revision
    }
}

/// Current-only read boundary. Inaccessible and missing resources both return `NotFound`.
pub trait KnowledgeReadPort {
    fn read_current(
        &self,
        context: &TrustedAccessContext,
        resource: &KnowledgeResourceHandle,
    ) -> Result<KnowledgeCurrentDocument, KnowledgeReadPortError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeReadPortError {
    NotFound,
    IndexStale,
    StorageUnavailable,
    CorruptedProjection,
}

impl KnowledgeReadPortError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::NotFound => "knowledge_read.not_found",
            Self::IndexStale => "knowledge_read.index_stale",
            Self::StorageUnavailable => "knowledge_read.storage_unavailable",
            Self::CorruptedProjection => "knowledge_read.corrupted_projection",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeReadError {
    InvalidMarkdown,
}

impl KnowledgeReadError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidMarkdown => "knowledge_read.invalid_markdown",
        }
    }
}
