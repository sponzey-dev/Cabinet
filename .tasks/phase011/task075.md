# 작업 075: MCP Local-10k Performance Measurement
Status: Completed

## 목표와 범위
- [x] current personal-local MCP의 six read/query routes가 local-10k fixture에서 20 warm-up/200 samples p95 300ms 이내임을 기록한다.
- [x] report는 aggregate operation/p95만 출력하고 corpus content, path, opaque/internal identity를 노출하지 않는다.
- 제외: package client smoke, desktop delivery, REST listener, remote transport.

## 방법 선택
- 현재 순간: task074 removed the audit append directory scan and the focused 10k run passed every route's p95 assertion.
- 대상 언어·실행 단위: `cabinet-server` focused performance integration test.
- 지배적 위험: fixture construction or intentional rate-limit rejection entering timed samples.
- 선택한 방법론·패턴: durable 10k current/search/link/recent/asset fixture, configured guard with benchmark-only capacity, warm-up outside sorted p95 samples.
- 검증 근거·종료 기준: focused test reports six safe aggregate p95 values and passes every 300ms assertion.

## 검증
- [x] RED: prior full run exposed audit O(n) append work and could not provide reliable p95 evidence.
- [x] GREEN: six-route focused p95 test passes.
- [x] REFACTOR: FTS fixture uses its existing batch projection API; all 10,000 current documents remain durable and measured paths still use selected ports/guard/audit.
- [x] DOCS: task records exact fixture and p95 evidence; the long-running test is marked release-only, consistent with the existing P1 performance evidence pattern.
- [x] REVIEW: every timed request returned `result`; 20 warm-ups are excluded, 200 samples are sorted for p95, and printed values contain only safe operation labels/aggregate milliseconds.

## 결과
- 변경: release-only `mcp_local_10k_performance_tests.rs` covers search, document tool/resource reads, asset resource read, related and recent through durable 10k selected projections plus configured guard/audit.
- 테스트: `cargo test -p cabinet-server --test mcp_local_10k_performance_tests --locked --offline -- --nocapture` -> PASS (1, 190.39s): search 48ms; document tool 11ms; document resource 10ms; asset resource 10ms; related 11ms; recent 9ms p95.
- 문서: task record is the measurement evidence; `crates/cabinet-server/src/source.md` is unchanged because no production responsibility/public contract changed.
- 위험/다음: default suite skips this explicit release-only 10k acceptance test; task070 delivery/package decision remains separate.
