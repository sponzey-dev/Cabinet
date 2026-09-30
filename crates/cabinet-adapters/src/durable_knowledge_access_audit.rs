use std::{fs, io::ErrorKind, path::PathBuf};

use cabinet_ports::knowledge_access_audit::{
    KnowledgeAccessAuditPort, KnowledgeAccessAuditPortError, KnowledgeAccessLatencyBucket,
    KnowledgeAccessOperation, KnowledgeAccessOutcome, KnowledgeAccessRecord,
};

use crate::local_atomic_file::write_text_atomically;

const AUDIT_DIRECTORY: &str = "knowledge-access-audit";

/// Append-only local storage for the content-free public knowledge access audit.
///
/// A writer validates the existing fact namespace once before its first append (including after a
/// restart), then retains the next sequence in memory. This keeps later append latency independent
/// of the number of previously durable facts while preserving fail-closed startup discovery.
#[derive(Debug)]
pub struct DurableKnowledgeAccessAudit {
    root: PathBuf,
    next_sequence: Option<u64>,
}

impl Clone for DurableKnowledgeAccessAudit {
    fn clone(&self) -> Self {
        Self {
            root: self.root.clone(),
            // A cloned writer must discover the current durable state before its first append.
            next_sequence: None,
        }
    }
}

impl DurableKnowledgeAccessAudit {
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            next_sequence: None,
        }
    }

    fn directory(&self) -> PathBuf {
        self.root.join(AUDIT_DIRECTORY)
    }

    fn next_path(&self) -> Result<(PathBuf, u64), KnowledgeAccessAuditPortError> {
        let directory = self.directory();
        if let Some(next) = self.next_sequence {
            let following = next
                .checked_add(1)
                .ok_or(KnowledgeAccessAuditPortError::CorruptedStore)?;
            return Ok((directory.join(format!("{next:020}.fact")), following));
        }
        let entries = match fs::read_dir(&directory) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => {
                return Ok((directory.join("00000000000000000001.fact"), 2));
            }
            Err(_) => return Err(KnowledgeAccessAuditPortError::StorageUnavailable),
        };
        let mut highest = 0_u64;
        for entry in entries {
            let path = entry
                .map_err(|_| KnowledgeAccessAuditPortError::StorageUnavailable)?
                .path();
            if !path.is_file() {
                return Err(KnowledgeAccessAuditPortError::CorruptedStore);
            }
            let Some(number) = path
                .file_name()
                .and_then(|value| value.to_str())
                .and_then(|value| value.strip_suffix(".fact"))
                .and_then(|value| value.parse::<u64>().ok())
            else {
                return Err(KnowledgeAccessAuditPortError::CorruptedStore);
            };
            highest = highest.max(number);
        }
        let next = highest
            .checked_add(1)
            .ok_or(KnowledgeAccessAuditPortError::CorruptedStore)?;
        let following = next
            .checked_add(1)
            .ok_or(KnowledgeAccessAuditPortError::CorruptedStore)?;
        Ok((directory.join(format!("{next:020}.fact")), following))
    }
}

impl KnowledgeAccessAuditPort for DurableKnowledgeAccessAudit {
    fn append_knowledge_access(
        &mut self,
        record: KnowledgeAccessRecord,
    ) -> Result<(), KnowledgeAccessAuditPortError> {
        let (path, following_sequence) = self.next_path()?;
        write_text_atomically(&path, encode(&record))
            .map_err(|_| KnowledgeAccessAuditPortError::StorageUnavailable)?;
        self.next_sequence = Some(following_sequence);
        Ok(())
    }
}

fn encode(record: &KnowledgeAccessRecord) -> String {
    format!(
        "schema\t1\ncorrelation\t{}\noperation\t{}\noutcome\t{}\nresult_count\t{}\nlatency_bucket\t{}\n",
        record.correlation().as_str(),
        operation(record.operation()),
        outcome(record.outcome()),
        record.result_count(),
        latency_bucket(record.latency_bucket()),
    )
}

fn operation(value: KnowledgeAccessOperation) -> &'static str {
    match value {
        KnowledgeAccessOperation::Search => "search",
        KnowledgeAccessOperation::ReadDocument => "read_document",
        KnowledgeAccessOperation::ReadAssetMetadata => "read_asset_metadata",
        KnowledgeAccessOperation::ListRelated => "list_related",
        KnowledgeAccessOperation::ListRecentChanges => "list_recent_changes",
    }
}

fn outcome(value: KnowledgeAccessOutcome) -> &'static str {
    match value {
        KnowledgeAccessOutcome::Allowed => "allowed",
        KnowledgeAccessOutcome::Denied => "denied",
        KnowledgeAccessOutcome::RateLimited => "rate_limited",
        KnowledgeAccessOutcome::Failed => "failed",
    }
}

fn latency_bucket(value: KnowledgeAccessLatencyBucket) -> &'static str {
    match value {
        KnowledgeAccessLatencyBucket::Fast => "fast",
        KnowledgeAccessLatencyBucket::Normal => "normal",
        KnowledgeAccessLatencyBucket::Slow => "slow",
        KnowledgeAccessLatencyBucket::TimedOut => "timed_out",
    }
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        sync::atomic::{AtomicU64, Ordering},
        time::{SystemTime, UNIX_EPOCH},
    };

    use cabinet_ports::knowledge_access_audit::{
        KnowledgeAccessCorrelation, KnowledgeAccessLatencyBucket, KnowledgeAccessOperation,
        KnowledgeAccessOutcome, KnowledgeAccessRecord,
    };

    use super::{DurableKnowledgeAccessAudit, KnowledgeAccessAuditPort};

    static NEXT_TEMP_ROOT: AtomicU64 = AtomicU64::new(0);

    #[test]
    fn caches_the_next_sequence_after_the_first_durable_append() {
        let root = temporary_root();
        fs::create_dir_all(&root).unwrap();
        let mut audit = DurableKnowledgeAccessAudit::new(root.clone());

        audit
            .append_knowledge_access(record(KnowledgeAccessOutcome::Allowed))
            .unwrap();
        assert_eq!(audit.next_sequence, Some(2));
        audit
            .append_knowledge_access(record(KnowledgeAccessOutcome::RateLimited))
            .unwrap();
        assert_eq!(audit.next_sequence, Some(3));

        let _ = fs::remove_dir_all(root);
    }

    fn record(outcome: KnowledgeAccessOutcome) -> KnowledgeAccessRecord {
        KnowledgeAccessRecord::new(
            KnowledgeAccessCorrelation::new("correlation:v1:audit_1").unwrap(),
            KnowledgeAccessOperation::Search,
            outcome,
            1,
            KnowledgeAccessLatencyBucket::Fast,
        )
        .unwrap()
    }

    fn temporary_root() -> std::path::PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let sequence = NEXT_TEMP_ROOT.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "cabinet-durable-knowledge-audit-{}-{nonce}-{sequence}",
            std::process::id()
        ))
    }
}
