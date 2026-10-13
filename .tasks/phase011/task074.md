# 작업 074: Durable MCP Access Audit Sequencing
Status: Completed

## 목표와 범위
- [x] durable knowledge access audit append가 기존 fact를 매번 전체 scan하지 않고 다음 sequence를 결정한다.
- [x] restart 후에도 append-only order, corruption fail-closed, content-free fact contract를 보존한다.
- 제외: MCP protocol, rate policy, query result, audit field/public format 변경.

## 방법 선택
- 현재 순간: `DurableKnowledgeAccessAudit::next_path`는 append마다 `knowledge-access-audit`의 모든 fact를 읽어 최고 번호를 찾는다.
- 대상 언어·실행 단위: Rust adapters durable audit repository.
- 지배적 위험: sequencing 최적화가 restart order 또는 malformed existing fact fail-closed contract를 약화하는 것.
- 선택한 방법론·패턴: characterization RED, private persistent sequence metadata 또는 bounded initialization scan, append hot path constant-work.
- 검증 근거·종료 기준: existing/restart/corrupt audit tests와 new repeated-append characterization이 append hot path가 prior fact 수에 의존하지 않음을 확인한다.

## 검증
- [x] RED: `next_sequence` cache assertion failed because the adapter only had `root` and re-scanned on every append.
- [x] GREEN: focused unit test and durable audit integration suite pass.
- [x] REFACTOR: private in-memory sequence is initialized by one fail-closed discovery per writer/restart; clones re-discover rather than share a stale sequence.
- [x] DOCS: adapter source index and module contract document one-time discovery plus bounded append work.
- [x] REVIEW: append-only restart order, malformed pre-existing fact, unavailable directory and content-free output remain covered.

## 결과
- 변경: `DurableKnowledgeAccessAudit` now caches the following sequence only after a successful atomic write; initial/restart discovery validates existing fact names before caching.
- 테스트: `cargo test -p cabinet-adapters --lib durable_knowledge_access_audit --locked --offline` -> PASS (1); `cargo test -p cabinet-adapters --test durable_knowledge_access_audit_tests --locked --offline` -> PASS (3).
- 문서: `crates/cabinet-adapters/src/source.md` and module documentation updated.
- 위험/다음: task075 reruns task073's unchanged 10k MCP fixture; cross-process concurrent audit writers remain outside the single stdio-child ownership contract.
