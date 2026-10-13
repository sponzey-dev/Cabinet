# Task 045. 복원 rollback 실패와 재시작 복구 안전성

## 1. Task Purpose
- [x] reopen 실패 뒤 rollback까지 실패한 복원 작업을 성공 또는 일반 실패로 축소하지 않고 `RecoveryRequired`로 영속화한다.
- [x] `.tasks/plan.md` Phase 7의 rollback failure, cleanup/recovery와 partial workspace 차단 목표를 충족한다.
- [x] 다음 시작에서 같은 operation을 중복 적용하지 않고 rollback을 재시도해 이전 workspace로 수렴시킨다.

## 2. Current Context
- [x] Task 044에서 실제 package의 catalog 선택, preview/confirm, restore와 restart 정상 경로가 통과했다.
- [x] usecase test는 reopen 실패 뒤 rollback 성공을 검증하고 adapter test는 `Reopening`/`RollbackRequired` 재시작 복구를 검증한다.
- [x] rollback 자체가 실패할 때 usecase는 현재 storage error만 반환하며 명시적 `RecoveryRequired` 상태를 남기지 않는다.
- [x] 현재 범위는 macOS 개인용 local workspace이며 외부 설정이나 서버 의존성을 추가하지 않는다.

## 3. Scope
### Included
- [x] 복원 상태머신에 rollback 실패와 `RecoveryRequired`를 명시한다.
- [x] usecase가 rollback 실패를 durable recovery 상태로 기록하고 안전한 결과와 Product Log를 반환한다.
- [x] adapter startup recovery가 `RecoveryRequired` operation을 재시도하고 성공 시 `RolledBack`으로 수렴한다.
### Excluded
- [x] 백업 보존 정책과 catalog 성능 benchmark는 후속 태스크로 넘긴다.
- [x] UI retry/cancel copy와 six-menu restore convergence 확장은 후속 태스크로 넘긴다.
- [x] 테스트 전용 실행 스크립트를 생성하지 않는다.

## 4. Functional Units
### Functional Unit 1. 명시적 recovery 상태
- [ ] 입력은 `RollbackRequired + RollbackFailed`, 출력은 `RecoveryRequired`와 안정적인 Product Log event다.
- [ ] `RecoveryRequired`는 `Completed`가 아니며 정상 완료 응답으로 표시할 수 없다.
- [ ] terminal success와 섞이거나 임의의 상태에서 전이하면 실패한다.
### Functional Unit 2. rollback 실패 usecase
- [ ] reopen 실패와 rollback port 실패를 주입하면 operation을 `RecoveryRequired`로 기록한다.
- [ ] 출력은 retry 가능한 recovery 상태와 `RESTORE_ROLLBACK_FAILED`를 제공하고 finalize를 호출하지 않는다.
- [ ] package identity, 경로, 문서 원문을 Product Log에 기록하지 않는다.
### Functional Unit 3. 재시작 rollback 재개
- [ ] durable `RecoveryRequired` operation은 startup recovery에서 rollback slot을 재적용한다.
- [ ] rollback 성공 뒤 이전 authoritative/projection data와 `RolledBack` status를 durable readback한다.
- [ ] 재시작 복구가 다시 실패하면 `Completed`로 바꾸지 않고 cleanup-required report에 포함한다.

## 5. Architecture Notes
- [ ] Domain은 상태와 전이만 정의하고 filesystem을 참조하지 않는다.
- [ ] Usecase는 `BackupRestoreStore` port로 recovery 상태 기록을 요청한다.
- [ ] Adapter만 rollback slot과 status 파일을 읽고 쓴다.
- [ ] UI/native framework type을 domain/usecase에 추가하지 않는다.
- [ ] rollback 실패와 상태 기록 실패를 구분하되 둘 다 성공으로 반환하지 않는다.

## 6. Configuration Rules
- [x] 새 외부 설정은 없다.
- [ ] app data root는 composition root에서 주입된 값을 그대로 사용한다.
- [ ] runtime 환경 재조회와 중간 설정 변경이 없음을 확인한다.

## 7. Logging Requirements
### Product Log
- [ ] `restore.recovery_required`, state와 안정적 error code만 기록한다.
- [ ] 문서 본문, asset bytes, 절대 경로와 package 원문 ID를 추가하지 않는다.
### Field Debug Log
- [x] 이 태스크에서는 추가하지 않는다. durable state와 Product Log로 판정한다.
### Development Log
- [x] 테스트 assertions로 대체하며 production 기본 로그를 추가하지 않는다.

## 8. State Machine Requirements
- [ ] `RollbackRequired + RollbackFailed -> RecoveryRequired`를 정의한다.
- [ ] `RecoveryRequired + RecoveryRequested -> RollbackRequired`와 rollback side effect를 정의한다.
- [ ] `RecoveryRequired`를 `Completed` terminal과 구분한다.
- [ ] invalid transition은 `RESTORE_INVALID_TRANSITION`으로 fail closed한다.

## 9. TDD Plan
- [ ] domain transition 실패 테스트를 먼저 작성한다.
- [ ] fake rollback failure usecase 테스트를 먼저 작성하고 RED를 확인한다.
- [ ] durable adapter restart recovery 테스트를 먼저 작성하고 RED를 확인한다.
- [ ] 최소 enum/port/usecase/adapter 변경으로 통과시킨다.
- [ ] 관련 정상 restore/rollback/restart 회귀 테스트를 실행한다.

## 10. Implementation Checklist
- [ ] 테스트 파일을 먼저 수정한다.
- [ ] RED 결과를 기록한다.
- [ ] 상태 enum/event/transition을 최소 변경한다.
- [ ] recovery 상태 기록 port와 구현을 추가한다.
- [ ] usecase rollback failure 결과와 로그를 연결한다.
- [ ] startup recovery에 `RecoveryRequired`를 포함한다.
- [ ] rustfmt와 관련 crate 테스트를 실행한다.

## 11. Validation Checklist
- [ ] rollback 실패 뒤 finalize와 completed log가 발생하지 않는다.
- [ ] operation status가 재시작 가능한 `RecoveryRequired`다.
- [ ] startup recovery 성공 뒤 이전 workspace와 `RolledBack`이 유지된다.
- [ ] recovery 재실패는 cleanup-required report에 남는다.
- [ ] Domain/Usecase에 filesystem/framework 의존성이 없다.
- [ ] 외부 환경 값 재조회와 전역 mutable 설정이 없다.
- [ ] Product/Field Debug/Development 로그 분류가 지켜진다.

## 12. Completion Report
- [x] RED는 domain enum/event 3건, port method, adapter method 부재에서 각각 확인했다.
- [x] GREEN은 domain 6건, usecase 7건, adapter 8건, native runtime/contract 6건, TS controller/transport/surface 27건이다.
- [x] `RecoveryRequired` 상태, retry 전이, durable status encoding, startup rollback 재개와 strict native/TS/UI 표시를 연결했다.
- [x] bundle 재생성에 성공했고 UI는 복구 필요를 완료로 표시하지 않으며 복구 재시도만 제공한다.
- [x] rollback journal 원본 slot 손상 시 fail-closed 여부와 six-menu convergence는 Task 046 이후로 남긴다.

## 13. Next Task Decision Hook
- [x] rollback journal 손상 시 partial workspace 삭제 위험을 가장 큰 gap으로 선택했다.
- [x] Task 046을 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] rollback 실패를 durable state로 기록할 안전한 경계를 만들 수 없다.
- [ ] 복구 테스트가 실제 workspace 손상을 발견한다.
- [ ] 사용자 결정 없이는 기존 backup 호환성을 유지할 수 없다.
