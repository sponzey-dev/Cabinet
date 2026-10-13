# 작업 027: Quick Capture→Inbox durable restart flow
Status: In Progress

## 목표와 범위
- [ ] Quick Capture save, failure/draft recovery and Home handoff behavior remain durable and identity-safe.
- [ ] Inbox pending→completed transition is idempotent, survives runtime reconstruction and does not expose document identity through its completion token.
- [ ] After restart, Home recent and desktop Search resolve the exact captured current document whose Inbox item is completed.
- [ ] Existing keyboard/route/surface contracts are tested; package smoke, human GUI, real global shortcut/IME, other machine remain excluded.

## 방법 선택
- 현재 순간: Phase 7 search/REST is complete and search freshness/performance evidence is recorded. Phase 8 REQ-12 focuses Quick Capture and Inbox.
- 대상 언어·실행 단위: Rust usecase/adapter/Tauri tests and focused TypeScript capture/Inbox surface contracts, using an isolated synthetic profile.
- 지배적 위험: capture reports success before durable current/projection readback, Inbox completion drifts from the saved document, or restart duplicates/loses capture and Home/Search pointers.
- 선택한 방법론·패턴: inspect existing indexed contracts; add one same-profile cross-surface restart test if absent; run failure/retry/unit/runtime tests and relevant TypeScript contracts.
- 검증 근거·종료 기준: saved canonical body/title, Inbox pending/completed status, Home recent and Search hit refer to the same captured current document before/after runtime restart; synthetic only.

## 검증
- [ ] BASELINE: source/test indexes and current capture/inbox test coverage confirmed.
- [ ] RED: add and run a failing cross-surface restart test if no equivalent test exists.
- [ ] GREEN: focused failure/retry/runtime/adapter/UI suites pass; implement only demonstrated defect.
- [ ] REFACTOR: separate from behavior changes and only if needed.
- [ ] DOCS: update source index if test/source ownership changes.
- [ ] REVIEW: `git diff --check`; no package, user data, clipboard history, real credentials, other-machine or human GUI claim.

## 결과
- 변경: 진행 중.
- 테스트: 미실행.
- 문서: task027만 생성.
- 위험/다음: Phase 9 covers default initialization, backup/restore, migration; package identity is reserved for Phase 10.
