# Task 051. 현재 desktop build artifact fingerprint 계약

## 1. Task Purpose
- [x] 실제 desktop 배포 자산의 내용으로 current app fingerprint를 생성한다.
- [x] `.tasks/plan.md` Phase 8 evidence가 임의 hash나 오래된 build identity를 사용하지 못하게 한다.
- [x] 필수 artifact 누락, 예상 밖 artifact와 내용 변조를 결정적으로 검출한다.

## 2. Current Context
- [x] Task 050에서 current source/app fingerprint를 요구하는 release receipt 조립을 완료했다.
- [x] desktop build는 `index.html`, `styles.css`, `app.bundle.js`를 `apps/desktop/dist`에 생성한다.
- [x] app fingerprint 형식 검증은 있으나 실제 artifact 집합에서 fingerprint를 만드는 공통 계약은 없다.
- [x] filesystem과 crypto 접근은 test/release adapter에만 두어야 한다.

## 3. Scope
### Included
- [x] relative artifact path, SHA-256 digest와 byte length를 입력받는 순수 fingerprint 계약을 구현한다.
- [x] expected artifact 집합과 actual artifact 집합의 정확한 일치를 검증한다.
- [x] 현재 desktop dist 세 파일을 읽는 test adapter로 실제 fingerprint를 생성하고 재현성을 검증한다.
### Excluded
- [x] macOS `.app` 전체 bundle과 code signing identity는 이 태스크에서 계산하지 않는다.
- [x] source fingerprint 생성과 evidence 파일 영속화는 후속 태스크로 넘긴다.
- [x] runtime application에 Node.js 또는 filesystem 의존성을 추가하지 않는다.

## 4. Functional Units
### Functional Unit 1. Artifact manifest validation
- [x] 경로는 repository/build-relative 안전 경로만 허용한다.
- [x] digest는 64자리 lowercase SHA-256, byte length는 양의 정수만 허용한다.
- [x] expected/actual의 빈 집합, 중복, 누락과 초과를 stable error code로 거부한다.

### Functional Unit 2. Deterministic app fingerprint
- [x] artifact를 경로순으로 정렬하고 path, byte length와 digest를 길이 framing해 최종 hash 입력을 만든다.
- [x] 입력 순서가 달라도 같은 fingerprint를 반환한다.
- [x] 한 artifact의 bytes, digest 또는 path가 바뀌면 fingerprint가 바뀐다.

### Functional Unit 3. Current dist verification
- [x] desktop asset build 후 세 artifact의 bytes를 adapter에서 읽고 SHA-256을 계산한다.
- [x] 반복 계산에서 fingerprint, artifact count와 total bytes가 동일함을 확인한다.
- [x] receipt에는 절대 경로나 파일 내용을 포함하지 않는다.

## 5. Architecture Notes
- [x] 순수 계약은 filesystem, Node crypto, React와 Tauri를 import하지 않는다.
- [x] 실제 파일 읽기와 SHA-256 계산은 test/release adapter에 유지한다.
- [x] runtime domain/usecase와 제품 UI는 변경하지 않는다.

## 6. Configuration Rules
- [x] 환경 변수와 외부 설정 파일을 추가하지 않는다.
- [x] expected artifact 경로는 호출 시 immutable 인자로 전달한다.
- [x] build 실행 중 expected 집합을 동적으로 변경하지 않는다.

## 7. Logging Requirements
- [x] Product Log와 Field Debug Log 변경은 없다.
- [x] Development test 출력에는 relative path, count, bytes와 digest만 허용한다.
- [x] 절대 경로와 artifact 원문은 evidence record에 남기지 않는다.

## 8. State Machine Requirements
- [x] 상태머신 대상이 아닌 결정적 순수 계산이다.

## 9. TDD Plan
- [x] 구현 module 부재 RED를 먼저 확인한다.
- [x] 정상, 순서 독립, 변조, 누락, 초과, 중복과 unsafe path 테스트를 작성한다.
- [x] 최소 구현 후 현재 dist 실제 계산 테스트와 evidence tests를 통과시킨다.
- [x] desktop asset build를 다시 실행한다.

## 10. Implementation Checklist
- [x] `app_artifact_fingerprint_contract.ts`와 focused test를 추가한다.
- [x] expected/actual manifest validation을 구현한다.
- [x] 결정적 framing과 hash callback 경계를 구현한다.
- [x] 현재 dist adapter 검증을 작성한다.
- [x] focused tests와 desktop build를 실행한다.

## 11. Validation Checklist
- [x] 실제 desktop dist 세 파일에서 64자리 current app fingerprint가 생성된다.
- [x] artifact 누락/초과/중복/변조가 통과하지 않는다.
- [x] fingerprint 결과에 절대 경로, timestamp와 파일 원문이 없다.
- [x] runtime 제품 의존성과 외부 설정이 증가하지 않는다.

## 12. Completion Report
- [x] 계약 module 부재로 focused test가 `ERR_MODULE_NOT_FOUND`가 되는 RED를 먼저 확인했다.
- [x] `app_artifact_fingerprint_contract.ts`와 실제 dist를 읽는 focused test adapter를 추가했다.
- [x] desktop build 성공 후 app/evidence focused 테스트 14개 통과, 실패 0개를 확인했다.
- [x] 현재 dist 결과는 fingerprint `aa1efce7fa7bb284af6e9d8979fbd48dd7260db30cd752f4f5dbcfa20951b66b`, artifact 3개, 총 3,259,348 bytes다.
- [x] 결과 객체에는 `digest`, `artifactCount`, `totalBytes`만 있으며 절대 경로, timestamp와 원문은 없다.
- [x] 다음 gap은 실제 build 입력 source manifest와 이 app artifact fingerprint를 하나의 immutable build identity로 결합하는 것이다.

## 13. Next Task Decision Hook
- [x] current source manifest와 app artifact fingerprint를 하나의 build identity로 동결하는 Task 052가 필요하다고 판단했다.
- [x] plan 목표가 남으므로 Task 052를 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] build output이 비결정적 timestamp나 machine path를 포함해 동일 source 재빌드가 항상 달라진다.
- [ ] 필수 dist artifact 집합을 현재 build 계약에서 확정할 수 없다.
