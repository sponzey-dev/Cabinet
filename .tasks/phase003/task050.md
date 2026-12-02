# Task 050. 현재 fingerprint 기반 release evidence receipt 조립

## 1. Task Purpose
- [x] focused package, visual, query evidence를 하나의 현재 실행 receipt로 결합한다.
- [x] `.tasks/plan.md` Phase 8의 missing/stale/duplicate/contradictory fail-closed 판정을 실행 가능한 계약으로 만든다.
- [x] 완료 후 근거가 실제로 존재하는 요구사항만 Passed로 계산하고 전체 139개를 추정으로 채우지 않는다.

## 2. Current Context
- [x] Task 048에서 139개 요구사항 catalog, safe evidence record와 aggregate 계약을 구현했다.
- [x] Task 049에서 현재 visible action과 connected contract의 양방향 coverage를 완료했다.
- [x] package, visual, query mapper는 존재하지만 여러 focused evidence batch를 현재 source/app identity에 묶는 최종 receipt가 없다.
- [x] 과거 evidence나 exit code 0만으로 완료를 선언하지 않는 것이 현재 제약이다.

## 3. Scope
### Included
- [x] 명시적 current source/app fingerprint와 expected requirement 집합을 받는 receipt 조립기를 구현한다.
- [x] 이름이 있는 focused evidence batch를 병합하고 aggregate 실패 수치를 보존한다.
- [x] receipt 상태를 release process exit code로 변환하는 fail-closed 함수를 구현한다.
### Excluded
- [x] 모든 139개 요구사항을 임의의 package 결과 하나에 매핑하지 않는다.
- [x] screenshot 파일 경로, 문서 내용, 사용자 데이터와 원본 파일명을 receipt에 넣지 않는다.
- [x] upgraded profile 실행과 접근성 자동화는 후속 태스크로 넘긴다.

## 4. Functional Units
### Functional Unit 1. Evidence batch validation
- [x] 입력은 stable batch name과 하나 이상의 validated evidence record를 가진다.
- [x] 빈 batch, 중복 batch name과 예상하지 않은 record 필드는 stable error code로 거부한다.
- [x] batch 순서와 무관하게 요구사항 ID 기준의 결정적인 record 순서를 출력한다.

### Functional Unit 2. Current receipt aggregation
- [x] 입력은 expected requirement ID, current source fingerprint, current app fingerprint와 focused batches다.
- [x] 출력은 fingerprint, batch/record 수와 missing/stale/duplicate/failed/blocked/contradictory 수치를 가진 immutable receipt다.
- [x] 모든 expected requirement에 정확히 하나의 current Passed record가 있을 때만 Passed를 반환한다.

### Functional Unit 3. Release exit decision
- [x] Passed receipt는 exit code 0, 그 외 상태는 non-zero를 반환한다.
- [x] 누락이나 stale evidence가 있어도 최신 성공을 추론하거나 덮어쓰지 않는다.
- [x] 동일 입력은 동일 판정과 동일 record 순서를 반환한다.

## 5. Architecture Notes
- [x] receipt 조립은 release/test adapter 경계에 두고 React, Tauri command와 filesystem을 import하지 않는다.
- [x] 기존 requirement evidence domain-like contract에만 의존한다.
- [x] 파일 읽기, clock과 hash 계산은 호출 경계 책임으로 남기고 함수 입력으로 전달한다.
- [x] 환경 변수, 전역 registry, singleton을 사용하지 않는다.

## 6. Configuration Rules
- [x] 외부 설정 파일과 환경 변수를 추가하지 않는다.
- [x] current fingerprint와 expected catalog는 명시적 함수 인자로 전달한다.
- [x] 실행 중 fingerprint 또는 expected requirement 집합을 변경하지 않는다.

## 7. Logging Requirements
### Product Log
- [x] runtime product 동작을 변경하지 않으므로 추가하지 않는다.
### Field Debug Log
- [x] 현장 디버그 활성화가 필요한 변경이 아니다.
### Development Log
- [x] 테스트 실패에는 stable error code, requirement count와 batch name만 사용한다.
- [x] 절대 경로, 문서/첨부 원문과 내부 사용자 데이터를 기록하지 않는다.

## 8. State Machine Requirements
- [x] runtime 상태머신이 필요한 절차가 아니다.
- [x] receipt 판정은 입력 records에 대한 순수하고 결정적인 전이로 구현한다.

## 9. TDD Plan
- [x] 조립기 module이 없는 상태에서 focused test RED를 먼저 확인한다.
- [x] 정상 subset, missing, stale, duplicate batch와 failed receipt를 테스트한다.
- [x] 최소 구현 후 기존 evidence mapper/aggregate tests를 함께 통과시킨다.
- [x] desktop asset build로 TypeScript 조립 경계를 검증한다.

## 10. Implementation Checklist
- [x] `release_evidence_receipt.ts` 계약을 추가한다.
- [x] `release_evidence_receipt_tests.ts`를 먼저 작성한다.
- [x] batch validation, deterministic merge와 aggregate 연결을 구현한다.
- [x] release exit code 판정을 구현한다.
- [x] focused evidence tests와 desktop build를 실행한다.

## 11. Validation Checklist
- [x] 현재 fingerprint의 정확한 단일 Passed coverage만 release Passed가 된다.
- [x] missing, stale, duplicate, failed, blocked와 contradictory가 숨겨지지 않는다.
- [x] batch 입력 순서가 receipt record 순서와 판정을 바꾸지 않는다.
- [x] receipt에 artifact path나 사용자 원문을 담는 필드가 없다.
- [x] 기존 action, package, visual, query evidence 계약이 회귀하지 않는다.

## 12. Completion Report
- [x] `release_evidence_receipt.ts`가 없는 상태에서 `ERR_MODULE_NOT_FOUND` RED를 확인했다.
- [x] named batch 검증, 결정적 record 병합, 기존 aggregate 연결과 fail-closed exit code를 최소 구현했다.
- [x] `release_evidence_receipt_tests.ts`를 추가해 정상 subset, missing/stale/duplicate, failed/blocked/contradictory와 입력 순서 독립성을 검증했다.
- [x] evidence 관련 focused 명령에서 24개 테스트 통과, 실패 0개를 확인했다.
- [x] `node scripts/build_desktop_assets.mjs`가 성공해 desktop 자산 조립 회귀가 없음을 확인했다.
- [x] 남은 Phase 8 gap은 현재 build artifact에서 app fingerprint를 생성하고 source fingerprint와 같은 실행 단위로 동결하는 경계다.

## 13. Next Task Decision Hook
- [x] receipt 조립 완료 뒤 current build fingerprint 생성 경계를 접근성 gate보다 먼저 수행하기로 결정했다.
- [x] 계획 목표가 남으므로 Task 051을 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] current app artifact를 식별할 안정적 입력을 코드베이스에서 정의할 수 없다.
- [ ] evidence가 어떤 requirement를 증명하는지 사용자 결정 없이는 안전하게 매핑할 수 없다.
