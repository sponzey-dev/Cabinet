# Task 010. 전역 검색 패널 dialog 구조와 상태 계약 적용

## 1. Task Purpose

- [x] 전역 검색 surface가 일반 페이지가 아니라 overlay dialog로 동작한다는 UI 계약을 명확히 만든다.
- [x] 이 태스크는 `.tasks/plan.md`의 Phase 5 `Global Search / One Entry Point` 중 overlay state, focus/close affordance, Penpot `03` 구조에 기여한다.
- [x] 완료 후 검색 surface는 `role="dialog"`, `aria-modal="true"`, `data-global-search-state`를 가지며 사용자가 닫기 버튼으로 이전 검색 context 복귀 callback을 호출할 수 있다.

## 2. Current Context

- [x] Task 009에서 검색 surface에 `data-global-search-overlay="open"`과 Penpot `03` 문구를 적용했다.
- [x] 현재 검색 결과 markup은 여전히 일반 `search-heading`과 `search-layout`로만 구성되어 있다.
- [x] 검색 상태는 `DocumentNavigatorModel.displayState`로 존재하지만 overlay 상태 이름으로 노출되지 않는다.
- [x] `onSearchEscape` callback은 존재하지만 마우스/터치 사용자를 위한 닫기 affordance가 없다.

## 3. Scope

### Included

- [x] 검색 content를 `global-search-overlay` dialog section으로 감싼다.
- [x] `DocumentNavigatorModel.displayState`를 `Searching | ResultsReady | Empty | Failed` 계열의 global search state attribute로 표시한다.
- [x] icon-only 닫기 버튼을 추가하고 `onSearchEscape(model.filter)` callback으로 연결한다.

### Excluded

- [x] Search route state 자체 제거는 이번 태스크에서 다루지 않는다.
- [x] 실제 focus trap과 focus restore DOM 구현은 후속 태스크로 넘긴다.
- [x] 문서+첨부 파일 혼합 결과 모델 구현은 후속 태스크로 넘긴다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] Search content를 semantic dialog panel로 렌더링한다.
- [x] 입력은 navigator model과 callbacks다.
- [x] 출력은 `role="dialog"`, `aria-modal="true"`, `aria-labelledby="navigator-title"`를 가진 panel이다.
- [x] label 연결이 없으면 접근성 테스트가 실패해야 한다.

### Functional Unit 2

- [x] display state를 overlay state attribute로 변환한다.
- [x] 입력은 `model.displayState`다.
- [x] 출력은 `data-global-search-state="Searching|ResultsReady|Empty|Failed|Degraded"`다.
- [x] 상태 계산은 React markup 안에 중복 조건으로 흩어놓지 않는다.

### Functional Unit 3

- [x] 닫기 action을 명시적 callback으로 연결한다.
- [x] 입력은 현재 filter query다.
- [x] 출력은 `callbacks.onSearchEscape(model.filter)` 호출이다.
- [x] callback이 없으면 버튼은 disabled 상태이며 숨겨진 동작을 만들지 않는다.

## 5. Architecture Notes

- [x] 변경 계층은 React presenter, CSS, render tests로 제한한다.
- [x] 검색 query execution, route controller, transport, index adapter는 변경하지 않는다.
- [x] 외부 I/O와 환경 변수 접근은 없다.
- [x] UI state mapping helper는 presenter 내부 순수 함수로 둔다.

## 6. Configuration Rules

- [x] 새 설정 파일을 만들지 않는다.
- [x] 환경 값을 읽지 않는다.
- [x] overlay 상태는 model 입력에서 명시적으로 파생한다.

## 7. Logging Requirements

### Product Log

- [x] presenter 구조 변경이므로 Product Log를 추가하지 않는다.

### Field Debug Log

- [x] Field Debug Log가 필요하지 않다.

### Development Log

- [x] Development Log를 추가하지 않는다.

## 8. State Machine Requirements

- [x] 새 runtime 상태머신을 만들지 않는다.
- [x] 이번 태스크는 기존 navigator display state를 overlay state attribute로 표현한다.
- [x] 후속 태스크에서 별도 overlay lifecycle `Closed -> Open -> Searching -> ResultsReady | Empty | Failed -> Closed`를 route state와 분리한다.

## 9. TDD Plan

- [x] 실패하는 render test를 먼저 작성한다.
- [x] dialog role, modal attribute, state attribute, close action dispatch를 테스트한다.
- [x] CSS panel geometry와 bounded overflow contract test를 작성한다.
- [x] 외부 의존성은 없다.
- [x] 설정/로그/상태 전이 변경이 없음을 검증한다.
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

- [x] 수행한 변경 사항: 검색 결과 content를 semantic dialog panel로 감싸고 overlay state와 닫기 action을 추가했다.
- [x] 생성하거나 수정한 파일: `.tasks/task010.md`, `apps/desktop/src/react_document_navigator.ts`, `apps/desktop/public/styles.css`, `apps/desktop/tests/desktop_react_navigator_render_tests.ts`, `apps/desktop/tests/shared_shell_visual_contract_tests.ts`.
- [x] 실행한 테스트 명령과 결과: `node --test --experimental-strip-types apps/desktop/tests/desktop_react_navigator_render_tests.ts apps/desktop/tests/shared_shell_visual_contract_tests.ts apps/desktop/tests/workspace_shell_contract_tests.ts apps/desktop/tests/react_workspace_shell_tests.ts apps/desktop/tests/desktop_entry_route_integration_tests.ts` 통과.
- [x] 검증한 항목: dialog role, aria-modal, state attribute, close callback, bounded CSS, sidebar Search absence.
- [x] 남은 위험 요소: focus trap과 mixed document/asset results는 아직 구현되지 않았다.
- [x] 후속 태스크에서 이어받아야 할 내용: overlay lifecycle state machine과 focus restoration을 route state에서 분리한다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 도달했는지 확인한다.
- [x] 도달하지 못했다면 남은 목표를 정리한다.
- [x] 남은 목표 중 가장 우선순위가 높은 작업을 선택한다.
- [x] 다음 태스크가 기능 2~3개 단위를 넘지 않도록 범위를 제한한다.
- [x] 다음 태스크가 테스트와 검증을 포함하도록 정의한다.
- [x] 다음 태스크가 `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 태스크 파일명을 `.tasks/task011.md`로 결정한다.
- [ ] 다음 태스크를 `task011.md`로 생성한다.
- [ ] 다음 태스크 생성을 완료한 뒤 즉시 실행을 시작한다.

## 14. Stop Conditions

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
