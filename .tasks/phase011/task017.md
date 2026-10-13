# 작업 017: Phase 0 Workspace-wide Rust Integration Gate
Status: Completed

## 목표와 범위
- [x] current source에서 전체 Rust workspace test gate를 실행한다.
- [x] 결과가 Phase 0의 desktop/runtime baseline과 모순되는 stale contract 1건을 식별한다.
- 제외: P3 REST/MCP feature implementation, unrelated failing suite refactor

## 방법 선택
- 현재 순간: focused adapters, desktop shell full suite, asset build, TypeScript suite는 통과했으며 workspace-wide Rust gate만 남아 있다.
- 대상 언어·실행 단위: Cargo workspace integration suite
- 지배적 위험: package 경계 사이의 stale contract 또는 source corruption이 focused test 밖에서 드러나는 것
- 선택한 방법론·패턴: locked/offline full workspace gate; failure는 first failing package의 baseline-recovery task로 국소화
- 검증 근거·종료 기준: `cargo test --workspace --locked --offline`가 current worktree에서 성공한다.

## 검증
- [x] RED: `cargo test --workspace --locked --offline` -> FAIL (`backup_catalog_tests` stale 8-entry assertion)
- [x] REFACTOR: recovery를 task018로 분리
- [x] DOCS: Not required — schema/책임 변경이 아닌 stale expectation 정정
- [x] REVIEW: package 간 실패를 P3 기능 범위로 확장하지 않음

## 결과
- 변경: 없음 — workspace gate에서 stale backup catalog assertion 1건을 발견
- 테스트: `cargo test --workspace --locked --offline` -> FAIL (`backup_catalog_tests` only)
- 문서: Not required
- 위험/다음: task018에서 canonical 9-class manifest summary expectation을 정렬한 뒤 workspace gate를 재실행한다.
