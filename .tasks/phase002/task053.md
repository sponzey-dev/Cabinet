# Task 053. 기존 문서 첨부 baseline 복구

## 1. Task Purpose
- [x] 실제 macOS 파일 선택 gate에서 확인된 첨부 연결 실패를 재현한다.
- [x] legacy attachment snapshot 문서에서도 기존 첨부를 보존하며 새 첨부 version을 생성한다.
- [x] 새 패키지에서 실제 파일 선택과 재시작 readback을 다시 검증한다.

## 2. Current Context
- [x] 파일 선택, staging, object publish, metadata persist는 성공했다.
- [x] durable operation이 `link_failed`로 종료됨을 확인했다.
- [x] 대상 current version에 attachment sidecar가 없어 `legacy_baseline_required`가 발생함을 확인했다.
- [x] 자동 smoke는 새 attachment-aware 문서만 사용해 기존 문서 호환성 결함을 검출하지 못했다.

## 3. Scope
### Included
- [x] current association projection에서 legacy baseline을 명시적으로 복원한다.
- [x] 과거 snapshot을 수정하지 않고 새 version에 baseline과 새 첨부를 기록한다.
- [x] 빈 baseline, 기존 첨부 baseline, stale current, restart readback을 테스트한다.
### Excluded
- [x] 과거 version snapshot에 attachment sidecar를 소급 기록하지 않는다.
- [x] 파일명, 원본 경로, 문서 본문을 로그에 추가하지 않는다.
- [x] 서버, 협업, 타 OS 범위를 추가하지 않는다.

## 4. Functional Units
### Functional Unit 1
- [x] legacy current snapshot이면 durable association projection을 baseline으로 읽는다.
- [x] projection 읽기 실패는 안정적인 storage/recovery 오류로 종료한다.
### Functional Unit 2
- [x] baseline과 새 asset reference를 합쳐 revision-guarded 새 version을 append한다.
- [x] 기존 첨부와 본문, current guard, history를 보존한다.
### Functional Unit 3
- [x] 실제 파일 picker와 같은 import boundary를 사용하는 패키지를 다시 빌드하고 fixture 기반 첨부 UI readback을 검증한다.
- [x] 재시작 후 같은 첨부가 current projection과 조회 경로에 남는지 확인한다.

## 5. Architecture Notes
- [x] domain transition은 명시적으로 전달된 baseline만 사용한다.
- [x] usecase 입력이 baseline을 소유하고 adapter가 durable projection에서 조립한다.
- [x] filesystem 접근은 adapter에만 유지하고 usecase/domain에 추가하지 않는다.
- [x] 의존 방향은 desktop boundary -> adapter -> usecase -> domain을 유지한다.

## 6. Configuration Rules
- [x] 새 환경 변수나 외부 설정 파일을 추가하지 않는다.
- [x] app data root와 body policy는 bootstrap에서 한 번 조립된 기존 값만 사용한다.
- [x] 런타임 설정 재조회나 변경을 추가하지 않는다.

## 7. Logging Requirements
### Product Log
- [x] 기존 stable asset import error event만 사용하고 원문 데이터는 기록하지 않는다.
### Field Debug Log
- [x] 새 Field Debug Log는 추가하지 않는다.
### Development Log
- [x] 테스트 assertion으로 검증하며 프로덕션 개발 로그를 추가하지 않는다.

## 8. State Machine Requirements
- [x] 기존 `Linking -> LinkFailed` 실패를 재현했다.
- [x] baseline 복구 성공 시 기존 `Linking -> Completed` 전이를 사용한다.
- [x] stale guard와 projection failure가 version/association 부분 성공을 남기지 않는지 검증한다.

## 9. TDD Plan
- [x] legacy 빈 baseline 첨부 성공 테스트를 먼저 실패시킨다.
- [x] legacy 기존 association 보존 테스트를 먼저 실패시킨다.
- [x] 최소 baseline 전달 구현 후 focused test를 통과시킨다.
- [x] import runtime과 패키지 회귀를 실행한다.

## 10. Implementation Checklist
- [x] 실패 테스트를 작성하고 기대 오류를 관찰한다.
- [x] 유스케이스 입력에 명시적 legacy baseline을 추가한다.
- [x] 로컬 adapter에서 durable association을 baseline으로 조립한다.
- [x] focused Rust/desktop/package 테스트를 실행한다.
- [x] 새 macOS bundle을 실행해 수동 재검증 가능한 상태로 만든다.

## 11. Validation Checklist
- [x] legacy current의 과거 snapshot bytes가 변경되지 않는다.
- [x] 새 version만 append되고 current pointer가 새 version을 가리킨다.
- [x] 기존 첨부와 새 첨부가 모두 유지된다.
- [x] stale current는 어떤 write도 수행하지 않는다.
- [x] 파일 선택 실패와 association 실패가 구분된다.
- [x] Product/Field/Development 로그 정책을 위반하지 않는다.

## 12. Completion Report
- [x] 변경 파일: attachment mutation usecase/runtime, runtime tests, desktop import integration test.
- [x] 실패 증거: legacy focused test 2개가 구현 전 `LegacyBaselineRequired`로 실패했다.
- [x] 통과 증거: usecase 7/7, local runtime 9/9, desktop import runtime 8/8, desktop 400/400.
- [x] 패키지 증거: sample 200, p95 33ms, error 0, action 112, durable readback 40.
- [x] 남은 gate: 새 번들의 실제 macOS dialog 첨부와 앱 재시작 readback.

## 13. Next Task Decision Hook
- [x] 실제 dialog 첨부와 재시작 readback이 통과해 plan 완료 조건을 충족했다.
- [x] 독립 startup migration 결함을 Task 054로 분리하고 완료했다.

## 14. Stop Conditions
- [ ] 기존 association을 신뢰할 수 없어 사용자 결정이 필요하면 중지한다.
- [ ] 과거 snapshot 수정 없이는 복구할 수 없으면 중지한다.
- [ ] 새 패키지의 실제 macOS dialog 확인이 필요해지면 수동 gate에서 보고한다.
