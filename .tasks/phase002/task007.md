# Task 007. 첨부 작업 도메인 상태 계약

## 1. Task Purpose

- [x] Phase 1의 첫 작업으로 첨부 선택부터 authoritative readback까지의 상태를 UI boolean과 분리된 순수 도메인 계약으로 정의한다.
- [x] `ATT-003`, `OPS-001`, `LOG-001`의 취소·복구·로그 결정을 결정론적 전이로 만든다.
- [x] 완료 후 정상 전이, primary commit 전후 취소, terminal replay를 외부 I/O 없이 검증할 수 있어야 한다.

## 2. Current Context

- [x] Task 006 완료로 Phase 0 증거 게이트가 충족되었다.
- [x] 기존 `AssetImportState`는 object import와 `Linking`까지만 표현하여 revision 준비, association commit, projection, verification을 구분하지 못한다.
- [x] UI controller는 `Selecting/Importing/Completed/Cancelled/Failed` 집계 상태만 노출한다.
- [x] 기존 object import 계약을 즉시 제거하지 않고 새 attachment operation 계약을 추가해 후속 mapper가 점진적으로 채택하게 한다.

## 3. Scope

### Included

- [x] `Selected`부터 `Completed`까지 명시적인 attachment operation state/event/side-effect 계약을 추가한다.
- [x] primary commit 이전과 이후의 취소 결과를 `Cancelled`와 `RecoveryRequired`로 구분한다.
- [x] terminal event replay는 무쓰기 idempotent 결과를 반환하고 다른 event는 stable invalid-transition error로 거부한다.

### Excluded

- [x] native import worker와 durable journal의 새 계약 채택은 Task 008 이후로 넘긴다.
- [x] per-file UI view model과 화면 변경은 후속 태스크로 넘긴다.
- [x] 파일 validation policy와 scheduler 설정은 변경하지 않는다.

## 4. Functional Units

### Functional Unit 1. 정상 상태 전이

- [x] 입력은 현재 state와 명시적 event다.
- [x] 출력은 next state, side-effect request, product log event, stable error code, retryability다.
- [x] 계획 Section 10.1의 모든 성공 전이가 순서대로 `Completed`에 도달해야 한다.
- [x] 순서가 맞지 않는 event는 `ATTACHMENT_OPERATION_INVALID_TRANSITION`으로 실패해야 한다.

### Functional Unit 2. commit 경계 취소

- [x] pre-commit state의 `CancelRequested`는 staging cleanup 요청과 `Cancelled` 결과를 반환한다.
- [x] `Associating` 이후의 `CancelRequested`는 rollback을 주장하지 않고 verification/repair 요청과 `RecoveryRequired`를 반환한다.
- [x] 취소 결과는 operation identity, path, filename을 로그에 포함하지 않는다.
- [x] commit 경계를 잘못 분류하면 테스트가 실패해야 한다.

### Functional Unit 3. terminal idempotency

- [x] 같은 terminal event replay는 상태와 기록된 결과를 그대로 반환하고 side effect는 `None`이다.
- [x] terminal state에 다른 event를 적용하면 invalid-transition error를 반환한다.
- [x] `Conflict`와 `RecoveryRequired`는 terminal이 아니라 명시적 retry/repair event만 허용한다.
- [x] 잘못된 retry/repair는 stable error로 실패한다.

## 5. Architecture Notes

- [x] 변경 계층은 `cabinet-domain`과 해당 순수 domain test뿐이다.
- [x] Domain은 framework, filesystem, network, clock, logger 구현에 의존하지 않는다.
- [x] transition은 side effect를 실행하지 않고 요청 값만 반환한다.
- [x] usecase/adapter는 후속 task에서 이 계약을 소비하며 의존 방향은 바깥에서 domain으로 향한다.
- [x] 기존 `AssetImportState`는 호환성 유지를 위해 이 task에서 제거하지 않는다.
- [x] 전역 상태와 숨겨진 I/O를 사용하지 않는다.

## 6. Configuration Rules

- [x] 환경 값이나 설정 파일을 읽지 않는다.
- [x] timeout/size/poll policy는 이 순수 transition의 입력이 아니며 후속 usecase에 불변 객체로 주입한다.
- [x] runtime 중간 설정 변경을 추가하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] transition result는 `started`, `completed`, `failed`, `cancelled`, `recovery_required` event name만 선택적으로 반환한다.
- [x] payload나 식별자·filename·path는 도메인 transition에 포함하지 않는다.

### Field Debug Log

- [x] 로그를 직접 쓰지 않는다. 후속 adapter가 opt-in scope에서 state/event 이름만 기록할 수 있다.

### Development Log

- [x] 로그를 직접 쓰지 않으며 domain test assertion으로 전이를 검증한다.

## 8. State Machine Requirements

