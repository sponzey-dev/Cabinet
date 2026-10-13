# 작업 009: restore 중단 복구와 idempotent continuation
Status: Completed

## 목표와 범위
- [x] append 전 실패는 current/history/association/projection을 변경하지 않고 재시도 가능한 안정적 오류로 끝난다.
- [x] append 또는 current 전환 이후 중단은 성공으로 보고되지 않고 `RecoveryRequired`/비종결 journal로 남으며 current를 복원 전 상태로 보존한다.
- [x] 재시작 뒤 같은 operation identity의 재개는 projection/readback을 완료하고 restore version을 중복 append하지 않는다.
- 제외: Phase 2 이외 기능 구현, workspace backup format 변경, UI 재설계, 신규 API, package/GUI 인증.

## 방법 선택
- 현재 순간: task008에서 preview/apply guard, append-only 성공, stale no-write 및 durable current/history/첨부/title restart readback을 current source에서 확인했다.
- 대상 언어·실행 단위: restore usecase, operation journal/restore adapter, native authoring composition과 child-process/restart 경계.
- 지배적 위험: durable append/current switch와 derived projection handoff 사이 process interruption 또는 I/O failure가 부분 성공·중복 revision·association drift로 노출될 수 있다.
- 선택한 방법론·패턴: 기존 failure-injection 및 operation-state tests를 기준선으로 확인하고 빠진 durable assertion만 TDD로 추가한다. 같은 operation ID/fingerprint/expected version 및 현재 보상·재개 contract를 보존한다.
- 검증 근거·종료 기준: 각 실패 지점에서 journal/state, current pointer/body, version history, attachment association와 projection work를 검증하고 process restart + same-identity retry가 exactly-once convergence를 이룬다.

## 검증
- [x] RED/BASELINE: current source includes failure/restart coverage for partial primary writes, pending-journal gap, pointer-switch interruption, projection failure and desktop derived-work handoff/terminal process interruption.
- [x] GREEN: all focused failure/restart/idempotency suites pass; no missing behavior or assertion gap required a production/test change.
- [x] REFACTOR: no code change; restore usecase, adapter and desktop boundaries remain intact.
- [x] DOCS: current restore/recovery evidence synchronized to `PROJECT.md` REQ-06, native/usecase source indexes, README, ROADMAP and SCHEDULE.
- [x] REVIEW: focused Rust/native restart tests 35/35 PASS; `git diff --check` PASS.

## 결과
- 변경: production behavior unchanged; latest restore recovery evidence and source/document indexes updated.
- 테스트: `local_restore_document_revision_runtime_tests` 6/6 + `local_restore_projection_recovery_runtime_tests` 8/8 + `document_authoring_runtime_tests` 18/18 + desktop-shell restore-filtered unit tests 3/3 = 35/35 PASS. Coverage includes rollback/preservation before publication, exact restore-version replay, append/pointer/journal interruption repair, non-promotion of failed restores, idempotent restart, and terminal/handoff child-process crash boundaries.
- 문서: `PROJECT.md` REQ-06, native/usecase source indexes, README, ROADMAP, SCHEDULE, `.tasks/state.md`, `.tasks/context.md`.
- 위험/다음: task008–009 close Phase 2 restore success/recovery contracts at the focused current-source level; Phase 3 task010 audits guarded current delete/fan-out/restart and shared-reference preservation. No new package receipt, aggregate workspace test or user GUI sign-off.
