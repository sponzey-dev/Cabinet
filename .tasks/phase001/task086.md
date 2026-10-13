# Task 086. 큰 문서 백그라운드 비교 UI 연결

## 1. Task Purpose

- [x] 동기 문서 비교가 크기 한도에 도달하면 native 백그라운드 비교를 자동 시작한다.
- [x] `.tasks/plan.md`의 대용량 diff, 명시적 presentation state, 중앙 compare workspace 목표에 기여한다.
- [x] 완료 후 사용자는 비교 진행 상태를 확인하고 취소하거나 종료된 비교를 다시 시도할 수 있어야 한다.

## 2. Current Context

- [x] Task 083~085에서 authoritative background diff usecase, native runtime, strict transport와 7-state controller를 구현했다.
- [x] 기존 desktop entry가 동기 결과 `TooLarge`를 terminal UI로 표시하던 누락을 확인했다.
- [x] 기존 React diff 상태에 Accepted, Running, Cancelled, Expired와 retry action이 없음을 확인했다.
- [x] operation token, version ID, path와 snapshot reference 비노출 경계를 고정했다.

## 3. Scope

### Included

- [x] `TooLarge` 결과를 background start와 bounded polling으로 전환했다.
- [x] Accepted, Running, Cancelled, Expired, Failed 상태와 cancel/retry action을 compare workspace에 표시했다.
- [x] 문서/비교 generation 변경 시 stale 결과를 폐기하고 active operation을 best-effort 취소한다.

### Excluded

- [x] native diff 계산 알고리즘과 operation registry를 변경하지 않았다.
- [x] restore preview의 대용량 background diff는 이번 태스크에 포함하지 않았다.
- [x] 다른 OS, 서버, SaaS, 멀티 사용자 기능을 추가하지 않았다.

## 4. Functional Units

### Functional Unit 1

- [x] current-version과 version-version 동기 비교가 `TooLarge`이면 같은 typed query로 background operation을 시작한다.
- [x] 입력은 `DocumentDiffQuery`, 문서 generation과 사용자용 버전 label이고 출력은 token 없는 workbench diff state다.
- [x] Accepted/Running 동안 100ms 간격으로 polling하고 Ready 또는 terminal state에서 중단한다.
- [x] bridge 실패, 만료, malformed 결과는 안전한 Failed/Expired presentation으로 종료한다.

### Functional Unit 2

- [x] active 비교에는 취소 action을 제공하고 Cancelled 결과를 명확히 표시한다.
- [x] Cancelled, Expired, operation Failed에는 저장된 query로 다시 시도하는 action을 제공한다.
- [x] close, document switch 또는 새 compare가 발생하면 이전 generation 결과를 UI에 적용하지 않는다.

### Functional Unit 3

- [x] 모든 진행/종료/action 문구를 typed 한국어 catalog에서 공급한다.
- [x] core action manifest에 cancel/retry background diff action과 durability를 기록한다.
- [x] DOM visible/aria/title/data attribute에 operation token과 raw version ID가 없음을 render test로 검증한다.

## 5. Architecture Notes

- [x] React는 workbench presentation state와 callback만 사용하고 native invoke를 직접 호출하지 않는다.
- [x] desktop entry composition이 controller와 transport를 조립하고 polling delay를 명시한다.
- [x] controller state를 workbench state로 변환하는 pure presenter를 두어 token을 경계 안에 격리한다.
- [x] generation guard는 usecase/domain 규칙을 복제하지 않고 stale async presentation 결과만 폐기한다.
- [x] 외부 I/O는 Tauri transport adapter에만 남긴다.

## 6. Configuration Rules

- [x] 새 환경 변수와 외부 설정 파일을 추가하지 않았다.
- [x] polling 간격은 composition root의 불변 policy 값으로 두고 런타임 중 변경하지 않는다.
- [x] 환경 값 재조회, global mutable config와 숨겨진 timer 설정을 추가하지 않았다.

## 7. Logging Requirements

### Product Log

