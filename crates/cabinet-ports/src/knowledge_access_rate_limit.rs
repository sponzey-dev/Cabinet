use crate::knowledge_access_audit::KnowledgeAccessOperation;

pub const MAX_KNOWLEDGE_ACCESS_RETRY_AFTER_SECONDS: u16 = 3_600;

/// Opaque local client bucket key; it is never a credential, URI, or query.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeAccessRateLimitKey(String);

impl KnowledgeAccessRateLimitKey {
    pub fn new(value: &str) -> Result<Self, KnowledgeAccessRateLimitError> {
        let Some(value) = value.trim().strip_prefix("rate:v1:") else {
            return Err(KnowledgeAccessRateLimitError::InvalidKey);
        };
        if value.is_empty()
            || value.len() > 96
            || !value.chars().all(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '-' | '_')
            })
            || contains_sensitive_fragment(value)
        {
            return Err(KnowledgeAccessRateLimitError::InvalidKey);
        }
        Ok(Self(format!("rate:v1:{value}")))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeAccessRateLimitDecision {
    Allowed,
    Limited { retry_after_seconds: u16 },
}

impl KnowledgeAccessRateLimitDecision {
    pub const fn limited(retry_after_seconds: u16) -> Result<Self, KnowledgeAccessRateLimitError> {
        if retry_after_seconds == 0
            || retry_after_seconds > MAX_KNOWLEDGE_ACCESS_RETRY_AFTER_SECONDS
        {
            return Err(KnowledgeAccessRateLimitError::InvalidRetryAfter);
        }
        Ok(Self::Limited {
            retry_after_seconds,
        })
    }
}

pub trait KnowledgeAccessRateLimitPort {
    fn check_knowledge_access_rate_limit(
        &self,
        key: &KnowledgeAccessRateLimitKey,
        operation: KnowledgeAccessOperation,
    ) -> Result<KnowledgeAccessRateLimitDecision, KnowledgeAccessRateLimitPortError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeAccessRateLimitPortError {
    StorageUnavailable,
    CorruptedState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeAccessRateLimitError {
    InvalidKey,
    InvalidRetryAfter,
}

fn contains_sensitive_fragment(value: &str) -> bool {
    let value = value.to_ascii_lowercase();
    [
        "token", "secret", "password", "query", "uri", "path", "body",
    ]
    .iter()
    .any(|fragment| value.contains(fragment))
}
