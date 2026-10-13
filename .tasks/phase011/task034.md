# 작업 034: Bounded Local Knowledge Rate-limit Adapter
Status: Completed

## 목표와 범위
- [x] trusted opaque client key와 operation별 bounded local request window를 `KnowledgeAccessRateLimitPort` 뒤에 구현한다.
- [x] limit/retry, window expiry, operation isolation과 invalid configuration을 deterministic test로 고정한다.
- 제외: HTTP header, listener/runtime composition, durable counter, token parsing, global clock/config.

## 방법 선택
- 현재 순간: rate-limit port/usecase와 error mapping은 있으나 concrete implementation이 없다.
- 대상 언어·실행 단위: adapters in-memory rate-limit boundary with injected clock and immutable policy.
- 지배적 위험: implicit system time/global state, client secret reuse, operation cross-contamination 또는 unbounded retained buckets.
- 선택한 방법론·패턴: injected monotonic clock, bounded fixed-window per opaque key/operation records and immutable validated policy.
- 검증 근거·종료 기준: allowed/limited retry, expiry, operation separation, bounded key eviction and unavailable-free deterministic behavior are proven without transport I/O.

## 검증
- [x] RED: port has no concrete local adapter.
- [x] GREEN: focused adapter tests pass.
- [x] REFACTOR: explicit clock/policy only; no environment/global configuration.
- [x] DOCS: adapters source index updated.
- [x] REVIEW: no token/query/URI/content persistence or listener dependency.

## 결과
- 변경: injected clock과 immutable policy를 받는 in-memory per-key/per-operation fixed-window adapter; request/retry 및 retained bucket count가 bounded다.
- 테스트: `cargo test -p cabinet-adapters --test in_memory_knowledge_access_rate_limit_tests --locked --offline` -> PASS (3).
- 문서: adapters source index updated.
- 위험/다음: task035에서 lifecycle executor가 Keychain/audit/rate/listener side effects를 호출하는 순서와 fail-closed response boundary를 정의한다.
