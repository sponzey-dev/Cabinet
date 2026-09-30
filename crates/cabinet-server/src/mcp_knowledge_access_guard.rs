//! Content-free rate-limit and audit gate for configured personal-local MCP reads.

use std::time::Instant;

use cabinet_domain::access_context::TrustedAccessContext;
use cabinet_ports::{
    knowledge_access_audit::{
        KnowledgeAccessAuditPort, KnowledgeAccessCorrelation, KnowledgeAccessLatencyBucket,
        KnowledgeAccessOperation, KnowledgeAccessOutcome, KnowledgeAccessRecord,
        MAX_KNOWLEDGE_ACCESS_RESULT_COUNT,
    },
    knowledge_access_rate_limit::{KnowledgeAccessRateLimitKey, KnowledgeAccessRateLimitPort},
};
use cabinet_usecases::{
    check_knowledge_access_rate_limit::{
        CheckKnowledgeAccessRateLimitError, CheckKnowledgeAccessRateLimitInput,
        CheckKnowledgeAccessRateLimitUsecase,
    },
    record_knowledge_access::{
        RecordKnowledgeAccessError, RecordKnowledgeAccessInput, RecordKnowledgeAccessUsecase,
    },
};

use crate::{
    mcp_knowledge_tool_arguments::McpKnowledgeToolArguments,
    mcp_knowledge_tool_executor::{
        McpKnowledgePorts, McpKnowledgeToolExecution, McpKnowledgeToolExecutor,
        McpKnowledgeToolExecutorError,
    },
};

const MCP_STDIO_RATE_KEY: &str = "rate:v1:mcp_stdio";

/// Sequential, trusted guard around one single-threaded stdio MCP session.
///
/// It never receives a protocol request ID, URI, query, title, or result payload.  The only
/// persisted values are the fixed operation, outcome, bounded count, and latency bucket.
pub struct McpKnowledgeAccessGuard<'a> {
    rate_limit: &'a dyn KnowledgeAccessRateLimitPort,
    audit: &'a mut dyn KnowledgeAccessAuditPort,
    rate_key: KnowledgeAccessRateLimitKey,
    next_correlation: u64,
}

impl<'a> McpKnowledgeAccessGuard<'a> {
    /// Creates a guard with the fixed trusted stdio bucket key.
    pub fn new(
        rate_limit: &'a dyn KnowledgeAccessRateLimitPort,
        audit: &'a mut dyn KnowledgeAccessAuditPort,
    ) -> Result<Self, McpKnowledgeAccessGuardConfigurationError> {
        Ok(Self {
            rate_limit,
            audit,
            rate_key: KnowledgeAccessRateLimitKey::new(MCP_STDIO_RATE_KEY)
                .map_err(|_| McpKnowledgeAccessGuardConfigurationError::InvalidTrustedKey)?,
            next_correlation: 1,
        })
    }

    /// Checks the trusted bucket, executes the shared read usecase, then durably audits before
    /// the caller can serialize any output.
    pub fn execute(
        &mut self,
        context: TrustedAccessContext,
        arguments: McpKnowledgeToolArguments,
        ports: &McpKnowledgePorts<'_>,
    ) -> Result<McpKnowledgeToolExecution, McpKnowledgeAccessGuardError> {
        let operation = operation(&arguments);
        let correlation = self.next_correlation()?;
        let started = Instant::now();
        if let Err(error) = CheckKnowledgeAccessRateLimitUsecase::new().execute(
            CheckKnowledgeAccessRateLimitInput::new(self.rate_key.clone(), operation),
            self.rate_limit,
        ) {
            return self.fail(correlation, operation, error);
        }

        match McpKnowledgeToolExecutor::new().execute(context, arguments, ports) {
            Ok(output) => {
                self.record(
                    correlation,
                    operation,
                    KnowledgeAccessOutcome::Allowed,
                    result_count(&output),
                    elapsed_bucket(started),
                )?;
                Ok(output)
            }
            Err(error) => {
                self.record(
                    correlation,
                    operation,
                    KnowledgeAccessOutcome::Failed,
                    0,
                    elapsed_bucket(started),
                )?;
                Err(McpKnowledgeAccessGuardError::Execution(error))
            }
        }
    }

