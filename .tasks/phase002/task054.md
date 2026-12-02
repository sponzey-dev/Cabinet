# Task 054. 완료된 문서 저장소 migration 재실행 방지

## 1. Task Purpose
- [x] 첨부 성공 후 앱 재시작이 `document_store_migration.conflict`로 종료되는 원인을 재현한다.
- [x] 유효한 완료 marker 이후 authoritative 저장소가 정상적으로 발전해도 startup이 성공하게 한다.
- [x] 재시작 후 첨부 readback을 완료한다.

## 2. Current Context
- [x] Task 053 첨부 operation은 `completed`이고 current attachment projection은 `ready`다.
- [x] 앱 재시작 시 migration이 legacy와 발전한 authoritative tree를 다시 비교해 conflict를 반환한다.
- [x] 완료 marker가 존재하지만 migration execute가 이를 확인하지 않는다.

## 3. Scope
### Included
- [x] 완료 marker 검증과 idempotent startup short-circuit를 구현한다.
- [x] authoritative pointer/version 발전 및 legacy 보존 회귀 테스트를 추가한다.
- [x] 실제 사용자 profile과 packaged smoke의 재시작을 검증한다.
### Excluded
- [x] legacy 저장소를 삭제하거나 수정하지 않는다.
- [x] authoritative version/pointer를 legacy 값으로 되돌리지 않는다.
- [x] migration schema를 확장하지 않는다.

## 4. Functional Units
### Functional Unit 1
- [x] 유효한 regular marker와 authoritative roots가 있으면 `AlreadyMigrated`를 반환한다.
- [x] marker가 손상됐거나 roots가 누락되면 stable migration error를 반환한다.
### Functional Unit 2
- [x] marker 생성 후 새 version append/current 전환이 migration 재실행으로 막히지 않는다.
- [x] authoritative bytes와 current pointer는 재실행 전후 동일해야 한다.
### Functional Unit 3
- [x] 새 bundle을 실행하고 completed attachment가 재시작 뒤 조회되는지 확인한다.

## 5. Architecture Notes
- [x] 변경은 filesystem migration adapter와 테스트에 한정한다.
- [x] domain/usecase 계약과 첨부 상태머신을 변경하지 않는다.
- [x] marker 검증은 adapter 경계에서 수행한다.

## 6. Configuration Rules
- [x] 새 환경 변수나 설정 파일을 추가하지 않는다.
- [x] bootstrap에서 전달된 app data root와 body policy만 사용한다.

## 7. Logging Requirements
- [x] 새 로그를 추가하지 않으며 경로와 문서 내용을 출력하지 않는다.

## 8. State Machine Requirements
- [x] migration 상태는 `unstarted -> staged -> completed` marker로 유지한다.
- [x] `completed` 이후 execute는 publish나 비교 side effect 없이 종료한다.

## 9. TDD Plan
- [x] 완료 후 authoritative 발전 재실행 테스트가 현재 conflict로 실패함을 확인한다.
- [x] corrupt marker와 missing root 실패 테스트를 추가한다.
- [x] 최소 marker validation 구현 후 focused와 startup 회귀를 통과시킨다.

## 10. Implementation Checklist
- [x] 실패 테스트를 작성한다.
- [x] 완료 marker short-circuit를 구현한다.
- [x] focused, desktop startup, packaged smoke를 실행한다.
- [x] 실제 앱을 두 번 재시작한다.

## 11. Validation Checklist
- [x] authoritative current pointer가 보존된다.
- [x] 기존 첨부 version과 association이 보존된다.
- [x] 손상 marker가 성공으로 오인되지 않는다.
- [x] 앱 프로세스가 재시작 뒤 유지된다.

## 12. Completion Report
- [x] 실패: advanced authoritative test는 `Conflict`, invalid marker test는 잘못된 `NoLegacyData`를 확인했다.
- [x] 통과: migration 3/3, attachment runtime 9/9, desktop import runtime 8/8, packaged smoke error 0.
- [x] 변경 파일: local document store migration adapter와 전용 회귀 테스트.
- [x] 실제 profile은 새 bundle로 두 번 재시작됐고 latest import `completed`와 projection hash를 보존했다.

## 13. Next Task Decision Hook
- [x] 사용자 첨부 성공 보고와 durable/restart 검증을 결합해 Task 053과 plan gate를 완료한다.
- [x] 추가 startup 실패가 없음을 두 번의 실제 profile 실행으로 확인했다.

## 14. Stop Conditions
- [ ] marker 신뢰 정책이 기존 데이터와 충돌하면 사용자 결정을 요청한다.
- [ ] authoritative 데이터 손상 징후가 있으면 자동 수정을 중지한다.
