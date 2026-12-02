# Task 011. 전역 검색 Overlay Presenter 분리

## 1. Task Purpose

- [x] 전역 검색 overlay 상태와 닫기 affordance 정보를 React 컴포넌트 내부 조건문에서 분리한다.
- [x] 이 태스크는 `.tasks/plan.md`의 Phase 5 `Global Search / One Entry Point` 중 overlay state management와 testable presenter 경계에 기여한다.
- [x] 완료 후 검색 overlay의 `Searching`, `ResultsReady`, `Empty`, `Failed`, `Degraded`, `Closed` 매핑은 독립 presenter test로 검증된다.

## 2. Current Context

- [x] Task 010에서 검색 결과 surface가 `role="dialog"`와 `data-global-search-state`를 가지게 되었다.
- [x] 현재 state mapping helper는 `react_document_navigator.ts` 내부에 있다.
- [x] 후속 작업에서 focus restoration, mixed document/asset grouping, result budget 표시가 추가될 예정이므로 상태 계산을 presenter로 분리해야 한다.
- [x] 이번 태스크는 동작 변경 없이 구조를 정리하는 Tidy First 성격이다.

## 3. Scope

### Included

- [x] `global_search_overlay_presenter.ts`를 추가한다.
- [x] navigator display state를 global search overlay state로 매핑하는 test를 추가한다.
- [x] `react_document_navigator.ts`가 presenter를 사용하게 변경한다.

### Excluded

- [x] focus trap 구현은 이번 태스크에서 다루지 않는다.
- [x] 문서+첨부 파일 혼합 결과 모델은 후속 태스크로 넘긴다.
- [x] Search route state 제거는 이번 태스크에서 다루지 않는다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] `presentGlobalSearchOverlay(model)`을 정의한다.
- [x] 입력은 `DocumentNavigatorModel`이다.
- [x] 출력은 overlay state, title, description, close label, normalized query다.
- [x] display state가 늘어나면 presenter test에서 mapping 누락이 드러나야 한다.

### Functional Unit 2

- [x] React navigator가 presenter output만 사용한다.
- [x] 입력은 presenter view model이다.
- [x] 출력은 기존 overlay markup이다.
- [x] React component는 display state mapping을 직접 소유하지 않는다.

### Functional Unit 3

- [x] 테스트로 내부 id/path 노출과 외부 I/O 미사용을 유지한다.
- [x] 입력은 source file과 representative model이다.
- [x] 출력은 deterministic overlay presentation이다.
- [x] 로그와 설정을 추가하지 않는다.

## 5. Architecture Notes

- [x] 변경 계층은 presenter, React presenter, tests로 제한한다.
- [x] 도메인/유스케이스/transport는 변경하지 않는다.
- [x] presenter는 외부 I/O, 환경 변수, DOM API를 사용하지 않는다.
- [x] React component는 view model을 렌더링만 한다.

## 6. Configuration Rules

- [x] 외부 설정 파일을 추가하지 않는다.
- [x] 환경 값을 읽지 않는다.
- [x] 모든 값은 model 입력에서 명시적으로 파생한다.

## 7. Logging Requirements

### Product Log

- [x] Tidy First presenter 분리이므로 Product Log를 추가하지 않는다.

### Field Debug Log

- [x] Field Debug Log가 필요하지 않다.

### Development Log

- [x] Development Log를 추가하지 않는다.

## 8. State Machine Requirements

- [x] 이번 태스크는 상태머신 구현이 아니라 상태 presentation mapping 분리다.
- [x] overlay lifecycle state machine은 후속 태스크에서 `Closed -> Open -> Searching -> ResultsReady | Empty | Failed -> Closed`로 정의한다.

## 9. TDD Plan

- [x] 실패하는 presenter test를 먼저 작성한다.
- [x] display state별 overlay state mapping test를 작성한다.
- [x] React source가 local mapping helper를 제거하고 presenter를 import하는 contract test를 작성한다.
- [x] 외부 의존성은 없다.
- [x] 설정/로그/상태 전이 변경 없음이 source audit로 확인된다.
- [x] 최소 구현 후 관련 tests를 실행한다.

## 10. Implementation Checklist

- [x] 테스트 파일을 먼저 작성한다.
- [x] 실패하는 테스트를 확인한다.
- [x] 최소 구현을 작성한다.
- [x] 계층 간 의존성을 확인한다.
- [x] 외부 의존성이 경계 계층에만 있는지 확인한다.
- [x] 설정 값 전달 방식이 명시적인지 확인한다.
- [x] 새 로그가 없음을 확인한다.
- [x] 새 복잡한 상태 관리가 없음을 확인한다.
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
- [x] 복잡한 흐름을 새로 추가하지 않았다.
- [x] 리팩터링과 기능 변경을 작게 유지했다.

## 12. Completion Report

- [x] 수행한 변경 사항: global search overlay presentation mapping을 별도 presenter로 분리하고 React navigator가 이를 사용하게 했다.
- [x] 생성하거나 수정한 파일: `.tasks/task011.md`, `apps/desktop/src/global_search_overlay_presenter.ts`, `apps/desktop/src/react_document_navigator.ts`, `apps/desktop/tests/global_search_overlay_presenter_tests.ts`, `apps/desktop/tests/desktop_react_navigator_render_tests.ts`.
- [x] 실행한 테스트 명령과 결과: `node --test --experimental-strip-types apps/desktop/tests/global_search_overlay_presenter_tests.ts apps/desktop/tests/desktop_react_navigator_render_tests.ts apps/desktop/tests/shared_shell_visual_contract_tests.ts` 통과.
- [x] 검증한 항목: state mapping, copy, close label, source boundary, 외부 I/O 미사용.
- [x] 남은 위험 요소: overlay lifecycle state machine과 focus trap은 아직 구현되지 않았다.
- [x] 후속 태스크에서 이어받아야 할 내용: Search overlay lifecycle state machine과 focus restoration policy를 추가한다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 도달했는지 확인한다.
- [x] 도달하지 못했다면 남은 목표를 정리한다.
- [x] 남은 목표 중 가장 우선순위가 높은 작업을 선택한다.
- [x] 다음 태스크가 기능 2~3개 단위를 넘지 않도록 범위를 제한한다.
- [x] 다음 태스크가 테스트와 검증을 포함하도록 정의한다.
- [x] 다음 태스크가 `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 태스크 파일명을 `.tasks/task012.md`로 결정한다.
- [ ] 다음 태스크를 `task012.md`로 생성한다.
- [ ] 다음 태스크 생성을 완료한 뒤 즉시 실행을 시작한다.

## 14. Stop Conditions

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
