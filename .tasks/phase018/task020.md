# 작업 020: Canvas expected-revision no-write conflict
Status: Completed

## 목표와 범위
- [x] Canvas usecases reject stale/invalid mutation without persisting a revision or logging false success.
- [x] Native runtime maps stale revision to the stable conflict code and leaves durable state unchanged after reopen.
- [x] Desktop mutation queue serializes against acknowledgements and stops pending work after conflict; no silent retry or overwrite.
- 제외: archive/recovery, target lifetime and viewport restart (follow-up task), package/GUI acceptance.

## 방법 선택
- 현재 순간: Canvas source indexes identify usecase mutation policy, durable repository and UI mutation queue as separate owners. Existing usecase, native runtime, controller/queue and IPC suites expose exact expected-revision boundaries.
- 대상 언어·실행 단위: Rust usecase + native Tauri runtime and focused TypeScript controller/queue/transport contracts; isolated synthetic Canvas state only.
- 지배적 위험: stale drafts may overwrite a newer durable revision, or queued mutations may replay after conflict without a fresh read.
- 선택한 방법론·패턴: inspect expected-revision guard and queue state transition, run existing no-write/reopen/conflict tests, change only a reproducible gap.
- 검증 근거·종료 기준: stale/invalid operation causes no durable mutation; response maps exact conflict; queue retains/reconciles state and stops pending commands until explicit user/controller recovery.

## 검증
- [x] BASELINE: inspected indexed usecase/repository/runtime/controller/transport ownership and expected-revision paths.
- [x] GREEN: Canvas mutation usecase tests — 9/9 PASS.
- [x] GREEN: native Canvas runtime tests — 10/10 PASS, including durable stale-conflict readback.
- [x] GREEN: desktop queue/controller/transport Node tests — 19/19 PASS; queue stops after explicit conflict.
- [x] REFACTOR: no production change; existing contracts passed.
- [x] DOCS: no source index update needed; ownership and test descriptions remain accurate.
- [x] REVIEW: synthetic fixtures only; targeted `git diff --check` PASS.

## 결과
- 변경: no production source changes; expected revision and failure behavior already satisfy the contract.
- 테스트: usecase 9/9, native runtime 10/10, desktop queue/controller/transport 19/19 (38/38 total).
- 문서: no product/source index changes required.
- 위험/다음: revision-safety suites do not close Canvas archive, recovery, target-deletion safety, Graph relation lifecycle or viewport persistence; verify archive/recovery next.
