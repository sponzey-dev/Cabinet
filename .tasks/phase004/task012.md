# Task 012. 전역 검색 Overlay Lifecycle 상태머신

## 1. Task Purpose

- [x] 전역 검색 overlay의 열기, 검색, 결과, 닫기 흐름을 명시적 상태머신으로 정의한다.
- [x] 이 태스크는 `.tasks/plan.md`의 Phase 5 `Global Search / One Entry Point` 중 `Closed -> Open -> Searching -> ResultsReady | Empty | Failed -> Closed` 상태 관리 기준에 기여한다.
- [x] 완료 후 검색 overlay lifecycle은 boolean flag 조합이 아니라 순수 transition function으로 테스트된다.

## 2. Current Context

- [x] Task 011에서 overlay presentation mapping을 별도 presenter로 분리했다.
- [x] 검색 navigation intent와 Escape intent는 존재하지만 lifecycle state machine은 없다.
- [x] 후속 focus trap, result opening, route restoration은 lifecycle transition 결과를 기준으로 연결해야 한다.
- [x] 이번 태스크는 UI runtime 동작을 바꾸지 않고 상태머신 기반 내부 절차를 추가한다.

## 3. Scope

### Included

- [x] `global_search_overlay_lifecycle.ts`를 추가한다.
- [x] 상태, 이벤트, 전이 조건, side effect request를 명시한다.
- [x] 정상/실패/닫기/결과 선택 transition tests를 추가한다.

### Excluded

- [x] desktop entry에 lifecycle state를 완전히 wiring하는 작업은 후속 태스크로 넘긴다.
- [x] DOM focus trap 구현은 이번 태스크에서 다루지 않는다.
- [x] mixed document/asset search result model은 후속 태스크로 넘긴다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] overlay lifecycle state와 event union을 정의한다.
- [x] 입력은 현재 state와 event다.
- [x] 출력은 next state, side effect requests, optional error code다.
- [x] 알 수 없는 transition은 state를 유지하고 error code를 반환한다.

### Functional Unit 2

- [x] search open/search success/failure/empty transition을 구현한다.
- [x] 입력은 query, origin route, result count다.
- [x] 출력은 `Searching`, `ResultsReady`, `Empty`, `Failed` 상태다.
- [x] blank query는 검색 side effect를 만들지 않는다.

### Functional Unit 3

- [x] close/result open transition과 focus restoration side effect를 정의한다.
- [x] 입력은 CloseRequested, EscapePressed, ResultOpened event다.
- [x] 출력은 Closed state와 `RestoreFocus` 또는 `OpenResult` side effect다.
- [x] 상태 전이는 외부 I/O 없이 결정적이다.

## 5. Architecture Notes

- [x] 상태머신은 React, DOM, Tauri, transport, repository에 의존하지 않는다.
- [x] route type만 입력 계약으로 사용하고 외부 route 변경은 side effect request로 반환한다.
- [x] 실제 route mutation은 후속 adapter/controller에서 수행한다.
- [x] 로그는 직접 남기지 않고 후속 controller가 Product/Field Debug Log event로 매핑한다.

## 6. Configuration Rules

- [x] 외부 설정 파일을 추가하지 않는다.
- [x] 환경 값을 읽지 않는다.
- [x] 모든 값은 event payload로 명시적으로 전달한다.

## 7. Logging Requirements

### Product Log

- [x] 상태머신은 Product Log를 직접 쓰지 않는다.
- [x] 후속 wiring에서 search.completed/search.failed를 transition result 기준으로 기록한다.

### Field Debug Log

- [x] 상태머신은 Field Debug Log를 직접 쓰지 않는다.
- [x] 후속 wiring에서 from/to/event/query hash/result count만 기록할 수 있다.

### Development Log

- [x] Development Log를 추가하지 않는다.

## 8. State Machine Requirements

