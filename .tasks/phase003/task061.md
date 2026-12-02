# Task 061. Packaged restart 문서·첨부·Canvas 증거 계약 완결

## 1. Task Purpose
- [x] native restart가 이미 검증하는 첨부와 Canvas durable readback을 release evidence가 모두 보존하게 한다.
- [x] `.tasks/plan.md`의 앱 재시작 후 메뉴 데이터 유지와 stale/missing evidence 거부 목표에 기여한다.
- [x] 완료 후 Canvas restart marker 누락 또는 false인 stdout은 Passed receipt를 만들 수 없어야 한다.

## 2. Current Context
- [x] Task060 actual package restart는 첨부와 Canvas readback 모두 true로 통과했다.
- [x] `parseRestartPackagedSmokeOutput`은 `attachment_restart_readback_verified`만 인식한다.
- [x] `PackagedSmokeEvidence`와 release mapper도 Canvas restart 결과를 보존하지 않는다.
- [x] 이 누락을 해소하지 않으면 package receipt가 plan의 Canvas restart 완료를 증명할 수 없다.

## 3. Scope
### Included
- [x] restart parser가 attachment와 Canvas marker를 모두 필수 true로 검증한다.
- [x] packaged evidence와 release measured values에 두 durable readback 결과를 보존한다.
- [x] 누락/false/fixture drift 테스트와 current package output parsing을 검증한다.

### Excluded
- [x] 제품 runtime과 durable schema를 변경하지 않는다.
- [x] 새 shell script나 외부 설정을 추가하지 않는다.
- [x] upgraded existing profile journey와 전체 139개 requirement mapping은 후속 task로 넘긴다.

## 4. Functional Units
### Functional Unit 1. Restart parser
- [x] 입력은 restart stdout과 profile fingerprint다.
- [x] 출력은 두 readback이 literal true인 immutable `RestartPassed` 결과다.
- [x] marker 누락, false, 중복, malformed와 non-zero error는 stable error로 실패한다.

### Functional Unit 2. Evidence propagation
- [x] `createPackagedSmokeEvidence`가 Canvas restart true를 전달한다.
- [x] `mapPackagedSmokeEvidence`가 attachment와 Canvas restart 수치를 각각 기록한다.
- [x] stdout, profile path, 내부 ID와 사용자 원문은 record에 저장하지 않는다.

### Functional Unit 3. Current output verification
- [x] Task060에서 생성한 actual restart stdout 형식을 parser에 입력해 통과시킨다.
- [x] 오래된 fixture가 새 필드 없이 통과하지 않도록 모든 관련 fixture를 갱신한다.
- [x] focused 및 전체 desktop tests로 회귀를 확인한다.

## 5. Architecture Notes
- [x] 변경은 release evidence contract/mapper 경계와 tests에만 둔다.
- [x] domain/usecase/native command에는 새 의존성을 추가하지 않는다.
- [x] parser 입력과 immutable evidence 출력의 명시적 경계를 유지한다.

## 6. Configuration Rules
- [x] 외부 설정과 환경 변수는 사용하지 않는다.
- [x] restart 필수 marker 집합은 contract 내부 immutable 기준이다.

## 7. Logging Requirements
### Product Log
- [x] 변경하지 않는다.
### Field Debug Log
- [x] 변경하지 않는다.
### Development Log
- [x] 테스트 assertion만 사용하고 raw stdout을 제품 로그에 기록하지 않는다.

## 8. State Machine Requirements
- [x] restart는 attachment와 Canvas 검증이 모두 완료돼야 `RestartPassed`가 된다.
- [x] 어느 하나라도 누락/false이면 성공 evidence를 만들지 않는다.

## 9. TDD Plan
- [x] Canvas restart marker 누락과 false를 거부하는 failing tests를 먼저 추가한다.
- [x] result/evidence/mapper가 새 값을 보존하는 assertion을 추가한다.
- [x] 최소 contract 변경 후 fixture를 갱신하고 전체 tests를 실행한다.

## 10. Implementation Checklist
- [x] parser tests를 RED로 확인했다. 최초 실행은 3/5 통과, 새 assertion 2건 실패였다.
- [x] restart result와 packaged evidence 타입을 확장했다.
- [x] parser와 mapper를 최소 수정했다.
- [x] 모든 stale fixture를 새 계약에 맞췄다.
- [x] focused tests와 전체 desktop tests를 실행했다.

## 11. Validation Checklist
- [x] 두 readback marker가 모두 true일 때만 Passed다.
- [x] release record에 두 boolean이 있고 stdout/path/ID는 없다.
- [x] source/app/profile fingerprint guard가 유지된다.
- [x] 설정, 로그, 상태 정책에 새 위반이 없다.

## 12. Completion Report
- [x] `packaged_smoke_evidence_contract.ts`, `release_evidence_mapper.ts`와 관련 contract/harness fixtures를 변경했다.
- [x] focused evidence tests 16/16, desktop 전체 tests 578/578가 통과했다.
- [x] actual restart stdout 형식은 `RestartPassed`, attachment true, Canvas true로 parsing됐다.
- [x] 제품 runtime, native command, 설정과 로그는 변경하지 않았다.

## 13. Next Task Decision Hook
- [x] 현재 source/app fingerprint와 clean initial/restart package receipt가 아직 없음을 확인했다.
- [x] Task062를 exact build identity와 actual package receipt 생성 작업으로 선택한다.

## 14. Stop Conditions
- [x] native restart stdout이 Canvas marker를 제공한다.
- [x] 현재 package를 재실행할 수 있다.
- [x] 사용자 결정이 필요한 product scope 변경이 없다.
