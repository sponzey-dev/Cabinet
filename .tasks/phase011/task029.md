# 작업 029: Recent Changes Cursor-size and Mutation Snapshot Contract
Status: Completed

## 목표와 범위
- [x] FTS5 current recent-change adapter가 oversized cursor를 public query boundary에서 fail-closed 함을 검증한다.
- [x] document/asset current-catalog mutation during optimistic readback이 stale/corrupt page를 반환하지 않음을 직접 검증한다.
- 제외: cursor format redesign, storage schema change, listener/concurrency runtime addition

## 방법 선택
- 현재 순간: tampered valid cursor is covered, but P1 explicitly requires malformed/oversize cursor and concurrent document/asset mutation evidence.
- 대상 언어·실행 단위: platform FTS5 knowledge recent-changes adapter contract test
- 지배적 위험: constructor-only validation or internal marker helper test that does not prove public page response fails closed
- 선택한 방법론·패턴: public `list_recent_current_changes` tests with oversized validated input and deterministic mutation seam/readback observation
- 검증 근거·종료 기준: oversized cursor never reaches unsafe catalog continuation; catalog snapshot change produces a stable fail-closed error and no stale item page.

## 검증
- [x] RED: missing public oversized assertion added against current adapter
- [x] GREEN: grammar-valid maximal opaque cursor fails closed at public adapter query boundary
- [x] RED: FTS5 adapter에 projection marker mutation test만 있었고, document/asset catalog snapshot 자체의 경쟁 변경은 직접 검증하지 않았다.
- [x] GREEN: candidate-read seam 직후 document title 또는 asset lifecycle을 변경하면 public query가 `IndexStale`로 fail-closed 한다.
- [x] DOCS: production adapter responsibility는 이미 catalog snapshot readback을 명시하므로 source index 변경은 불필요하다.
- [x] REVIEW: test-only deterministic seam 외 production surface를 늘리지 않았고, full scan/history lookup/raw identifier/UI DTO를 추가하지 않았다.

## 결과
- 변경: `fts5_knowledge_recent_changes` 내부 test module이 candidate read 뒤 동일 current document를 갱신하거나 candidate asset을 archive하는 실제 durable catalog mutation을 재현한다.
- 테스트: `cargo test -p cabinet-platform --features p1-fts5 --lib fts5_knowledge_recent_changes::tests --locked --offline` -> PASS (3); `cargo test -p cabinet-platform --features p1-fts5 --test fts5_knowledge_recent_changes_tests --locked --offline` -> PASS (3).
- 위험/다음: Phase 1은 v2 REST/MCP 공통 semantic fixture와 asset/recent public output connection을 별도 task로 닫아야 한다.
