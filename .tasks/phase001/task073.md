# Task 073. Restore target asset preflight and write blocking

## 1. Task Purpose
- [x] Known attachment snapshot의 실제 object availability를 복원 전에 검증한다.
- [x] `.tasks/plan.md` Phase 4의 `BlockedMissingAsset`와 no-write guard를 구현한다.
- [x] 완료 후 missing asset이 있는 preview/apply는 typed 결과를 반환하고 revision/pointer/projection을 변경하지 않아야 한다.

## 2. Current Context
- [x] Task 070은 diff에 포함된 첨부 변화의 availability를 표시한다.
- [x] Task 072는 authoritative restore commit과 attachment projection을 연결했다.
- [x] unchanged target attachment 또는 target 전체 집합의 missing object는 아직 apply 전에 검증하지 않는다.
- [x] batch availability port와 local content-addressed resolver가 존재한다.

## 3. Scope
### Included
- [x] target attachment snapshot 전체를 검사하는 restore preflight usecase를 정의한다.
- [x] Known은 Available/Missing을 구분하고 LegacyUnknown은 현재 association 보존 정책으로 통과시킨다.
- [x] local restore runtime과 native preview/apply에 preflight를 연결해 missing 시 write를 차단한다.
### Excluded
- [x] missing asset 복구 도구와 파일 재연결 UI는 후속 태스크로 넘긴다.
- [x] restore dialog의 시각적 경고와 action은 후속 UI 태스크로 넘긴다.
- [x] Field Debug Log 활성화 기능은 추가하지 않는다.

## 4. Functional Units
### Functional Unit 1
- [x] 입력은 workspace와 target snapshot이며 출력은 Available/LegacyPreserved/BlockedMissingAssets다.
- [x] resolver 응답 누락, 중복, 알 수 없는 asset은 CorruptedData로 거부한다.
- [x] missing 출력은 사용자 label만 presenter가 사용할 수 있게 보존하고 raw path를 포함하지 않는다.
### Functional Unit 2
- [x] local apply는 preflight 성공 전 fingerprint, metadata, journal, prepared revision을 만들지 않는다.
- [x] missing error는 `MissingDependency` 계열 typed error로 native에 전달한다.
- [x] LegacyUnknown 복원은 기존 association을 제거하지 않는다.
### Functional Unit 3
- [x] native preview는 missing label summary와 canRestore=false를 반환한다.
- [x] apply는 preview를 우회해도 같은 preflight를 다시 수행한다.
- [x] stale guard와 missing guard 모두 no-write 원칙을 유지한다.

## 5. Architecture Notes
- [x] availability 판단은 usecase가 port를 통해 수행한다.
- [x] filesystem object 확인은 LocalAssetAvailabilityResolver에만 둔다.
- [x] native/UI는 availability 규칙을 재구현하지 않는다.
- [x] restore commit usecase와 preflight usecase를 분리해 독립 테스트 가능하게 유지한다.

## 6. Configuration Rules
- [x] 새 환경 변수나 설정 파일을 추가하지 않는다.
- [x] local object root는 app bootstrap에서 전달된 app data root로 생성한다.
- [x] runtime 중 경로나 policy를 변경하지 않는다.

## 7. Logging Requirements
### Product Log
- [x] blocked 결과는 stable error code로 전달하고 Product Log에 원문을 기록하지 않는다.
- [x] 파일명, label, path, asset bytes를 Product Log에 기록하지 않는다.
### Field Debug Log
- [x] 추가하지 않는다.
### Development Log
- [x] resolver call과 no-write는 fake assertion으로 검증한다.

## 8. State Machine Requirements
- [x] preview는 typed `BlockedMissingAssets` 결과를 `canRestore=false`로 표시한다.
- [x] apply는 preflight 실패 시 journal Claimed로도 전이하지 않는다.
- [x] boolean flag 대신 typed preflight outcome/error를 사용한다.

## 9. TDD Plan
- [x] Known available/missing, LegacyUnknown, malformed resolver 응답 RED 테스트를 먼저 작성한다.
- [x] local missing apply가 history/pointer/association을 변경하지 않는 RED 테스트를 작성한다.
- [x] native preview canRestore=false와 apply stable failure RED 테스트를 작성한다.
- [x] existing available restore 및 stale guard 회귀를 실행한다.

## 10. Implementation Checklist
- [x] core preflight 테스트와 최소 usecase를 구현한다.
- [x] local restore runtime에 preflight dependency를 조립한다.
- [x] native preview DTO에 missing summary를 추가한다.
- [x] native apply error mapping을 추가한다.
- [x] Rust/Node/build/diff 검증을 실행한다.

## 11. Validation Checklist
- [x] missing target asset에서 revision/history/pointer/projection write가 0건이다.
- [x] available target restore는 기존 동작을 유지한다.
- [x] LegacyUnknown이 빈 Known으로 변환되지 않는다.
- [x] malformed resolver 응답이 corrupted data로 처리된다.
- [x] user-facing 결과에 raw path와 내부 storage identity가 없다.
- [x] 외부 I/O가 adapter 경계를 벗어나지 않는다.

## 12. Completion Report
- [x] 변경 파일: restore preflight usecase/tests, local restore runtime/tests, native authoring runtime/tests, client restore preview 계약/transport/tests.
- [x] 검증 결과: usecase 6, adapter 3, native 14, Node 15 테스트가 모두 통과했다.
- [x] preview는 대상 전체 attachment snapshot을 검사하고 apply는 같은 preflight를 재실행한다.
- [x] 후속 범위는 복원 recovery state, conflict refresh, missing asset 사용자 안내와 재연결 UI다.

## 13. Next Task Decision Hook
- [x] `.tasks/plan.md` Phase 4 완료 여부를 확인했다. recovery orchestration과 UI 상태가 남아 있다.
- [x] projection recovery orchestration과 restore UI state를 다음 태스크 범위로 선택했다.
- [x] 다음 태스크를 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] target snapshot 전체 attachment를 읽을 수 없다.
- [ ] availability resolver를 local runtime에 주입할 수 없다.
- [ ] no-write를 테스트로 증명할 수 없다.
- [ ] AGENTS와 충돌한다.
