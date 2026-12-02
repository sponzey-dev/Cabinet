# Task 053. 검증된 build identity 기반 evidence metadata

## 1. Task Purpose
- [x] release evidence metadata가 수동 source/app fingerprint 조합이 아니라 검증된 desktop build identity에서만 생성되게 한다.
- [x] 서로 다른 build의 source와 app fingerprint를 mapper에 전달하는 경로를 fail-closed로 차단한다.
- [x] combined identity fingerprint와 build 규모를 path-free metadata로 보존한다.

## 2. Current Context
- [x] Task 052에서 source/app/combined fingerprint를 가진 immutable desktop build identity를 구현했다.
- [x] 현재 `ReleaseEvidenceMetadata`는 일반 interface라 호출자가 source/app fingerprint를 임의로 조합할 수 있다.
- [x] release evidence mapper 사용처는 현재 focused evidence tests에 한정된다.

## 3. Scope
### Included
- [x] build identity를 재검증해 metadata 값 객체를 생성하는 factory를 구현한다.
- [x] package, visual, query mapper가 factory가 만든 metadata만 허용하게 한다.
- [x] forged metadata와 변조된 combined identity를 stable error code로 거부하는 테스트를 추가한다.
### Excluded
- [x] evidence 파일 저장과 전체 requirement 매핑은 포함하지 않는다.
- [x] product runtime UI, command와 durable data를 변경하지 않는다.
- [x] filesystem, environment와 clock을 metadata factory에서 직접 읽지 않는다.

## 4. Functional Units
### Functional Unit 1. Metadata factory
- [x] 입력은 desktop build identity, journey/harness/fixture 이름, 명시적 ISO timestamp와 hash 함수다.
- [x] desktop build identity를 재계산해 combined fingerprint 일치를 검증한다.
- [x] 출력은 source/app/combined fingerprint, count와 safe 실행 식별자만 가진 immutable 값 객체다.

### Functional Unit 2. Mapper enforcement
- [x] 모든 release mapper는 검증된 metadata instance가 아니면 거부한다.
- [x] evidence와 metadata source/app fingerprint가 다르면 기존 mismatch 오류를 유지한다.
- [x] requirement record에는 계획 계약에 있는 필드만 명시적으로 전달하고 combined identity 내부 필드는 누출하지 않는다.

## 5. Architecture Notes
- [x] metadata factory와 mapper는 release adapter 경계에 유지한다.
- [x] hash, timestamp와 build identity는 명시적 인자로 전달한다.
- [x] 전역 registry, singleton, environment 재조회와 filesystem 접근을 추가하지 않는다.

## 6. Configuration Rules
- [x] 설정 파일과 환경 변수를 추가하지 않는다.
- [x] 실행 시작에 생성한 identity와 timestamp를 immutable 인자로 사용한다.

## 7. Logging Requirements
- [x] Product/Field Debug Log 변경은 없다.
- [x] Development 오류는 stable code만 사용하고 fingerprint 원문을 오류 문자열에 복제하지 않는다.

## 8. State Machine Requirements
- [x] 순수 metadata 생성과 검증으로 상태머신 대상이 아니다.

## 9. TDD Plan
- [x] factory export 부재 RED를 먼저 확인한다.
- [x] 정상 생성, tampered identity, forged metadata와 mapper mismatch를 테스트한다.
- [x] 최소 구현 뒤 기존 requirement/package/visual/query evidence tests를 통과시킨다.

## 10. Implementation Checklist
- [x] metadata factory focused test를 먼저 작성한다.
- [x] `ReleaseEvidenceMetadata` 값 객체와 factory를 구현한다.
- [x] mapper 입력 검증과 explicit record field mapping을 적용한다.
- [x] 기존 mapper tests를 factory 사용으로 갱신한다.
- [x] focused tests와 desktop asset build를 실행한다.

## 11. Validation Checklist
- [x] forged plain metadata는 mapper에서 통과하지 않는다.
- [x] tampered combined build identity는 metadata를 만들지 못한다.
- [x] 정상 metadata로 package/visual/query evidence record를 생성할 수 있다.
- [x] record schema에 unexpected combined identity field가 추가되지 않는다.

## 12. Completion Report
- [x] factory export가 없는 상태에서 named export `SyntaxError` RED를 먼저 확인했다.
- [x] `ReleaseEvidenceMetadata` immutable 값 객체, build identity 재검증 factory와 mapper instance guard를 구현했다.
- [x] record 생성은 metadata spread를 제거하고 계획의 evidence 필드만 명시적으로 전달한다.
- [x] forged plain metadata, tampered identity와 build-only field 비누출 테스트를 추가했다.
- [x] 통합 실행 중 발견한 shared `dist` 병렬 rebuild 경쟁을 제거하고 실제 build 검증을 단일 integration test에 유지했다.
- [x] evidence/build focused 테스트 35개 통과, 실패 0개와 desktop asset build 성공을 확인했다.
- [x] 다음 gap은 실제 packaged smoke 결과를 이 metadata 및 receipt 계약에 연결하는 release harness다.

## 13. Next Task Decision Hook
- [x] 실제 package harness 연결 Task 054가 필요하다고 판단했다.
- [x] plan 목표가 남으므로 Task 054를 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] mapper의 외부 사용처가 일반 JSON metadata interface를 반드시 요구한다.
- [ ] build identity 재검증에 필요한 hash 경계를 명시적으로 전달할 수 없다.
