# 작업 060: P1 retained Rust workspace regression evidence
Status: Completed

## 목표와 범위
- [ ] current P1 changes against the complete locked/offline Rust workspace test suite with retained final exit evidence.
- 제외: package smoke, license decision, final engine selection.

## 방법 선택
- 현재 순간: focused platform/desktop tests pass but full workspace final transcript was previously not retained.
- 지배적 위험: focused tests hide a cross-crate contract regression.
- 선택한 방법론·패턴: one locked/offline workspace command, redirected transcript and final exit capture; do not alter product code for unrelated failures.
- 검증 근거·종료 기준: retained command exit is PASS or any failure is isolated without being attributed to this task by assumption.

## 검증
- [x] RED: retained workspace run exited 101 at legacy v2 access fixture; it used `DurableLocalSearchIndex` while current desktop v2 access resolves the selected FTS5 resource catalog.
- [x] GREEN: fixture now uses `Fts5SearchIndex` and its selected-adapter `resource_for_document`; focused v2 access test passes.
- [ ] REFACTOR: not applicable.
- [x] DOCS: task/state only.
- [x] REVIEW: rerun full workspace after the fixture correction and retain final exit.

## 결과
- 변경: v2 current-read runtime test fixture now creates the resource through selected FTS5 instead of legacy durable index.
- 테스트: first retained `cargo test --locked --offline --workspace` -> FAIL (exit 101, legacy fixture mismatch); `cargo test --locked --offline -p cabinet-desktop-shell --test v2_knowledge_access_runtime_tests` -> PASS (1); corrected retained rerun `cargo test --locked --offline --workspace` -> PASS (exit 0).
- 위험/다음: Rust workspace regression gate is evidenced. Owner license decision remains separately blocked in task059; package-smoke preflight proceeds independently in task061.
