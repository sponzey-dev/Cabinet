use cabinet_ports::knowledge_access_audit::{
    KnowledgeAccessAuditPort, KnowledgeAccessAuditPortError, KnowledgeAccessRecord,
};

/// Content-free access fact prepared by a protocol adapter after a request outcome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordKnowledgeAccessInput {
    record: KnowledgeAccessRecord,
}

impl RecordKnowledgeAccessInput {
    pub fn new(record: KnowledgeAccessRecord) -> Self {
        Self { record }
    }
}

/// Appends the access audit before a successful transport response is exposed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RecordKnowledgeAccessUsecase;

impl RecordKnowledgeAccessUsecase {
    pub const fn new() -> Self {
        Self
    }

    pub fn execute(
        &self,
        input: RecordKnowledgeAccessInput,
        audit: &mut (impl KnowledgeAccessAuditPort + ?Sized),
    ) -> Result<(), RecordKnowledgeAccessError> {
        audit
            .append_knowledge_access(input.record)
            .map_err(|error| match error {
                KnowledgeAccessAuditPortError::StorageUnavailable => Self::audit_unavailable(),
                KnowledgeAccessAuditPortError::CorruptedStore => Self::audit_corrupted(),
            })
    }

    const fn audit_unavailable() -> RecordKnowledgeAccessError {
        RecordKnowledgeAccessError::AuditUnavailable
    }

    const fn audit_corrupted() -> RecordKnowledgeAccessError {
        RecordKnowledgeAccessError::AuditCorrupted
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordKnowledgeAccessError {
    AuditUnavailable,
    AuditCorrupted,
}