- [x] Section 10.1의 상태·이벤트·guard·실패·종료를 enum과 순수 함수로 정의한다.
- [x] boolean 조합을 사용하지 않는다.
- [x] primary commit 여부는 state 집합으로 결정하고 호출자 boolean을 받지 않는다.
- [x] invalid transition은 현재 state와 event를 포함한 typed error로 반환한다.
- [x] side-effect request는 transition 결과에만 포함한다.

## 9. TDD Plan

- [x] 먼저 성공 경로, 취소 경계, terminal replay 테스트를 작성한다.
- [x] 새 module 부재 또는 enum 부재로 RED를 확인한다.
- [x] 최소 enum/transition implementation으로 GREEN을 만든다.
- [x] 외부 의존성 없이 `cargo test -p cabinet-domain --test attachment_operation_tests`를 실행한다.
- [x] 기존 asset import domain tests도 실행해 호환성을 검증한다.
- [x] 모든 전이 pair를 table-driven test로 검증한다.

## 10. Implementation Checklist

- [x] failing domain test를 먼저 추가한다.
- [x] RED 결과를 기록한다.
- [x] `attachment_operation` module과 public export를 추가한다.
- [x] 정상·취소·retry/repair·replay transition을 구현한다.
- [x] stable error/log/side-effect 값을 검증한다.
- [x] focused 및 cabinet-domain 전체 tests를 실행한다.
- [x] 중복 transition helper를 최소 범위에서 정리한다.

## 11. Validation Checklist

- [x] 계획의 11개 진행 state와 4개 terminal/recovery state가 명시되어 있다.
- [x] 유효 전이와 무효 전이가 모두 테스트된다.
- [x] pre/post commit cancel이 다른 결과를 반환한다.
- [x] terminal replay가 side effect를 재실행하지 않는다.
- [x] Domain이 외부 framework/I/O/config/logger에 의존하지 않는다.
- [x] log event에 민감 정보가 없다.
- [x] 기존 AssetImport 계약 tests가 회귀하지 않는다.
- [x] 기능 변경과 관련 없는 refactor를 포함하지 않는다.

## 12. Completion Report

- [x] 변경 파일과 전이 계약을 요약한다.
- [x] RED/GREEN 명령과 결과를 기록한다.
- [x] 기존 호환성 test 결과를 기록한다.
- [x] 아직 mapper/journal/UI가 새 계약을 소비하지 않는 위험을 기록한다.
- [x] 다음 task의 우선순위를 기록한다.

### 완료 결과

- `cabinet-domain`에 기존 object import 계약과 독립된 `attachment_operation` module을 추가했다.
- 15개 상태, 24개 이벤트, 15개 side-effect request, typed invalid-transition error를 정의했다.
- 성공 체인은 `Selected -> ... -> Verifying -> Completed`를 모두 거치며 domain 함수는 I/O를 실행하지 않는다.
- pre-commit 취소는 `Cancelled/CleanupStaging`, post-commit 취소는 `RecoveryRequired/RepairAndVerify`로 구분된다.
- `Completed`, `Cancelled`, `Failed`의 동일 terminal event replay는 side effect 없이 idempotent하며 다른 event는 거부된다.
- RED: `cargo test -p cabinet-domain --test attachment_operation_tests`가 unresolved module error로 실패했다.
- GREEN focused: 새 attachment tests 5개와 기존 asset import tests 5개가 모두 통과했다.
- GREEN regression: `cargo test -p cabinet-domain` 전체가 44개 integration test binary와 doc tests를 포함해 0 failed로 통과했다.
- 남은 위험: native operation repository와 desktop UI는 아직 기존 `AssetImportState`/aggregate flag를 사용한다. 새 domain contract를 직접 소비하지 않는다.
- 다음 우선순위: wire status를 안전한 per-file presentation snapshot으로 exhaustive mapping해 UI가 native stage를 숨기지 않게 한다.

## 13. Next Task Decision Hook

- [x] Phase 1 최종 목표 달성 여부를 확인한다.
- [x] 미달이면 native status와 domain state의 exhaustive mapper 또는 journal adoption 중 우선순위가 높은 하나를 Task 008로 생성한다.
- [x] 다음 범위를 기능 2~3개로 제한하고 TDD/검증을 포함한다.
- [x] AGENTS.md 의존 방향과 현재 macOS 개인용 범위를 확인한다.
- [x] Task 008을 생성한 뒤 즉시 실행한다.

## 14. Stop Conditions

- [x] 기존 durable schema를 깨는 선택이 필요하지만 migration/호환 정책이 불명확하다.
- [x] native state 의미가 현재 코드에서 판별되지 않아 사용자 결정이 필요하다.
- [x] cabinet-domain tests를 실행할 수 없다.
- [x] AGENTS.md와 충돌하는 외부 의존성이 필요하다.
