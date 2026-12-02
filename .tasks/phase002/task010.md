# Task 010. 첨부 후처리 복구 상태 응답 계약

## 1. Task Purpose

- [x] 첨부 객체와 문서 연결 이후 그래프 투영이 실패한 상태를 성공 완료와 구분한다.
- [x] `.tasks/plan.md`의 `ATT-003`, `OPS-001`, Phase 1 durable operation truth 목표에 기여한다.
- [x] 완료 후 desktop controller가 후처리 실패를 `RecoveryRequired`로 해석할 수 있어야 한다.

## 2. Current Context

- [x] Task 009에서 파일별 queue와 partial success를 구현했다.
- [x] native runtime의 projection warning response가 현재 `state=completed`와 error code를 동시에 반환한다.
- [x] operation repository의 본 작업은 Completed일 수 있지만 사용자 관점의 전체 절차는 projection repair 전까지 완료가 아니다.
- [x] association 오류의 세부 상태 매핑과 실제 repair command는 후속 task 범위다.

## 3. Scope

### Included

- [x] 즉시 import와 status readback의 projection warning을 `recovery_required`로 반환한다.
- [x] 응답에 구조화된 `repairRequired` boolean을 추가하고 모든 constructor에서 결정적으로 설정한다.
- [x] JSON 응답이 경로, 문서 본문, 원본 예외를 노출하지 않는지 검증한다.

### Excluded

- [x] projection repair command와 retry worker 구현은 후속 task로 넘긴다.
- [x] native durable operation enum 또는 journal schema migration은 변경하지 않는다.
- [x] React queue 렌더링은 이 task에서 변경하지 않는다.

## 4. Functional Units

### Functional Unit 1. Recovery-required response

- [x] 입력은 operation ID, optional asset ID, stable projection error다.
- [x] 출력은 `ok=true`, `state=recovery_required`, `repairRequired=true`, stable error code와 retryable flag다.
- [x] 정상 completed 응답은 `repairRequired=false`를 유지한다.
- [x] operation/asset identity가 없거나 원본 오류 문자열이 필요한 계약을 만들지 않는다.

### Functional Unit 2. Serialization and compatibility

- [x] 모든 success/failure constructor가 `repairRequired` 값을 명시한다.
- [x] camelCase JSON 필드가 `repairRequired`로 직렬화된다.
- [x] 기존 response 필드를 제거하거나 의미를 바꾸지 않는다.
- [x] 민감 정보와 filesystem path는 직렬화하지 않는다.

## 5. Architecture Notes

- [x] 변경 계층은 desktop native adapter response mapping과 tests다.
- [x] projection usecase error를 adapter-safe DTO로 변환하며 domain/usecase 타입을 UI에 직접 노출하지 않는다.
- [x] 외부 I/O와 상태 결정은 기존 runtime 경계에 유지한다.
- [x] core domain state를 native adapter의 임시 warning 표현 때문에 변경하지 않는다.
- [x] 응답 mapping은 pure constructor로 유지해 독립 테스트한다.

## 6. Configuration Rules

- [x] 환경 변수와 외부 설정 파일을 추가하지 않는다.
- [x] runtime 시작 이후 설정 조회·변경을 추가하지 않는다.
- [x] retryable은 error type의 명시적 정책에서 결정한다.

## 7. Logging Requirements

### Product Log

- [x] 새 로그를 추가하지 않고 기존 projection work/log ownership을 유지한다.
- [x] 응답에는 stable error code만 포함하고 원본 예외와 파일명을 포함하지 않는다.

### Field Debug Log

- [x] 기본 비활성을 유지하며 이 task에서 활성화 경로를 추가하지 않는다.

### Development Log

- [x] 직렬화 assertions로 계약을 검증하고 production log를 추가하지 않는다.

## 8. State Machine Requirements

- [x] post-commit projection failure를 `Completed`가 아닌 `RecoveryRequired` presentation state로 표현한다.
- [x] native durable import operation state와 사용자-facing procedure state를 혼합하지 않는다.
- [x] retry/repair 전이는 후속 task에서 명시적 command와 state transition으로 정의한다.
- [x] boolean 조합 대신 state와 `repairRequired`가 일관된 mapping을 갖게 한다.

## 9. TDD Plan

