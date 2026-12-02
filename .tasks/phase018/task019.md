# 작업 019: Local/Global Graph runtime parity proof
Status: Completed

## 목표와 범위
- [x] One synthetic current workspace and shared relation projection produce consistent shared document/asset node labels, availability, navigation and canonical tags in Local and Global Graph runtime DTOs.
- [x] Shared relation edges retain the same identity, endpoints and kind in both Graph modes.
- [x] Keep mode-specific scope explicit: Local is center/depth/direction bounded; Global combines the current catalog with relation projections.
- 제외: renderer preference behavior (task018), app/DMG/GUI acceptance.

## 방법 선택
- 현재 순간: `global_graph_runtime_tests.rs` says Local/Global node labels match but currently exercises only Global mode; local runtime and global runtime share `graph_node_dto` mapping and the same durable composite Graph projection store.
- 대상 언어·실행 단위: one Rust native runtime integration test using a temporary root with current documents, durable Graph relation projection and current version pointer.
- 지배적 위험: separate runtime test fixtures can pass independently while drifting on tags, safe labels, or relation edge mapping.
- 선택한 방법론·패턴: extend the existing explicitly named parity test with Local and Global calls against one fixture, compare only common safe DTO fields and edges, and run the full owning native runtime suite.
- 검증 근거·종료 기준: direct same-fixture equality of document/tag/asset presentation fields and relation edge tuples; no product runtime changes unless the new test exposes a mismatch.

## 검증
- [x] RED/BASELINE: inspected the parity-named Global test and confirmed it only exercised Global before this task; inspected both runtime compositions.
- [x] GREEN: extended the existing same-fixture assertion to run Local and Global and compare shared node DTO fields and relation edge tuples.
- [x] GREEN: full native `global_graph_runtime_tests` suite — 7/7 PASS.
- [x] REFACTOR: no product code expected; only the missing parity assertion was added.
- [x] DOCS: updated `apps/desktop/src-tauri/tests/source.md` for the direct parity coverage.
- [x] REVIEW: synthetic temp root only; targeted `git diff --check` PASS.

## 결과
- 변경: no production runtime code change; added a direct same-fixture Local/Global runtime parity assertion in `global_graph_runtime_tests.rs`.
- 테스트: native Global Graph runtime integration suite 7/7 PASS including direct document/asset safe DTO+tags and relation-edge identity/endpoints/kind comparison.
- 문서: updated the native runtime `source.md` index to document explicit parity coverage.
- 위험/다음: center-local traversal and whole-workspace Global catalog have intentionally different scope/filter contracts; comparison is limited to shared current nodes and relation edges. Phase 5 requirements now have focused evidence.
