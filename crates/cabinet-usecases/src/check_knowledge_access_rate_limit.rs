use cabinet_ports::{
    knowledge_access_audit::KnowledgeAccessOperation,
    knowledge_access_rate_limit::{
        KnowledgeAccessRateLimitDecision, KnowledgeAccessRateLimitKey,
        KnowledgeAccessRateLimitPort, KnowledgeAccessRateLimitPortError,
    },
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckKnowledgeAccessRateLimitInput {
    key: KnowledgeAccessRateLimitKey,
    operation: KnowledgeAccessOperation,
}

impl CheckKnowledgeAccessRateLimitInput {
    pub fn new(key: KnowledgeAccessRateLimitKey, operation: KnowledgeAccessOperation) -> Self {
        Self { key, operation }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CheckKnowledgeAccessRateLimitOutput {
    decision: KnowledgeAccessRateLimitDecision,
}

impl CheckKnowledgeAccessRateLimitOutput {
    pub const fn decision(&self) -> KnowledgeAccessRateLimitDecision {
        self.decision
    }
}

/// Checks the shared local request bucket before a transport invokes knowledge I/O.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CheckKnowledgeAccessRateLimitUsecase;

impl CheckKnowledgeAccessRateLimitUsecase {
    pub const fn new() -> Self {
        Self
    }

    pub fn execute(
        &self,
        input: CheckKnowledgeAccessRateLimitInput,
        rate_limit: &(impl KnowledgeAccessRateLimitPort + ?Sized),
    ) -> Result<CheckKnowledgeAccessRateLimitOutput, CheckKnowledgeAccessRateLimitError> {
        match rate_limit
            .check_knowledge_access_rate_limit(&input.key, input.operation)
            .map_err(CheckKnowledgeAccessRateLimitError::from_port_error)?
        {
            KnowledgeAccessRateLimitDecision::Allowed => Ok(CheckKnowledgeAccessRateLimitOutput {
                decision: KnowledgeAccessRateLimitDecision::Allowed,
            }),
            KnowledgeAccessRateLimitDecision::Limited {
                retry_after_seconds,
            } => Err(CheckKnowledgeAccessRateLimitError::RateLimited {
                retry_after_seconds,
            }),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckKnowledgeAccessRateLimitError {
    RateLimited { retry_after_seconds: u16 },
    RateLimitUnavailable,
    RateLimitCorrupted,
}

impl CheckKnowledgeAccessRateLimitError {
    const fn from_port_error(error: KnowledgeAccessRateLimitPortError) -> Self {
        match error {
            KnowledgeAccessRateLimitPortError::StorageUnavailable => Self::RateLimitUnavailable,
            KnowledgeAccessRateLimitPortError::CorruptedState => Self::RateLimitCorrupted,
        }
    }
}