- [x] projection warning constructor의 state/repair flag/serialization 실패 테스트를 먼저 작성한다.
- [x] 즉시 response와 operation status response를 각각 검증한다.
- [x] normal completed/failed response의 repair flag 경계값을 검증한다.
- [x] 최소 response mapping 변경으로 테스트를 통과시킨다.
- [x] native runtime focused tests와 desktop transport/controller tests를 실행한다.

## 10. Implementation Checklist

- [x] private response unit tests를 먼저 추가하고 RED를 확인한다.
- [x] `repair_required` response constructor를 도입한다.
- [x] 두 projection warning call path를 새 constructor로 연결한다.
- [x] 모든 response constructor에 `repair_required` field를 명시한다.
- [x] JSON camelCase와 민감 정보 부재를 검증한다.
- [x] Rust format과 focused regression tests를 실행한다.

## 11. Validation Checklist

- [x] projection warning은 `state=recovery_required`다.
- [x] projection warning은 `ok=true`, `repairRequired=true`다.
- [x] 정상 완료와 일반 실패는 `repairRequired=false`다.
- [x] retryable 값은 projection error policy를 따른다.
- [x] 응답 JSON에 path/body/raw exception이 없다.
- [x] 기존 native import runtime 동작이 회귀하지 않는다.
- [x] desktop presenter가 새 상태를 처리할 수 있다.

## 12. Completion Report

- [x] 변경한 response 계약과 call path를 기록한다.
- [x] RED/GREEN 명령과 결과를 기록한다.
- [x] serialization 및 회귀 검증 결과를 기록한다.
- [x] repair command와 UI queue 후속 위험을 기록한다.

완료 결과:

- native `DesktopAssetImportResponse`에 camelCase `repairRequired`로 직렬화되는 `repair_required` 필드를 추가했다. accepted, normal operation, completed, failure는 `false`, projection warning은 `true`다.
- 즉시 import와 durable status readback의 projection warning을 모두 `state=recovery_required`, `ok=true`, stable projection error code, error policy 기반 `retryable`로 매핑했다.
- legacy fixture처럼 attachment primary commit은 끝났지만 current revision projection 전제가 없는 경우를 복구 필요로 검증하고, 정상 authored document에서는 계속 `completed`, `repairRequired=false`임을 검증했다.
- TypeScript transport가 즉시 `recovery_required` 응답을 거부하던 문제를 RED로 확인한 뒤, 모든 명시적 import state와 `errorCode`, `retryable`, `repairRequired`를 안전한 DTO로 전달하게 수정했다.
- controller가 native recovery error를 일반 partial-failure 코드로 덮던 문제를 RED로 확인한 뒤, 파일별 snapshot과 aggregate 결과에 stable native error code를 보존하게 수정했다.
- RED 결과: Rust는 `repair_required` 필드 부재로 컴파일 실패했고, TypeScript transport는 recovery response를 `COMMAND_BRIDGE_FAILED`로 거부했으며, controller는 `ASSET_IMPORT_PARTIAL_FAILURE`로 오류를 소실했다.
- GREEN 결과: native response unit tests 3개, `asset_import_operation_runtime_tests` 7개, presenter/controller/transport tests 36개가 모두 통과했고 `node scripts/build_desktop_assets.mjs`도 통과했다.
- 전체 `cargo test -p cabinet-desktop-shell`은 이 환경에서 결과를 출력하지 않은 채 cargo 프로세스가 종료되지 않아 두 번 중단했다. focused native test와 빌드 검증은 통과했으며, 전체 suite hang 원인은 후속 검증 위험으로 남긴다.
- 남은 기능 위험은 사용자에게 실제 repair action이 없고 React attachment panel이 파일별 queue를 아직 렌더링하지 않는다는 점이다. 먼저 Phase 2 UI에서 truthful queue와 action 가시성을 제공하고, repair command는 별도 durable operation task로 연결한다.

## 13. Next Task Decision Hook

- [x] Phase 1의 durable retry/repair 목표 달성 여부를 확인한다.
- [x] 미달이면 repair command 또는 UI queue 중 의존상 먼저 필요한 작업을 선택한다.
- [x] 다음 task를 기능 2~3개와 TDD/검증으로 제한해 생성하고 즉시 실행한다.
- [x] AGENTS.md와 macOS local-only scope를 확인한다.

## 14. Stop Conditions

- [ ] 기존 응답 호환성을 유지하면서 recovery state를 표현할 수 없다.
- [ ] projection error를 안정적인 code로 변환할 수 없다.
- [ ] native tests를 실행할 수 없다.
- [ ] 사용자 결정이나 외부 권한이 필요하다.