- [x] 상태 목록: `Closed`, `Open`, `Searching`, `ResultsReady`, `Empty`, `Failed`.
- [x] 이벤트 목록: `OpenRequested`, `QuerySubmitted`, `SearchSucceeded`, `SearchFailed`, `CloseRequested`, `EscapePressed`, `ResultOpened`.
- [x] 실패 상태: `Failed`.
- [x] 종료 상태: `Closed`.
- [x] invalid transition은 `GLOBAL_SEARCH_INVALID_TRANSITION` error code를 반환한다.
- [x] side effect request는 `FocusSearchInput`, `RunSearch`, `RestoreFocus`, `OpenResult`로 제한한다.

## 9. TDD Plan

- [x] 실패하는 lifecycle tests를 먼저 작성한다.
- [x] open/search/success/empty/failure/close/result open transition을 테스트한다.
- [x] blank query와 invalid transition을 테스트한다.
- [x] 외부 의존성은 없다.
- [x] 설정/로그/DOM 접근 없음이 source audit로 검증된다.
- [x] 최소 구현 후 관련 tests를 실행한다.

## 10. Implementation Checklist

- [x] 테스트 파일을 먼저 작성한다.
- [x] 실패하는 테스트를 확인한다.
- [x] 최소 구현을 작성한다.
- [x] 계층 간 의존성을 확인한다.
- [x] 외부 의존성이 경계 계층에만 있는지 확인한다.
- [x] 설정 값 전달 방식이 명시적인지 확인한다.
- [x] 새 로그가 없음을 확인한다.
- [x] 상태 전이가 명시적 enum/union으로 구현되었는지 확인한다.
- [x] 중복과 구조 문제를 정리한다.
- [x] 모든 관련 테스트를 실행한다.

## 11. Validation Checklist

- [x] 기능 요구사항이 충족되었다.
- [x] 테스트가 모두 통과한다.
- [x] 실패 테스트가 먼저 작성되었다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.
- [x] 유스케이스가 명시적 입력과 출력을 가진다.
- [x] 외부 환경 값이 런타임 중간에 재조회되지 않는다.
- [x] 외부 환경 값이 전역 상수처럼 사용되지 않는다.
- [x] 로그가 Product Log, Field Debug Log, Development Log 기준을 위반하지 않는다.
- [x] 개발용 로그가 프로덕션 기본 동작에 포함되지 않는다.
- [x] 복잡한 흐름이 명시적 상태 전이로 표현되었다.
- [x] 리팩터링과 기능 변경을 작게 유지했다.

## 12. Completion Report

- [x] 수행한 변경 사항: global search overlay lifecycle state machine과 transition tests를 추가했다.
- [x] 생성하거나 수정한 파일: `.tasks/task012.md`, `apps/desktop/src/global_search_overlay_lifecycle.ts`, `apps/desktop/tests/global_search_overlay_lifecycle_tests.ts`.
- [x] 실행한 테스트 명령과 결과: `node --test --experimental-strip-types apps/desktop/tests/global_search_overlay_lifecycle_tests.ts apps/desktop/tests/global_search_overlay_presenter_tests.ts apps/desktop/tests/desktop_react_navigator_render_tests.ts` 통과.
- [x] 검증한 항목: state/event/transition/side effect/error code, 외부 I/O 미사용.
- [x] 남은 위험 요소: lifecycle은 아직 desktop entry runtime state와 연결되지 않았다.
- [x] 후속 태스크에서 이어받아야 할 내용: desktop entry의 openNavigator/closeSearchWithEscape/result open 흐름을 lifecycle transition result로 연결한다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 도달했는지 확인한다.
- [x] 도달하지 못했다면 남은 목표를 정리한다.
- [x] 남은 목표 중 가장 우선순위가 높은 작업을 선택한다.
- [x] 다음 태스크가 기능 2~3개 단위를 넘지 않도록 범위를 제한한다.
- [x] 다음 태스크가 테스트와 검증을 포함하도록 정의한다.
- [x] 다음 태스크가 `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 태스크 파일명을 `.tasks/task013.md`로 결정한다.
- [x] 다음 태스크를 `task013.md`로 생성한다.
- [x] 다음 태스크 생성을 완료한 뒤 즉시 실행을 시작한다.

## 14. Stop Conditions

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
