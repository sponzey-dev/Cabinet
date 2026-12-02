# 작업 027: Capture 입력과 draft 복구 경험
Status: Completed

## 목표와 범위
- [x] explicit paste plain Markdown 입력에서 `Cmd+Enter` 저장, 중복 제출 방지와 saved/open-document affordance를 제공한다.
- [x] save/close 실패 뒤 draft 복구·명시 discard를 runtime과 UI 경계에서 안전하게 연결한다.
- 제외: Inbox sidebar placement, package 접근성 최종 인증.

## 방법 선택
- 현재 순간: quick-capture surface는 기본 submit만 제공하며 Cmd+Enter, draft persistence, 저장 후 문서 열기 동작이 없다.
- 대상 언어·실행 단위: desktop React presentation, Tauri runtime command boundary와 capture draft port.
- 지배적 위험: UI local state를 draft authority로 만들거나 본문/identity를 안전하지 않은 DTO·로그로 누출하는 것.
- 선택한 방법론·패턴: TDD, thin controller/presenter with explicit draft lifecycle command.
- 검증 근거·종료 기준: keyboard, duplicate, close/reopen, discard, failure recovery와 safe response contract tests가 통과한다.

## 검증
- [x] RED: missing Cmd+Enter behavior is rejected by surface contract test.
- [x] GREEN: explicit paste, keyboard save, recovery/discard and saved affordance pass. (post-commit RecoveryRequired resume 포함)
- [x] REFACTOR: UI ref가 in-flight만 조정하며 draft persistence를 capture port/adapter로 분리했다.
- [x] DOCS: ports/adapters/usecases/desktop/tauri source index and task/state synchronization.
- [x] REVIEW: public output/log에 body/draft/path/internal identity를 추가하지 않았다.

## 결과
- 변경: textarea Cmd/Ctrl+Enter, accessibility key shortcut, in-flight deduplication, workspace-scoped durable CaptureNoteDraft, runtime draft-first save/safe-retain 및 capability-scoped private draft save/load/discard를 추가했다.
- 테스트: `node --test apps/desktop/tests/quick_capture_surface_contract_tests.ts` -> PASS (2); `node scripts/desktop_asset_builder.mjs` -> PASS; `cargo test -p cabinet-adapters --test local_capture_note_store_tests --locked capture_draft_survives_restart_and_explicit_discard` -> PASS (1); `cargo test -p cabinet-desktop-shell --test quick_capture_runtime_tests --locked failed_capture_keeps_the_draft_and_remains_recovery_required` -> PASS (1); `cargo test -p cabinet-desktop-shell --test quick_capture_runtime_tests --locked private_quick_capture_capability_loads_and_discards_only_the_pending_draft` -> PASS (1); `cargo test -p cabinet-desktop-shell --test quick_capture_runtime_tests --locked private_draft_save_survives_runtime_restart_before_window_close` -> PASS (1)
- 문서: `crates/cabinet-ports/src/source.md`, `crates/cabinet-adapters/src/source.md`, `crates/cabinet-usecases/src/source.md`, `apps/desktop/src/source.md`, `apps/desktop/src-tauri/src/source.md` 동기화 완료.
- 위험/다음: pre-commit receipt 없는 failure는 durable draft를 유지한 safe RecoveryRequired로 남는다; 다음은 Inbox sidebar placement다.
