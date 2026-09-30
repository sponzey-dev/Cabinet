/// The maximum public knowledge result count recorded in a single audit fact.
pub const MAX_KNOWLEDGE_ACCESS_RESULT_COUNT: u16 = 100;

/// Opaque request correlation used only to join local operational events.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeAccessCorrelation(String);

impl KnowledgeAccessCorrelation {
    pub fn new(value: &str) -> Result<Self, KnowledgeAccessAuditError> {
        let Some(value) = value.trim().strip_prefix("correlation:v1:") else {
            return Err(KnowledgeAccessAuditError::InvalidCorrelation);
        };
        if value.is_empty()
            || value.len() > 96
            || !value.chars().all(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '-' | '_')
            })
            || contains_sensitive_fragment(value)
        {
            return Err(KnowledgeAccessAuditError::InvalidCorrelation);
        }
        Ok(Self(format!("correlation:v1:{value}")))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Fixed operations; free-form user input cannot enter an audit record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeAccessOperation {
    Search,
    ReadDocument,
    ReadAssetMetadata,
    ListRelated,
    ListRecentChanges,
}

/// A protocol-neutral outcome with no error message or user content.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeAccessOutcome {
    Allowed,
    Denied,
    RateLimited,
    Failed,
}

/// Coarse duration buckets avoid precise timing data in the audit trail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeAccessLatencyBucket {
    Fast,
    Normal,
    Slow,
    TimedOut,
}

impl KnowledgeAccessLatencyBucket {
    pub const fn from_elapsed_ms(elapsed_ms: u64) -> Self {
        match elapsed_ms {
            0..=49 => Self::Fast,
            50..=299 => Self::Normal,
            300..=999 => Self::Slow,
            _ => Self::TimedOut,
        }
    }
}

/// Content-free access fact appended by a transport after an access decision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeAccessRecord {
    correlation: KnowledgeAccessCorrelation,
    operation: KnowledgeAccessOperation,
    outcome: KnowledgeAccessOutcome,
    result_count: u16,
    latency_bucket: KnowledgeAccessLatencyBucket,
}

impl KnowledgeAccessRecord {
    pub fn new(
        correlation: KnowledgeAccessCorrelation,
        operation: KnowledgeAccessOperation,
        outcome: KnowledgeAccessOutcome,
        result_count: u16,
        latency_bucket: KnowledgeAccessLatencyBucket,
    ) -> Result<Self, KnowledgeAccessAuditError> {
        if result_count > MAX_KNOWLEDGE_ACCESS_RESULT_COUNT {
            return Err(KnowledgeAccessAuditError::InvalidResultCount);
        }
        Ok(Self {
            correlation,
            operation,
            outcome,
            result_count,
            latency_bucket,
        })
    }

    pub fn correlation(&self) -> &KnowledgeAccessCorrelation {
        &self.correlation
    }
    pub const fn operation(&self) -> KnowledgeAccessOperation {
        self.operation
    }
    pub const fn outcome(&self) -> KnowledgeAccessOutcome {
        self.outcome
    }
    pub const fn result_count(&self) -> u16 {
        self.result_count
    }
    pub const fn latency_bucket(&self) -> KnowledgeAccessLatencyBucket {
        self.latency_bucket
    }
}

pub trait KnowledgeAccessAuditPort {
    fn append_knowledge_access(
        &mut self,
        record: KnowledgeAccessRecord,
    ) -> Result<(), KnowledgeAccessAuditPortError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeAccessAuditPortError {
    StorageUnavailable,
    CorruptedStore,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeAccessAuditError {
    InvalidCorrelation,
    InvalidResultCount,
}

fn contains_sensitive_fragment(value: &str) -> bool {
    let value = value.to_ascii_lowercase();
    [
        "token", "secret", "password", "title", "query", "uri", "path",
    ]
    .iter()
    .any(|fragment| value.contains(fragment))
}
