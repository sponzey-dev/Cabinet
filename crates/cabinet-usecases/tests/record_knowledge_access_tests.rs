use cabinet_ports::knowledge_access_audit::{
    KnowledgeAccessAuditPort, KnowledgeAccessAuditPortError, KnowledgeAccessCorrelation,
    KnowledgeAccessLatencyBucket, KnowledgeAccessOperation, KnowledgeAccessOutcome,
    KnowledgeAccessRecord,
};
use cabinet_usecases::record_knowledge_access::{
    RecordKnowledgeAccessError, RecordKnowledgeAccessInput, RecordKnowledgeAccessUsecase,
};

#[test]
fn records_only_operation_outcome_count_and_latency_bucket() {
    let mut port = FakeAuditPort::available();
    RecordKnowledgeAccessUsecase::new()
        .execute(
            RecordKnowledgeAccessInput::new(safe_record(KnowledgeAccessOutcome::Allowed)),
            &mut port,
        )
        .unwrap();

    assert_eq!(port.records.len(), 1);
    assert_eq!(
        port.records[0].operation(),
        KnowledgeAccessOperation::Search
    );
    assert_eq!(port.records[0].outcome(), KnowledgeAccessOutcome::Allowed);
    assert_eq!(port.records[0].result_count(), 4);
    assert_eq!(
        port.records[0].latency_bucket(),
        KnowledgeAccessLatencyBucket::Fast
    );
}

#[test]
fn unavailable_audit_fails_closed_before_a_success_can_be_exposed() {
    let error = RecordKnowledgeAccessUsecase::new()
        .execute(
            RecordKnowledgeAccessInput::new(safe_record(KnowledgeAccessOutcome::Allowed)),
            &mut FakeAuditPort::unavailable(),
        )
        .unwrap_err();

    assert_eq!(error, RecordKnowledgeAccessError::AuditUnavailable);
}

#[test]
fn audit_contract_rejects_sensitive_or_unbounded_content_shapes() {
    assert!(KnowledgeAccessCorrelation::new("document title").is_err());
    assert!(KnowledgeAccessCorrelation::new("correlation:v1:secret-token").is_err());
    assert!(KnowledgeAccessRecord::new(
        KnowledgeAccessCorrelation::new("correlation:v1:request_1").unwrap(),
        KnowledgeAccessOperation::Search,
        KnowledgeAccessOutcome::Allowed,
        101,
        KnowledgeAccessLatencyBucket::Fast,
    )
    .is_err());
}

struct FakeAuditPort {
    records: Vec<KnowledgeAccessRecord>,
    unavailable: bool,
}

impl FakeAuditPort {
    fn available() -> Self {
        Self {
            records: Vec::new(),
            unavailable: false,
        }
    }

    fn unavailable() -> Self {
        Self {
            records: Vec::new(),
            unavailable: true,
        }
    }
}

impl KnowledgeAccessAuditPort for FakeAuditPort {
    fn append_knowledge_access(
        &mut self,
        record: KnowledgeAccessRecord,
    ) -> Result<(), KnowledgeAccessAuditPortError> {
        if self.unavailable {
            return Err(KnowledgeAccessAuditPortError::StorageUnavailable);
        }
        self.records.push(record);
        Ok(())
    }
}

fn safe_record(outcome: KnowledgeAccessOutcome) -> KnowledgeAccessRecord {
    KnowledgeAccessRecord::new(
        KnowledgeAccessCorrelation::new("correlation:v1:request_1").unwrap(),
        KnowledgeAccessOperation::Search,
        outcome,
        4,
        KnowledgeAccessLatencyBucket::Fast,
    )
    .unwrap()
}
