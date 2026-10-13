# Task 064. 139개 요구사항과 current 검증 근거의 양방향 감사

## 1. Task Purpose
- [x] `plan.md`의 139개 requirement를 현재 실행 가능한 test/journey 근거와 연결한다.
- [x] 이름만 존재하거나 generic package 결과로 과도하게 Passed 처리되는 요구사항을 검출한다.
- [x] 실제 미검증 requirement를 다음 구현 태스크의 입력으로 확정한다.

## 2. Current Context
- [x] Task063에서 clean/upgraded package 핵심 흐름과 current identity를 검증했다.
- [x] desktop TypeScript test가 requirement와 기계적으로 연결되지 않은 공백을 확인했다.
- [x] generic release mapper가 전달받은 임의 ID를 검증 의미와 무관하게 매핑할 수 있는 위험을 분리했다.

## 3. Scope
### Included
- [x] requirement별 evidence class와 구체적 test/journey name을 가진 정적 catalog를 정의했다.
- [x] 139개 정확한 coverage, 중복, unknown test와 aggregate over-mapping을 fail-closed 검증한다.
- [x] 현재 TypeScript/Rust test inventory와 대조해 verified/missing/stale 집계를 산출한다.

### Excluded
- [x] 누락된 제품 기능을 이번 태스크에서 한꺼번에 구현하지 않는다.
- [x] test 이름만으로 Passed release receipt를 생성하지 않는다.
- [x] SaaS, 협업과 유예 플랫폼 요구사항을 추가하지 않는다.

## 4. Functional Units
### Functional Unit 1. Evidence mapping contract
- [x] 입력은 requirement ID, evidence class, repository-relative test source와 exact test/journey name이다.
- [x] 출력은 immutable audit result 또는 stable validation error다.
- [x] duplicate/unknown/unsafe/stale claim을 구분한다.

### Functional Unit 2. Current inventory audit
- [x] TypeScript exact test names와 Rust `#[test] fn` 이름을 current source에서 대조한다.
- [x] 존재하지 않는 test와 requirement 누락을 별도 count/ID로 분류한다.
- [x] aggregate package evidence는 직접 허용한 7개 requirement에만 사용한다.

### Functional Unit 3. Gap report
- [x] 최초 GREEN 전 audit에서 stale 15개를 검출했다.
- [x] 실제 current test 이름과 Rust diff test를 교정한 뒤 verified 139, missing 0, stale 0을 확인했다.
- [x] 다음 태스크는 실제 process 결과와 fingerprint를 결합하는 final receipt로 결정했다.

## 5. Architecture Notes
- [x] evidence catalog/validator를 product domain/usecase와 분리된 release verification 경계에 뒀다.
- [x] filesystem inventory 읽기는 test adapter에만 있고 contract는 순수 입력으로 검증한다.
- [x] 기존 release receipt의 fingerprint/duplicate fail-closed 의미를 변경하지 않았다.

## 6. Configuration Rules
- [x] 새 환경 변수나 외부 설정 파일을 만들지 않았다.
- [x] repository root와 inventory는 test 시작 시 명시적으로 한 번 전달했다.
- [x] runtime 중간 설정 변경을 사용하지 않았다.

## 7. Logging Requirements
### Product Log
- [x] 제품 로그를 변경하지 않았다.
### Field Debug Log
- [x] 사용하지 않았다.
### Development Log
- [x] audit 결과는 count, requirement ID와 stable code만 가진다.

## 8. State Machine Requirements
- [x] 제품 상태머신은 필요하지 않다.
- [x] audit 결과를 `Passed`와 `GapsFound`로 명시하고 invalid input은 stable error로 종료한다.

## 9. TDD Plan
- [x] missing module RED를 먼저 확인했다.
- [x] duplicate, unknown, stale test와 aggregate over-mapping test를 작성했다.
- [x] 139개 exact coverage test를 작성하고 실제 stale 15개를 교정했다.
- [x] focused와 전체 TypeScript test를 실행했다.

## 10. Implementation Checklist
- [x] `requirement_evidence_mapping_contract.ts`를 구현했다.
- [x] `current_requirement_evidence_catalog.ts`를 구현했다.
- [x] current TypeScript/Rust inventory audit test를 추가했다.
- [x] focused 3/3와 전체 TypeScript 583/583을 통과했다.

## 11. Validation Checklist
- [x] 모든 catalog requirement가 Phase016 catalog에 존재한다.
- [x] 같은 requirement duplicate claim은 거부된다.
- [x] mapping의 exact test/journey가 current source에 존재한다.
- [x] missing/stale requirement를 Passed로 추론하지 않는다.
- [x] audit 결과에 사용자 데이터나 절대 path가 없다.

## 12. Completion Report
- [x] RED는 missing contract module로 실패했다.
- [x] 첫 current audit는 verified 124, stale 15로 fail-closed 동작했다.
- [x] GREEN audit는 requirement 139, verified 139, missing 0, stale 0이다.
- [x] full TypeScript 결과는 583 passed, 0 failed다.
- [x] 실제 실행 결과에 묶인 final current receipt와 Rust workspace gate는 Task065로 넘긴다.

## 13. Next Task Decision Hook
- [x] 139개 direct mapping은 완료됐지만 final process-bound receipt가 없어 plan은 미완료다.
- [x] full current receipt와 Rust workspace all-target gate를 Task065로 선택했다.
- [x] Task065를 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] plan requirement와 코드의 기능 의미가 충돌한다.
- [ ] test inventory를 결정적으로 읽을 수 없다.
- [ ] current source fingerprint를 산출할 수 없다.
