# 작업 017: Quick Capture·Inbox durable flow
Status: Completed

## 목표와 범위
- [x] Quick Capture 성공은 canonical document commit/readback 및 pending Inbox metadata와 같은 document identity에 연결된다.
- [x] same-operation retry/recovery는 duplicate document/metadata/projection을 만들지 않고 정확한 durable handoff로 수렴한다.
- [x] Inbox completion/pagination과 Home/Search/restart readback이 같은 current document를 가리킨다.
- 포함: capture claims/lifecycle, draft recovery boundary, canonical commit, Inbox metadata/index, projection/handoff/recovery, desktop/native typed flow.
- 제외: 새 capture mode, clipboard/history access, actual human global-hotkey/IME approval, package receipt (Phase 10), MCP/remote, real user documents.

## 방법 선택
- 현재 순간: Phase 6 Search and existing REST checks passed; Phase 7 owns only the existing personal-local Quick Capture/Inbox workflow.
- 대상 언어·실행 단위: Rust usecase/adapters/platform/Tauri and TypeScript desktop boundaries with synthetic bodies/identities, fake clocks/ports and isolated temporary roots.
- 지배적 위험: reporting capture success before canonical commit/readback, losing the exact identity during window handoff, duplicate Inbox/projection state on retry, or restart reads disagreeing.
- 선택한 방법론·패턴: inspect current source/test indexes and changed paths first; keep clipboard/user data out of tests; use RED→GREEN only for a reproduced contract failure.
- 검증 근거·종료 기준: explicit commit/readback, idempotent retry/recovery, Inbox state transition, exact handoff identity and post-restart Home/Search/canonical readback; sync REQ-12 and indexes without claiming human GUI/package acceptance.

## 검증
- [x] BASELINE: inspected capture/Inbox owners and test indexes, plus the exact diffs of existing modified Tauri capture/restart tests; preserved those changes.
- [x] GREEN: usecase 24/24, adapter 13/13, Tauri capture/Inbox 15/15 and desktop surface 4/4 (56/56); only synthetic bodies and isolated temporary stores were used.
- [x] REFACTOR: not required; existing contracts passed and no product behavior changed.
- [x] DOCS: usecase/adapter/Tauri/desktop test indexes and PROJECT REQ-12 synchronized; package result remains deferred to Phase 10.
- [x] REVIEW: immutable capture identity, idempotent retry/completion, pending metadata, projection recovery, same-document Home/Search/current-body readback after restart, and no clipboard/history/user-data access match the tests.

## 결과
- 변경: tests and documentation only; no product behavior change. The pre-existing modified `quick_capture_runtime_tests.rs` and `inbox_runtime_tests.rs` regressions were inspected, preserved and passed.
- 테스트: usecase 24/24 (capture claim/state/execution, metadata, Inbox query/completion and deleted metadata cleanup); adapter 13/13 (durable capture/draft/Inbox metadata/index/recovery); Tauri 15/15 (capture, retry after failed Home/Search projection handoff, Inbox completion and restart Home/Search/v2 current-body identity); desktop TypeScript 4/4 (Quick Capture/Inbox surface/entry contracts). Total 56/56.
- 문서: usecase/adapter/Tauri/desktop source indexes and PROJECT REQ-12 updated; no package receipt or human GUI claim.
- 위험/다음: packaged Quick Capture→Inbox and same-app restart workflow remains a Phase 10 check; human shortcut/IME behavior remains outside this source-only task. Phase 8 Task 018 verifies first-run initialization and supported document-store migration.
