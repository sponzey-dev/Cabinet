# 작업 049: Local V2 Related Knowledge Port
Status: Completed

## 목표와 범위
- [x] opaque catalog, canonical current document titles, current link projection, relation revision manifest로 `KnowledgeRelatedPort`를 구현한다.
- [x] requested resource와 candidates를 current catalog에서 확인하고 deleted/missing candidates를 omit한다.
- [x] read scope, bounded stable output, relation revision stale/corrupt fail-closed를 검증한다.
- 제외: graph UI, shared relation server, history traversal, raw locator transport.

## 방법 선택
- 현재 순간: opaque resource resolver and write-side relation revision are now available locally.
- 대상 언어·실행 단위: Rust adapters and focused related contract tests.
- 지배적 위험: outgoing/incoming direction confusion, deleted candidate exposure, or returning partial data when revision is invalid.
- 선택한 방법론·패턴: adapter composition with current-record checks before public mapping.
- 검증 근거·종료 기준: expected outgoing/incoming safe items; no raw locator; absent/denied resource NotFound; corrupt relation manifest IndexStale/CorruptedProjection.

## 검증
- [x] RED: local related adapter tests
- [x] GREEN: `KnowledgeRelatedPort` implementation
- [x] REFACTOR: source index/documentation
- [x] DOCS: state/task synchronized
- [x] REVIEW: no current/history mix or path/ID leak

## 결과
- 변경: `LocalKnowledgeRelatedAdapter` maps local current link records to safe outbound/inbound related items. It validates requested and candidate resources through the catalog/current repository and uses relation manifest revision.
- 테스트: local related direction/deleted/scope tests -> PASS (2); local read regression -> PASS (2); durable link index regression -> PASS (6); `cargo fmt`, `git diff --check` -> PASS.
- 문서: adapters source index를 갱신했다.
- 위험/다음: desktop v2 currently exposes search only. task050 adds additive current-read/related composition without migrating the legacy navigator.
