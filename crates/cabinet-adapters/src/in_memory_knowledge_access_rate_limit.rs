use std::sync::Mutex;

use cabinet_ports::{
    knowledge_access_audit::KnowledgeAccessOperation,
    knowledge_access_rate_limit::{
        KnowledgeAccessRateLimitDecision, KnowledgeAccessRateLimitKey,
        KnowledgeAccessRateLimitPort, KnowledgeAccessRateLimitPortError,
    },
};

const MAX_WINDOW_SECONDS: u16 = 3_600;
const MAX_BUCKETS: usize = 4_096;

pub trait KnowledgeAccessRateLimitClock {
    fn now_seconds(&self) -> u64;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KnowledgeAccessRateLimitPolicy {
    max_requests: u16,
    window_seconds: u16,
    max_buckets: usize,
}

impl KnowledgeAccessRateLimitPolicy {
    pub fn new(
        max_requests: u16,
        window_seconds: u16,
        max_buckets: usize,
    ) -> Result<Self, KnowledgeAccessRateLimitPolicyError> {
        if max_requests == 0
            || window_seconds == 0
            || window_seconds > MAX_WINDOW_SECONDS
            || max_buckets == 0
            || max_buckets > MAX_BUCKETS
        {
            return Err(KnowledgeAccessRateLimitPolicyError::InvalidBounds);
        }
        Ok(Self {
            max_requests,
            window_seconds,
            max_buckets,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeAccessRateLimitPolicyError {
    InvalidBounds,
}

pub struct InMemoryKnowledgeAccessRateLimit<C> {
    policy: KnowledgeAccessRateLimitPolicy,
    clock: C,
    buckets: Mutex<Vec<Bucket>>,
}

impl<C> InMemoryKnowledgeAccessRateLimit<C> {
    pub fn new(policy: KnowledgeAccessRateLimitPolicy, clock: C) -> Self {
        Self {
            policy,
            clock,
            buckets: Mutex::new(Vec::new()),
        }
    }
    pub fn clock(&self) -> &C {
        &self.clock
    }
    pub fn bucket_count(&self) -> usize {
        self.buckets
            .lock()
            .map(|buckets| buckets.len())
            .unwrap_or(0)
    }
}

impl<C: KnowledgeAccessRateLimitClock> KnowledgeAccessRateLimitPort
    for InMemoryKnowledgeAccessRateLimit<C>
{
    fn check_knowledge_access_rate_limit(
        &self,
        key: &KnowledgeAccessRateLimitKey,
        operation: KnowledgeAccessOperation,
    ) -> Result<KnowledgeAccessRateLimitDecision, KnowledgeAccessRateLimitPortError> {
        let now = self.clock.now_seconds();
        let mut buckets = self
            .buckets
            .lock()
            .map_err(|_| KnowledgeAccessRateLimitPortError::CorruptedState)?;
        let window = u64::from(self.policy.window_seconds);
        if let Some(bucket) = buckets
            .iter_mut()
            .find(|bucket| bucket.key == key.as_str() && bucket.operation == operation)
        {
            if now.saturating_sub(bucket.window_started) >= window {
                bucket.window_started = now;
                bucket.requests = 0;
            }
            return decide(bucket, self.policy, now);
        }
        if buckets.len() == self.policy.max_buckets {
            buckets.remove(0);
        }
        buckets.push(Bucket {
            key: key.as_str().to_string(),
            operation,
            window_started: now,
            requests: 0,
        });
        let bucket = buckets
            .last_mut()
            .ok_or(KnowledgeAccessRateLimitPortError::CorruptedState)?;
        decide(bucket, self.policy, now)
    }
}

#[derive(Debug)]
struct Bucket {
    key: String,
    operation: KnowledgeAccessOperation,
    window_started: u64,
    requests: u16,
}

fn decide(
    bucket: &mut Bucket,
    policy: KnowledgeAccessRateLimitPolicy,
    now: u64,
) -> Result<KnowledgeAccessRateLimitDecision, KnowledgeAccessRateLimitPortError> {
    if bucket.requests < policy.max_requests {
        bucket.requests += 1;
        return Ok(KnowledgeAccessRateLimitDecision::Allowed);
    }
    let elapsed = now.saturating_sub(bucket.window_started);
    let remaining = u64::from(policy.window_seconds)
        .saturating_sub(elapsed)
        .max(1);
    KnowledgeAccessRateLimitDecision::limited(remaining as u16)
        .map_err(|_| KnowledgeAccessRateLimitPortError::CorruptedState)
}
