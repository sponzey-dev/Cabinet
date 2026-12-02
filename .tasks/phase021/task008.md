# 작업 008: recovery exact-stage checkpoint 보존
Status: Completed

## 목표와 범위
- [x] `RecoveryRequired` operation에 interrupted checkpoint stage를 함께 저장/복원한다.
- [x] retry는 current refs 재검증 후 checkpoint와 일치하는 idempotent stage만 재실행하도록 제한한다.
- [x] 중간 오류/재시작 serialization을 위한 `restore` invariant를 검증한다.
- 제외: journal adapter, command orchestration, other state machine changes.

## 방법 선택
- 대상: `cabinet-domain::asset_original_deletion_operation`와 focused pure tests.
- 위험: retry가 이미 끝난 effect를 건너뛰거나 이후 stage를 성급히 실행하는 것.
- TDD: existing recovery test를 mismatch/matching checkpoint behavior로 강화한 뒤 최소 model 변경.
- 종료: checkpoint survives operation reload; mismatched resume event is rejected; matching resume clears checkpoint and repeats that effect.

## 검증
- [x] RED: new checkpoint API/accessor/restore tests fail before implementation.
- [x] GREEN: recovery checkpoint and existing lifecycle suites PASS.
- [x] REVIEW: checkpoint is part of durable domain value; no history or external I/O enters domain.
- [x] DOCS: domain `source.md`, task/state/context.

## 결과
- 변경: Operation value now persists `resume_checkpoint`; restore validates RecoveryRequired/Resuming invariant and ResumeAt events must match the interrupted stage. New references during recovery leave the reservation in RecoveryRequired.
- 테스트: RED expected missing checkpoint type/accessor/restore/validation. GREEN `asset_original_deletion_operation_tests` 8/8, policy 1/1, asset lifecycle 2/2 PASS; rustfmt PASS.
- 문서: domain `source.md` records durable exact-stage checkpoint and test boundaries.
- 위험/다음: command must persist the complete operation checkpoint and resume with the same operation identity under the shared claim.
