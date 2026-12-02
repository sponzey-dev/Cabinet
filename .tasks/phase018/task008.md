# 작업 008: restore preview와 append-only 성공 경로
Status: Completed

## 목표와 범위
- [x] preview는 변경 없이 대상 version과 preview 당시 expected current version/diff를 돌려준다.
- [x] guarded apply는 stale current에서 어떤 write도 하지 않고, 성공 시 과거 snapshot을 보존한 새 current version을 append한다.
- [x] 같은 restore operation 재시도는 version/history/current pointer를 중복 변경하지 않는다.
- 제외: projection/handoff 실패와 process-restart 복구(다음 slice), UI redesign, package receipt.

## 방법 선택
- 현재 순간: current/history/diff query boundary가 통과했다. Usecase·adapter·Tauri restore 경로는 이미 분리되어 있으나 이번 plan에서 focused current-source run은 아직 없다.
- 대상 언어·실행 단위: Rust usecase/adapter, isolated desktop authoring runtime.
- 지배적 위험: stale preview 적용이나 재시도가 current를 덮거나 history version을 중복 append할 수 있다.
- 선택한 방법론·패턴: preview read-only, expected-version conflict, append-only success와 operation replay characterization을 먼저 실행하고 공백에만 TDD 수정한다.
- 검증 근거·종료 기준: current/body/title/attachments/history/pointer readback이 expected version과 operation result에 맞는다.

## 검증
- [x] BASELINE: preview read-only, expected-current guard, append, stale conflict and operation replay tests inspected and passed.
- [x] GREEN: no defect found; successful restore appends one current revision with target body/attachments, stale retry adds no version/projection work, and same operation returns the saved revision without recommit.
- [x] REFACTOR: Not required; port and runtime boundaries are already separated.
- [x] DOCS: Not required: public contract/behavior and source ownership did not change.
- [x] REVIEW: 9 focused tests pass and targeted `git diff --check` passes.

## 결과
- 변경: Production behavior unchanged; preview, guarded append-only success, stale no-write and operation replay are verified.
- 테스트: usecase 7/7 (`preview_document_restore_tests`, `restore_document_revision_tests`), adapter runtime 1/1, desktop authoring runtime 1/1 — 9/9 PASS. Runtime readback confirms new current version, exact body/title and attachment projection; replay does not increase history count.
- 문서: Not required: no public behavior or ownership boundary changed; `git diff --check` PASS.
- 위험/다음: projection/handoff failure and OS-process interruption/restart recovery remain unverified for this plan.
