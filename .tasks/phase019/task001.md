# 작업 001: Quick Capture/Inbox 현재 source 재검증
Status: Completed

## 목표와 범위
- [x] Capture 저장·projection handoff·Inbox 완료·재시작 뒤 Home/Search/canonical body가 동일한 현재 문서 identity를 가리킨다.
- [x] Handoff 실패 후 같은 operation retry가 중복 capture나 metadata를 만들지 않고 projection을 복구한다.
- 포함: current-source TypeScript surface contracts, usecase/adapter/Tauri focused suites, 관련 source index 및 요구 상태 동기화.
- 제외: 새 package receipt (Phase 4), 실사용 clipboard/Keychain/profile, UI 재설계, 사람 GUI/다른 컴퓨터.

## 방법 선택
- 현재 순간: Quick Capture runtime은 canonical document commit 뒤 Home recent, link catalog/reference fanout과 durable Search/Graph/Link projection work를 handoff한다. 해당 handoff 실패는 `RecoveryRequired` 후 재시도한다. durable Inbox metadata에는 document association이 있다.
- 대상 언어·실행 단위: Rust `cabinet-usecases`/`cabinet-adapters` 및 Tauri integration test; desktop TypeScript capture/Inbox contract tests; 격리 synthetic profile.
- 지배적 위험: capture 성공 표시와 Search/Home/Inbox authority가 분기하거나 실패 재시도가 document/metadata/projection work를 중복 생성하는 것.
- 선택한 방법론·패턴: 현재 source에 이미 추가된 cross-surface restart/failure tests를 먼저 재검증하고, 결함이 드러날 때만 failing case로 축소해 최소 수정한다. source index와 문서 소유권을 기준선과 대조한다.
- 검증 근거·종료 기준: 성공·실패/retry·restart가 같은 current document identity/body를 제공하고 TypeScript/Rust focused suites가 통과하며 historical package evidence를 최신 receipt로 혼동하지 않는다.

## 검증
- [x] BASELINE: source indexes and direct source/tests confirmed; package receipt remains tied to recorded historical source identity.
- [x] RED: cross-surface Search miss and absent projection queue were reproduced before the existing handoff implementation; current regression tests cover both normal restart and failed-handoff retry.
- [x] GREEN: Tauri 15/15, usecase 22/22, adapter 31/31, TypeScript surface 4/4 pass.
- [x] REFACTOR: Not required; this task corrected responsibility documentation only, with no production behavior change.
- [x] DOCS: capture adapter declaration/source index, Tauri and TypeScript test indexes, PROJECT and README reflect current-source evidence and defer package identity to Phase 4.
- [x] REVIEW: synthetic inputs only; retry and restart invariants confirmed; `git diff --check` passed.

## 결과
- 변경: 새 기능 code change 불필요; capture projection handoff 구현 및 restart/retry regression tests가 기존 worktree에 존재한다. 책임 설명과 source indexes를 현재 계약에 맞춰 갱신했다.
- 테스트: `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --test quick_capture_runtime_tests --test inbox_runtime_tests --locked --offline` -> 15 passed; usecase focused suites -> 22 passed; adapter focused suites -> 31 passed; `node --experimental-strip-types --test --test-concurrency=1 apps/desktop/tests/quick_capture_surface_contract_tests.ts apps/desktop/tests/inbox_surface_contract_tests.ts` -> 4 passed. Tauri suite includes the existing durable capture p95 threshold assertion, which passed.
- 문서: adapter/test `source.md`, `PROJECT.md`, `README.md`, `ROADMAP.md`, `SCHEDULE.md` synced; `MVP_RELEASE.md` unchanged because no new artifact was built.
- 위험/다음: `.tasks/phase018/task027.md` remains historical In Progress and `.tasks/phase013/task027` is an older package identity; neither is current completion/receipt. Phase 2 validates first-run and supported migration inputs.
