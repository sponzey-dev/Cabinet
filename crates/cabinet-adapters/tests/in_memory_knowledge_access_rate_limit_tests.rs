use std::cell::Cell;

use cabinet_adapters::in_memory_knowledge_access_rate_limit::{
    InMemoryKnowledgeAccessRateLimit, KnowledgeAccessRateLimitClock, KnowledgeAccessRateLimitPolicy,
};
use cabinet_ports::{
    knowledge_access_audit::KnowledgeAccessOperation,
    knowledge_access_rate_limit::{
        KnowledgeAccessRateLimitDecision, KnowledgeAccessRateLimitKey, KnowledgeAccessRateLimitPort,
    },
};

#[test]
fn limits_one_key_operation_then_allows_a_new_window() {
    let clock = TestClock::new(100);
    let adapter = InMemoryKnowledgeAccessRateLimit::new(
        KnowledgeAccessRateLimitPolicy::new(2, 30, 8).unwrap(),
        clock,
    );
    let key = key("client");

    assert_eq!(
        check(&adapter, &key, KnowledgeAccessOperation::Search),
        KnowledgeAccessRateLimitDecision::Allowed
    );
    assert_eq!(
        check(&adapter, &key, KnowledgeAccessOperation::Search),
        KnowledgeAccessRateLimitDecision::Allowed
    );
    assert_eq!(
        check(&adapter, &key, KnowledgeAccessOperation::Search),
        KnowledgeAccessRateLimitDecision::limited(30).unwrap()
    );

    adapter.clock().set(130);
    assert_eq!(
        check(&adapter, &key, KnowledgeAccessOperation::Search),
        KnowledgeAccessRateLimitDecision::Allowed
    );
}

#[test]
fn keeps_operations_isolated_and_bounds_retained_buckets() {
    let adapter = InMemoryKnowledgeAccessRateLimit::new(
        KnowledgeAccessRateLimitPolicy::new(1, 30, 2).unwrap(),
        TestClock::new(100),
    );
    let first = key("first");

    assert_eq!(
        check(&adapter, &first, KnowledgeAccessOperation::Search),
        KnowledgeAccessRateLimitDecision::Allowed
    );
    assert_eq!(
        check(&adapter, &first, KnowledgeAccessOperation::ReadDocument),
        KnowledgeAccessRateLimitDecision::Allowed
    );
    assert_eq!(
        check(&adapter, &key("second"), KnowledgeAccessOperation::Search),
        KnowledgeAccessRateLimitDecision::Allowed
    );
    assert_eq!(adapter.bucket_count(), 2);
}

#[test]
fn rejects_zero_or_unbounded_policy_values() {
    assert!(KnowledgeAccessRateLimitPolicy::new(0, 30, 8).is_err());
    assert!(KnowledgeAccessRateLimitPolicy::new(1, 0, 8).is_err());
    assert!(KnowledgeAccessRateLimitPolicy::new(1, 3_601, 8).is_err());
    assert!(KnowledgeAccessRateLimitPolicy::new(1, 30, 0).is_err());
}

fn check(
    adapter: &InMemoryKnowledgeAccessRateLimit<TestClock>,
    key: &KnowledgeAccessRateLimitKey,
    operation: KnowledgeAccessOperation,
) -> KnowledgeAccessRateLimitDecision {
    adapter
        .check_knowledge_access_rate_limit(key, operation)
        .unwrap()
}

fn key(value: &str) -> KnowledgeAccessRateLimitKey {
    KnowledgeAccessRateLimitKey::new(&format!("rate:v1:{value}")).unwrap()
}

struct TestClock(Cell<u64>);
impl TestClock {
    fn new(now: u64) -> Self {
        Self(Cell::new(now))
    }
    fn set(&self, now: u64) {
        self.0.set(now);
    }
}
impl KnowledgeAccessRateLimitClock for TestClock {
    fn now_seconds(&self) -> u64 {
        self.0.get()
    }
}
