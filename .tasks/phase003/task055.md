# Task 055. Package·Visual·Query current release receipt 통합

## 1. Task Purpose
- [x] package, viewport visual과 query benchmark evidence를 하나의 current build receipt에 결합한다.
- [x] evidence 종류별 명시적 requirement mapping의 누락과 중복을 fail-closed로 판정한다.
- [x] 모든 batch가 동일한 verified build identity를 사용하게 한다.

## 2. Current Context
- [x] Task 054에서 initial/restart package output 단독 receipt를 구현했다.
- [x] visual/query mapper와 viewport/query strict contract는 이미 존재한다.
- [x] 세 evidence 종류를 같은 expected requirement 집합으로 aggregate하는 harness가 없다.

## 3. Scope
### Included
- [x] build identity와 package/visual/query evidence batch를 받는 통합 harness를 구현한다.
- [x] batch별 verified metadata를 생성하고 exact expected requirement receipt를 반환한다.
- [x] missing, duplicate mapping, stale visual/package fingerprint와 failed query process를 검증한다.
### Excluded
- [x] 실제 screenshot 캡처와 package process 실행을 포함하지 않는다.
- [x] 접근성 및 upgraded profile evidence는 후속 태스크로 넘긴다.
- [x] evidence를 파일로 저장하는 새 script를 만들지 않는다.

## 4. Functional Units
### Functional Unit 1. Typed evidence batches
- [x] package와 visual은 각각 requirement IDs, evidence와 stable journey name을 가진다.
- [x] query는 requirement IDs, measurement, process exit code와 stable journey name을 가진다.
- [x] 모든 metadata는 하나의 build identity와 공통 immutable 실행 context에서 생성한다.

### Functional Unit 2. Exact integrated receipt
- [x] mapper 결과를 이름이 다른 batch로 결합한다.
- [x] expected ID마다 정확히 한 record가 있을 때만 Passed를 반환한다.
- [x] 누락/중복/stale/failed query는 status Failed 또는 stable contract error가 된다.

## 5. Architecture Notes
- [x] release adapter 조립만 수행하고 filesystem, process, environment와 UI를 import하지 않는다.
- [x] 기존 mapper 및 receipt 계약을 우회하지 않는다.
- [x] stdout, screenshot path와 query 원문을 결과에 포함하지 않는다.

## 6. Configuration Rules
- [x] 외부 설정을 추가하지 않는다.
- [x] build identity, budget 측정 결과와 timestamp는 명시적 입력으로 전달한다.

## 7. Logging Requirements
- [x] Product/Field Debug Log 변경은 없다.
- [x] Development 오류는 stable code와 count만 사용한다.

## 8. State Machine Requirements
- [x] 기존 evidence state를 조합하는 순수 release 판정이다.

## 9. TDD Plan
- [x] 통합 harness 부재 RED를 먼저 확인한다.
- [x] 정상 exact coverage와 missing/duplicate/stale/query failure를 테스트한다.
- [x] 최소 구현 후 모든 evidence focused tests와 desktop build를 통과시킨다.

## 10. Implementation Checklist
- [x] 통합 harness test와 module을 추가한다.
- [x] visual evidence type을 mapper 경계에서 export한다.
- [x] batch별 verified metadata 및 mapper 조립을 구현한다.
- [x] integrated receipt와 exit 판정을 검증한다.

## 11. Validation Checklist
- [x] 세 evidence 종류가 동일 current source/app fingerprint를 가진다.
- [x] exact coverage만 Passed이며 missing/duplicate가 숨겨지지 않는다.
- [x] query exit 0만으로 Passed를 만들지 않는다.
- [x] 결과에 path, stdout, query 원문이 없다.

## 12. Completion Report
- [x] 통합 harness module 부재 `ERR_MODULE_NOT_FOUND` RED를 먼저 확인했다.
- [x] `current_release_evidence_harness.ts`에서 package, visual, query mapper를 동일 build identity metadata로 조립했다.
- [x] 정상 exact coverage, missing, duplicate, stale visual fingerprint와 query non-zero exit 테스트를 추가했다.
- [x] evidence 통합 focused 테스트 29개 통과, 실패 0개와 desktop asset build 성공을 확인했다.
- [x] receipt는 path, stdout와 query 원문 없이 requirement records와 current fingerprint만 보존한다.
- [x] 다음 Phase 8 gap은 keyboard-only, focus restoration과 accessible name evidence contract다.

## 13. Next Task Decision Hook
- [x] keyboard/accessibility focused evidence contract를 다음 Task 056으로 선택했다.
- [x] plan 목표가 남으므로 Task 056을 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] requirement ID와 evidence 종류의 소유권이 현재 plan과 충돌한다.
- [ ] visual/query evidence가 current build fingerprint를 제공하지 않는다.
