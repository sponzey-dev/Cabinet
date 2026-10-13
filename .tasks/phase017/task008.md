# 작업 008: expected-current guarded append-only restore
Status: Completed

## 목표와 범위
- [x] restore preview는 read-only이고 apply command는 preview 당시 expected current version을 요구한다.
- [x] current가 바뀐 충돌은 어떤 write도 하지 않으며 성공 restore는 snapshot을 덮어쓰지 않고 새 version을 append한다.
- [x] 새 프로세스 current/history readback에서 본문·파생 제목·첨부 association이 같은 restored version을 가리킨다.
- 제외: 중간 I/O 장애별 recovery journal 변경(task009), 사용자 UI 재설계, backup scope 확대.

## 방법 선택
- 현재 순간: Phase 2 task005–007 current authoring, source editing 및 diff 경계가 focused tests로 확인됐다. restore usecase/native runtime/e2e 경계는 아직 이 active plan에서 current-source 재검증하지 않았다.
- 대상 언어·실행 단위: Rust restore usecase/adapter, desktop durable runtime and restart integration; existing presentation controls only where needed.
- 지배적 위험: stale preview가 현재 문서를 덮거나 이전 snapshot을 수정하고, 복원 후 title/projection/association이 서로 다른 version을 가리킬 수 있다.
- 선택한 방법론·패턴: source index/test-first audit로 existing restore contract를 재현한 뒤 최소 갭만 고친다. expected current guard는 append와 current 전환보다 먼저 적용한다.
- 검증 근거·종료 기준: stale conflict zero writes, success creates exactly one new version, prior history survives, and durable restart current/title/association readback agrees.

## 검증
- [x] RED/BASELINE: existing preview/apply, expected-current conflict, append/history and durable restart assertions were audited. No missing behavior was found in this boundary.
- [x] GREEN: focused current-source usecase/runtime/restart tests pass; no production change was required.
- [x] REFACTOR: existing domain/usecase/port, durable adapter and UI boundaries remain unchanged.
- [x] DOCS: current restore evidence is reflected in `PROJECT.md` REQ-06/07, source indexes, README, ROADMAP and SCHEDULE.
- [x] REVIEW: targeted Rust/native tests and durable current/history/asset/title readback passed; `git diff --check` is recorded in loop state.

## 결과
- 변경: production behavior unchanged; current-source evidence and source/document indexes updated.
- 테스트: usecase suites 16/16 (`authoritative_restore_preview_tests`, `preview_document_restore_tests`, `restore_document_revision_tests`, `restore_document_version_tests`, `restore_target_asset_preflight_tests`); desktop/native suites 26/26 (`document_authoring_runtime_tests`, `document_attachment_mutation_runtime_tests`, `shared_attachment_restore_backup_roundtrip_e2e`). Total 42/42 PASS. The restart E2E confirms restored body/current version/history, both linked asset associations and current-derived linked-document titles after backup restore and runtime reopen.
- 문서: `PROJECT.md` REQ-06/07, `crates/cabinet-usecases/src/source.md`, `apps/desktop/src-tauri/src/source.md`, `apps/desktop/src-tauri/source.md`, README, ROADMAP, SCHEDULE, `.tasks/state.md`, `.tasks/context.md`.
- 위험/다음: post-append/current-switch/projection handoff failure and restart recovery/idempotent continuation remain task009; package receipt, GUI sign-off and aggregate workspace tests were not performed.
