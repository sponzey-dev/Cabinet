# Task 085. 백그라운드 diff TypeScript transport와 polling 상태머신

## 1. Task Purpose

- [x] Task 084 native start/status/cancel 명령을 typed TypeScript 경계로 연결한다.
- [x] `.tasks/plan.md` Phase 5의 `Idle, Accepted, Running, Ready, Cancelled, Expired, Failed` UI 상태 기반을 만든다.
- [x] 완료 후 controller는 stale response를 폐기하고 cancel/retry 가능한 background diff snapshot을 반환해야 한다.

## 2. Current Context

- [x] sync transport는 `Complete|TooLarge` mapper를 제공한다.
- [x] native background runtime은 authoritative full diff와 attachment availability를 반환한다.
- [x] 현재 desktop entry는 `TooLarge`를 terminal UI로만 표시하며 background operation을 시작하지 않는다.
- [x] raw operation/version identity는 transport/controller 내부에서만 보관해야 한다.

## 3. Scope

### Included

- [x] typed start/status/cancel transport와 strict native response validation을 구현한다.
- [x] framework-free snapshot transition과 async start/poll/cancel/retry 함수를 구현한다.
- [x] generation/token mismatch, malformed DTO, expired/failed/cancelled 상태를 테스트한다.

### Excluded

- [x] React 진행 화면과 desktop entry callback 연결은 후속 태스크로 넘긴다.
- [x] polling timer와 backoff scheduler는 UI composition 범위로 남긴다.
- [x] native command/registry를 변경하지 않는다.

## 4. Functional Units

### Functional Unit 1

- [x] transport가 query kind를 native tagged request로 mapping한다.
- [x] native lower-case state를 typed presentation state로 mapping한다.
- [x] completed에서만 full `DocumentDiffView`를 허용하고 path/snapshot/asset ID key가 있으면 거부한다.

### Functional Unit 2

- [x] controller snapshot은 state, generation, query, opaque token, diff/error를 명시한다.
- [x] start는 generation을 증가시키고 Accepted만 수락한다.
- [x] poll은 Accepted/Running에서만 실행하고 terminal 결과를 Ready/Cancelled/Expired/Failed로 mapping한다.

### Functional Unit 3

- [x] cancel은 active token에만 실행하고 Cancelled/Expired를 구분한다.
- [x] retry는 저장된 query로 새 generation과 새 operation을 시작한다.
- [x] stale candidate와 token mismatch는 현재 snapshot을 덮어쓰지 않는다.

## 5. Architecture Notes

- [x] native invoke와 DTO validation은 transport adapter에만 둔다.
- [x] state transition은 React/Tauri에 의존하지 않는 controller module에 둔다.
- [x] controller는 `DocumentDiffView`를 다시 계산하지 않는다.
- [x] operation token은 callback input이며 visible message/aria/title/URL로 변환하지 않는다.
- [x] 환경, 파일시스템, 네트워크 직접 접근을 추가하지 않는다.

## 6. Configuration Rules

- [x] 새 환경 변수와 외부 설정 파일을 추가하지 않는다.
- [x] polling delay는 이 태스크에서 숨겨진 상수로 만들지 않고 후속 composition에 명시적으로 전달한다.
- [x] runtime 중 설정 재조회를 추가하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] UI polling/click 로그를 추가하지 않는다.
- [x] transport error에 body/title/token을 포함하지 않는다.

### Field Debug Log

- [x] 새 Field Debug 경로를 추가하지 않는다.

### Development Log

- [x] malformed DTO와 transition은 테스트 assertion으로 검증하고 console log를 추가하지 않는다.

## 8. State Machine Requirements

- [x] state를 `Idle, Accepted, Running, Ready, Cancelled, Expired, Failed`로 명시한다.
- [x] active 상태는 token이 필수이고 Ready는 diff가 필수라는 invariant를 테스트한다.
- [x] generation/token mismatch 결과는 상태를 변경하지 않는다.
- [x] retry는 terminal에서 새 generation으로만 전이한다.

## 9. TDD Plan

- [x] transport request/state/full diff mapping 실패 테스트를 먼저 작성한다.
- [x] malformed, prohibited key, operation token mismatch 테스트를 작성한다.
- [x] start/poll/cancel/retry 정상 및 실패 transition 테스트를 작성한다.
- [x] stale generation과 polling guard 테스트를 작성한다.
- [x] 최소 구현 후 관련 Node 테스트와 desktop asset type boundary를 검증한다.

## 10. Implementation Checklist

- [x] 실패하는 transport/controller 테스트를 먼저 작성한다.
- [x] transport types, error, strict parser를 구현한다.
- [x] controller snapshot과 async transition 함수를 구현한다.
- [x] generation-safe apply helper를 구현한다.
- [x] token/path/ID 비노출 계약을 검증한다.
- [x] Node 테스트 9개, desktop asset build와 diff check를 실행한다.

## 11. Validation Checklist

- [x] start/status/cancel native command 이름과 request shape가 정확하다.
- [x] Completed 외 상태에 diff payload가 있으면 거부한다.
- [x] active/terminal state invariant가 깨진 응답을 거부한다.
- [x] stale response가 최신 문서/비교 상태를 덮어쓰지 않는다.
- [x] error message와 serialized UI candidate에 raw token/path가 표시되지 않는다.
- [x] 관련 테스트가 통과한다.

## 12. Completion Report

- [x] strict `tauri_document_diff_operation_transport`와 framework-free `desktop_document_diff_operation_controller`를 추가하고 7-state snapshot 계약을 정의했다.
- [x] RED에서 두 모듈 미존재를 확인했고 GREEN에서 신규 및 sync transport 회귀 Node 테스트 9개가 통과했다. desktop asset build와 diff check도 통과했다.
- [x] 다음 범위는 desktop entry의 TooLarge fallback/start, 100ms bounded polling effect, React Accepted/Running/Cancelled/Expired/Failed progress 및 cancel/retry action이다.

## 13. Next Task Decision Hook

- [x] plan 최종 목표는 사용자-facing background diff UI와 final release evidence가 남아 있어 아직 달성되지 않았다.
- [x] transport/controller가 검증됐으므로 React progress/cancel/retry와 entry wiring을 다음 태스크로 선택한다.
- [x] 다음 태스크를 TooLarge fallback, polling/cancel/retry composition, React 상태/action이라는 3개 기능으로 제한하고 즉시 실행한다.

## 14. Stop Conditions

- [ ] native DTO가 strict parser로 안전하게 구분되지 않는다.
- [ ] operation token 없이 polling 상태를 식별할 수 없다.
- [ ] stale response를 generation으로 폐기할 수 없다.
- [ ] sync `DocumentDiffView`와 completed payload 계약이 호환되지 않는다.