- [x] UI polling/click마다 Product Log를 추가하지 않았다.
- [x] 기존 native operation state 로그에 문서 본문, 제목, token, version ID를 추가하지 않았다.

### Field Debug Log

- [x] 새 Field Debug 경로를 추가하지 않았다.

### Development Log

- [x] polling과 stale 결과는 테스트 assertion으로 검증하고 console 로그를 추가하지 않았다.

## 8. State Machine Requirements

- [x] workbench 상태를 Loading, Accepted, Running, Ready, Cancelled, Expired, Failed로 명시한다.
- [x] active 상태에서만 cancel을 허용하고 terminal 상태에서만 retry를 허용한다.
- [x] close/document switch/new compare는 generation을 무효화하고 늦은 결과를 폐기한다.
- [x] 상태 전이는 기존 framework-free controller 함수로 수행하고 boolean flag 조합을 만들지 않는다.

## 9. TDD Plan

- [x] React 진행·취소·만료·재시도 render 실패 테스트를 먼저 작성했다.
- [x] pure presenter가 token을 버리고 complete diff만 Ready로 변환하는 실패 테스트를 작성했다.
- [x] desktop entry가 TooLarge에서 start/poll로 전환하고 callback을 연결하는 source contract 실패 테스트를 작성했다.
- [x] stale generation, close와 새 compare가 이전 결과를 적용하지 않는 controller/composition 계약을 검증했다.
- [x] 관련 Node 테스트, desktop asset build와 source diff 검사를 실행했다.

## 10. Implementation Checklist

- [x] 실패 테스트를 먼저 작성하고 의도한 누락으로 실패함을 확인했다.
- [x] token-free background diff presenter를 최소 구현했다.
- [x] workbench state/callback과 한국어 catalog/action manifest를 확장했다.
- [x] desktop entry에 transport 조립, automatic fallback, polling, cancel/retry를 연결했다.
- [x] close/document switch generation invalidation을 구현했다.
- [x] 관련 테스트와 build를 실행했다.

## 11. Validation Checklist

- [x] 동기 `TooLarge`가 terminal message로 멈추지 않고 Accepted/Running으로 전환된다.
- [x] Completed full diff가 기존 Ready workspace에 표시된다.
- [x] cancel과 retry는 유효 상태에서만 enabled다.
- [x] stale operation 결과가 다른 문서나 새 비교를 덮어쓰지 않는다.
- [x] token, raw version ID, path, snapshot reference가 DOM에 없다.
- [x] 모든 새 visible/aria/action 문구가 typed 한국어 catalog에서 공급된다.
- [x] 관련 테스트와 asset build가 통과한다.

## 12. Completion Report

- [x] `document_diff_operation_presenter`, workbench 상태/action, catalog/manifest/CSS와 desktop entry background composition을 추가했다.
- [x] RED 누락을 확인한 뒤 operation/controller/transport/React/entry/manifest Node 테스트 36개, desktop asset build와 `git diff --check`가 통과했다.
- [x] Accepted/Running/Ready/Cancelled/Expired/Failed, generation 폐기와 operation token/path 비노출 계약을 검증했다.
- [x] packaged macOS E2E, viewport와 최종 성능 증거를 후속 태스크로 남겼다.

## 13. Next Task Decision Hook

- [x] `.tasks/plan.md` 최종 목표는 packaged macOS와 최종 release evidence가 남아 있어 아직 달성되지 않았다.
- [x] background diff UI가 검증되어 packaged workflow와 release evidence를 다음 우선순위로 선택했다.
- [x] 다음 태스크를 package diff workflow, viewport/accessibility, current-source release evidence의 세 단위로 제한한다.

## 14. Stop Conditions

- [ ] Tauri invoke가 composition에서 제공되지 않아 실제 operation을 시작할 수 없다.
- [ ] generation/token guard 없이 stale 결과를 안전하게 폐기할 수 없다.
- [ ] background completed payload가 기존 `DocumentDiffView`와 호환되지 않는다.
- [ ] 테스트 환경에서 React/presentation 계약을 검증할 수 없다.
