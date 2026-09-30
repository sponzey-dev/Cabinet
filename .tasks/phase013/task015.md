# 작업 015: Phase 5B 비GUI 전체 회귀
Status: Completed

## 목표와 범위
- [x] Latest worktree에서 asset build 이후 전체 TypeScript suite를 순차 실행해 통합 회귀 상태를 확정한다.
- [x] `cargo test --workspace --locked --offline`로 모든 Rust workspace package/test target을 검증하고 hang/failure를 끝까지 진단한다.
- 제외: packaged GUI, fresh release package/probe, performance/security gates (후속 task); source 변경은 발견된 구체적인 제품 결함에만 허용한다.

## 방법 선택
- 현재 순간: Phase 5A restore guard/recovery focused tests는 GREEN이며 task014/state/context는 최신 근거로 동기화됐다. Worktree는 매우 dirty하므로 기존 변경을 보존한다.
- 대상 언어·실행 단위: repository asset build, Node/TypeScript desktop tests, Cargo workspace Rust tests.
- 지배적 위험: test hang 또는 동시 dirty source 변경을 통합 suite의 최초 failure와 혼동해 부분 성공으로 보고할 수 있다.
- 선택한 방법론·패턴: source/build 순서를 지키고 JS tests는 concurrency=1, Rust workspace는 locked/offline로 한 번 실행한다. Failure 시 live process 확인 후 첫 actionable failure만 분리 진단하며 원인 없이 재실행·범위 축소로 성공 처리하지 않는다.
- 검증 근거·종료 기준: 세 command의 final exit와 test totals를 기록한다. 각 실패는 최초 원인, affected test/package, process terminal 상태 및 재개 조건이 특정되어야 한다.

## 검증
- [x] BASELINE: current dirty worktree를 유지하고 asset build → TypeScript → Rust workspace 순서로 실행했다; clean/reset하지 않았다.
- [x] GREEN: asset build exit 0; TypeScript 1,021 passed/0 failed/0 skipped; Rust workspace exit 0, 1,879 passed/0 failed/4 ignored across 476 result summaries.
- [x] REFACTOR: Not required — 전체 회귀 검증 작업으로 production code를 변경하지 않았다.
- [x] DOCS: `PROJECT.md` current-status/REQ-06 및 `MVP_RELEASE.md` Current Release Evidence에 2026-09-28 aggregate를 기록했다. `source.md` Not required — source ownership/boundary/file set가 변경되지 않았다.
- [x] REVIEW: cargo command exited 0 and proceeded through all packages/doc tests; no failure/hang observed. Four ignored tests remain separate release/performance gates; final package/GUI evidence is not inferred from these tests.

## 결과
- 변경: 없음(전체 workspace regression evidence only).
- 테스트: asset build exit 0; `node --experimental-strip-types --test --test-concurrency=1 apps/desktop/tests/*.ts` PASS 1,021/1,021 (0 skipped); `cargo test --workspace --locked --offline` PASS (1,879 passed, 0 failed, 4 ignored; 476 result summaries); live command completed exit 0.
- 문서: `PROJECT.md` §요구사항 상태표/REQ-06, `MVP_RELEASE.md` Current Release Evidence updated. No source index changes required.
- 위험/다음: 4 ignored tests and release-mode performance/security gates remain; no final package identity/probe yet. Proceed to task016.
