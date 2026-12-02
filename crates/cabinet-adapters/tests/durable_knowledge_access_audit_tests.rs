use cabinet_adapters::durable_knowledge_access_audit::DurableKnowledgeAccessAudit;
use cabinet_ports::knowledge_access_audit::{
    KnowledgeAccessAuditPort, KnowledgeAccessAuditPortError, KnowledgeAccessCorrelation,
    KnowledgeAccessLatencyBucket, KnowledgeAccessOperation, KnowledgeAccessOutcome,
    KnowledgeAccessRecord,
};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

static NEXT_TEMP_ROOT: AtomicU64 = AtomicU64::new(0);

#[test]
fn appends_only_allowlisted_access_facts_across_restart() {
    let root = temporary_root();
    fs::create_dir_all(&root).unwrap();
    let mut audit = DurableKnowledgeAccessAudit::new(root.clone());
    audit
        .append_knowledge_access(record(KnowledgeAccessOutcome::Allowed))
        .unwrap();
    let mut restarted = DurableKnowledgeAccessAudit::new(root.clone());
    restarted
        .append_knowledge_access(record(KnowledgeAccessOutcome::RateLimited))
        .unwrap();
    restarted
        .append_knowledge_access(record(KnowledgeAccessOutcome::Denied))
        .unwrap();

    let mut paths = fs::read_dir(root.join("knowledge-access-audit"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect::<Vec<_>>();
    paths.sort();
    assert_eq!(paths.len(), 3);
    let stored = paths
        .iter()
        .map(|path| fs::read_to_string(path).unwrap())
        .collect::<String>();
    assert!(stored.contains("operation\tsearch"));
    assert!(stored.contains("outcome\tallowed"));
    assert!(stored.contains("outcome\trate_limited"));
    assert!(stored.contains("outcome\tdenied"));
    assert!(!stored.contains("query"));
    assert!(!stored.contains("token"));
    assert!(!stored.contains("safe title"));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn unavailable_audit_directory_fails_closed() {
    let root = temporary_root();
    fs::create_dir_all(&root).unwrap();
    let blocked = root.join("blocked-root");
    fs::write(&blocked, "not a directory").unwrap();
    let error = DurableKnowledgeAccessAudit::new(blocked)
        .append_knowledge_access(record(KnowledgeAccessOutcome::Failed))
        .unwrap_err();
    assert_eq!(error, KnowledgeAccessAuditPortError::StorageUnavailable);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn corrupted_existing_fact_name_fails_closed_during_writer_initialization() {
    let root = temporary_root();
    let directory = root.join("knowledge-access-audit");
    fs::create_dir_all(&directory).unwrap();
    fs::write(directory.join("unexpected-entry"), "corrupt").unwrap();

    let error = DurableKnowledgeAccessAudit::new(root.clone())
        .append_knowledge_access(record(KnowledgeAccessOutcome::Failed))
        .unwrap_err();
    assert_eq!(error, KnowledgeAccessAuditPortError::CorruptedStore);

    let _ = fs::remove_dir_all(root);
}

fn record(outcome: KnowledgeAccessOutcome) -> KnowledgeAccessRecord {
    KnowledgeAccessRecord::new(
        KnowledgeAccessCorrelation::new("correlation:v1:request_1").unwrap(),
        KnowledgeAccessOperation::Search,
        outcome,
        4,
        KnowledgeAccessLatencyBucket::Fast,
    )
    .unwrap()
}

fn temporary_root() -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let sequence = NEXT_TEMP_ROOT.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "cabinet-access-audit-{}-{nonce}-{sequence}",
        std::process::id()
    ))
}