    fn fail(
        &mut self,
        correlation: KnowledgeAccessCorrelation,
        operation: KnowledgeAccessOperation,
        error: CheckKnowledgeAccessRateLimitError,
    ) -> Result<McpKnowledgeToolExecution, McpKnowledgeAccessGuardError> {
        let outcome = match error {
            CheckKnowledgeAccessRateLimitError::RateLimited { .. } => {
                KnowledgeAccessOutcome::RateLimited
            }
            CheckKnowledgeAccessRateLimitError::RateLimitUnavailable
            | CheckKnowledgeAccessRateLimitError::RateLimitCorrupted => {
                KnowledgeAccessOutcome::Failed
            }
        };
        self.record(
            correlation,
            operation,
            outcome,
            0,
            KnowledgeAccessLatencyBucket::Fast,
        )?;
        Err(match error {
            CheckKnowledgeAccessRateLimitError::RateLimited { .. } => {
                McpKnowledgeAccessGuardError::RateLimited
            }
            CheckKnowledgeAccessRateLimitError::RateLimitUnavailable => {
                McpKnowledgeAccessGuardError::RateLimitUnavailable
            }
            CheckKnowledgeAccessRateLimitError::RateLimitCorrupted => {
                McpKnowledgeAccessGuardError::RateLimitCorrupted
            }
        })
    }

    fn next_correlation(
        &mut self,
    ) -> Result<KnowledgeAccessCorrelation, McpKnowledgeAccessGuardError> {
        let number = self.next_correlation;
        self.next_correlation = self
            .next_correlation
            .checked_add(1)
            .ok_or(McpKnowledgeAccessGuardError::AuditCorrupted)?;
        KnowledgeAccessCorrelation::new(&format!("correlation:v1:mcp_{number}"))
            .map_err(|_| McpKnowledgeAccessGuardError::AuditCorrupted)
    }

    fn record(
        &mut self,
        correlation: KnowledgeAccessCorrelation,
        operation: KnowledgeAccessOperation,
        outcome: KnowledgeAccessOutcome,
        count: u16,
        latency: KnowledgeAccessLatencyBucket,
    ) -> Result<(), McpKnowledgeAccessGuardError> {
        let record = KnowledgeAccessRecord::new(correlation, operation, outcome, count, latency)
            .map_err(|_| McpKnowledgeAccessGuardError::AuditCorrupted)?;
        RecordKnowledgeAccessUsecase::new()
            .execute(RecordKnowledgeAccessInput::new(record), self.audit)
            .map_err(|error| match error {
                RecordKnowledgeAccessError::AuditUnavailable => {
                    McpKnowledgeAccessGuardError::AuditUnavailable
                }
                RecordKnowledgeAccessError::AuditCorrupted => {
                    McpKnowledgeAccessGuardError::AuditCorrupted
                }
            })
    }
}

/// Guard initialization only fails if a fixed compile-time trusted key violates its port contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpKnowledgeAccessGuardConfigurationError {
    InvalidTrustedKey,
}

/// Payload-free categories returned to the MCP response boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpKnowledgeAccessGuardError {
    RateLimited,
    RateLimitUnavailable,
    RateLimitCorrupted,
    AuditUnavailable,
    AuditCorrupted,
    Execution(McpKnowledgeToolExecutorError),
}

fn operation(arguments: &McpKnowledgeToolArguments) -> KnowledgeAccessOperation {
    match arguments {
        McpKnowledgeToolArguments::Search(_) => KnowledgeAccessOperation::Search,
        McpKnowledgeToolArguments::ReadDocument(_) => KnowledgeAccessOperation::ReadDocument,
        McpKnowledgeToolArguments::ReadAssetMetadata(_) => {
            KnowledgeAccessOperation::ReadAssetMetadata
        }
        McpKnowledgeToolArguments::ListRelated(_) => KnowledgeAccessOperation::ListRelated,
        McpKnowledgeToolArguments::GetRecentChanges(_) => {
            KnowledgeAccessOperation::ListRecentChanges
        }
    }
}

fn result_count(output: &McpKnowledgeToolExecution) -> u16 {
    let count = match output {
        McpKnowledgeToolExecution::Search(page) => page.results().len(),
        McpKnowledgeToolExecution::ReadDocument(_)
        | McpKnowledgeToolExecution::ReadAssetMetadata(_) => 1,
        McpKnowledgeToolExecution::ListRelated(page) => page.items().len(),
        McpKnowledgeToolExecution::GetRecentChanges(page) => page.items().len(),
    };
    u16::try_from(count)
        .unwrap_or(MAX_KNOWLEDGE_ACCESS_RESULT_COUNT)
        .min(MAX_KNOWLEDGE_ACCESS_RESULT_COUNT)
}

fn elapsed_bucket(started: Instant) -> KnowledgeAccessLatencyBucket {
    KnowledgeAccessLatencyBucket::from_elapsed_ms(started.elapsed().as_millis() as u64)
}
