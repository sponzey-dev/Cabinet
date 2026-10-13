# Task 054. Packaged smoke release evidence harness 연결

## 1. Task Purpose
- [x] 실제 initial/restart packaged smoke 결과를 current build identity와 requirement evidence receipt로 연결한다.
- [x] process exit 0, stdout marker, workflow assertions, profile 일치와 current fingerprint를 모두 통과해야 package evidence가 Passed가 되게 한다.
- [x] stdout 원문을 receipt에 보존하지 않는 path-free harness 계약을 만든다.

## 2. Current Context
- [x] packaged smoke output parser와 initial/restart evidence 계약이 존재한다.
- [x] Task 050~053에서 receipt, app/source build identity와 verified metadata를 구현했다.
- [x] 이 계약들을 실제 package run 입력에서 순서대로 호출하는 단일 harness가 없다.

## 3. Scope
### Included
- [x] current build identity, profile fingerprint, initial/restart stdout와 exit code를 입력받는 harness를 구현한다.
- [x] parse -> packaged evidence -> verified metadata -> requirement records -> receipt 순서를 고정한다.
- [x] non-zero exit, profile mismatch와 stale identity가 stable error로 실패하는 테스트를 추가한다.
### Excluded
- [x] 새 shell/smoke script를 만들지 않는다.
- [x] package process 실행과 filesystem profile 생성은 호출 adapter 책임으로 남긴다.
- [x] visual/query/accessibility evidence batch는 후속 태스크로 넘긴다.

## 4. Functional Units
### Functional Unit 1. Packaged run validation
- [x] initial/restart exit code가 각각 0인지 먼저 검증한다.
- [x] stdout는 기존 strict parser로 marker/count/workflow/performance를 검증한다.
- [x] initial/restart profile fingerprint가 같아야 한다.

### Functional Unit 2. Current package receipt
- [x] verified build identity에서 metadata를 생성한다.
- [x] caller가 명시한 requirement ID에만 package evidence를 매핑한다.
- [x] exact coverage aggregate가 Passed일 때만 harness receipt를 Passed로 반환한다.

## 5. Architecture Notes
- [x] harness는 release adapter 계층에서 기존 pure contracts를 조합한다.
- [x] process 실행, filesystem, environment와 clock을 직접 접근하지 않는다.
- [x] stdout, 문서 원문과 절대 profile path를 결과에 저장하지 않는다.

## 6. Configuration Rules
- [x] 환경 변수와 외부 설정 파일을 추가하지 않는다.
- [x] p95 budget, profile fingerprint, timestamp와 build identity를 명시적 입력으로 받는다.

## 7. Logging Requirements
- [x] Product/Field Debug Log 변경은 없다.
- [x] Development 실패는 stable code로만 보고하고 stdout 원문을 복제하지 않는다.

## 8. State Machine Requirements
- [x] packaged app 내부 journey 상태머신은 기존 smoke가 소유한다.
- [x] harness 조립 순서는 parse 이전에 evidence를 만들 수 없는 명시적 단계로 유지한다.

## 9. TDD Plan
- [x] harness module 부재 RED를 먼저 확인한다.
- [x] 정상 initial/restart, non-zero exit, profile mismatch와 requirement coverage를 테스트한다.
- [x] 최소 구현 후 package/evidence/build focused tests를 통과시킨다.

## 10. Implementation Checklist
- [x] `packaged_release_evidence_harness.ts`와 focused test를 추가한다.
- [x] exit/process output 검증과 기존 parser 연결을 구현한다.
- [x] verified metadata, mapper와 receipt 조립을 연결한다.
- [x] 결과 schema가 stdout/path를 포함하지 않는지 검증한다.
- [x] focused tests와 desktop asset build를 실행한다.

## 11. Validation Checklist
- [x] 정상 current package run만 Passed receipt와 exit code 0을 만든다.
- [x] initial/restart 중 하나라도 non-zero면 evidence가 생성되지 않는다.
- [x] profile mismatch와 marker/count/workflow 실패가 통과하지 않는다.
- [x] receipt가 current source/app fingerprint와 exact requirement coverage를 가진다.

## 12. Completion Report
- [x] harness module 부재 `ERR_MODULE_NOT_FOUND` RED를 먼저 확인했다.
- [x] `packaged_release_evidence_harness.ts`에서 process/profile 검증 뒤 strict parse, packaged evidence, metadata, mapper, receipt 순서를 구현했다.
- [x] non-zero initial/restart exit, profile mismatch와 workflow marker 누락을 통과시키지 않는 테스트를 추가했다.
- [x] package/evidence focused 테스트 22개 통과, 실패 0개와 desktop asset build 성공을 확인했다.
- [x] 반환 receipt에는 stdout, profile path와 사용자 원문이 없고 current source/app fingerprint와 exact requirement records만 존재한다.
- [x] 다음 gap은 package, visual, query evidence를 하나의 current build receipt로 결합하는 것이다.

## 13. Next Task Decision Hook
- [x] visual/query batches 통합 Task 055가 필요하다고 판단했다.
- [x] plan 목표가 남으므로 Task 055를 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] current package output이 strict parser 계약과 불일치한다.
- [ ] package requirement ID mapping의 근거를 현재 plan에서 특정할 수 없다.
