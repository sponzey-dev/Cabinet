# 작업 050: P1 current workspace catalog port and local adapter
Status: Completed

## 목표와 범위
- [x] bootstrap recovery가 canonical current-workspace identity를 bounded하게 열거할 수 있는 port를 추가한다.
- [x] local adapter가 `authoring-current` directory만 안전하게 열거·decode·정렬하고 corruption/limit을 fail-closed 처리하게 한다.
- 제외: generation persistence, automatic bootstrap repair, search index recreation, history scan.

## 방법 선택
- 현재 순간: per-workspace reconcile은 존재하지만 bootstrap target workspace authority가 없다.
- 대상 언어·실행 단위: ports contract, adapters filesystem boundary와 unit/integration tests.
- 지배적 위험: UI/composition이 filesystem layout을 해석하거나 malformed/symlink entry를 정상 workspace로 취급하는 것.
- 선택한 방법론·패턴: consumer-owned `CurrentWorkspaceCatalog` port; adapter owns filesystem encoding; bounded deterministic list and typed errors.
- 검증 근거·종료 기준: empty, multiple encoded workspaces, invalid limit, excess limit and malformed/symlink directory tests pass; port has no filesystem types.

## 검증
- [x] RED: adapter test initially failed because the local workspace catalog module did not exist.
- [x] GREEN: `CurrentWorkspaceCatalog` is a filesystem-free port; `LocalCurrentWorkspaceCatalog` reads only canonical `authoring-current`, reuses the document segment decoder, sorts workspace identities, and rejects invalid limit, excess, malformed and symlink entries.
- [x] REFACTOR: shared decoder is `pub(crate)` rather than duplicated.
- [x] DOCS: ports/adapters `source.md` indexes updated.
- [x] REVIEW: no source/path appears in the contract; recovery orchestration and search index recreation remain unimplemented.

## 결과
- 변경: bounded current-workspace catalog port and local adapter added for the later recovery bootstrap coordinator.
- 테스트: `cargo test --locked --offline -p cabinet-adapters --test local_current_workspace_catalog_tests` -> PASS (4); targeted `git diff --check` -> PASS.
- 위험/다음: task051 should introduce a durable search-generation state repository contract and tests; only then may bootstrap orchestration combine catalog, reconcile and verified activation.
