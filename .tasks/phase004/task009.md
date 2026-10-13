# Task 009. 전역 검색 오버레이 정체성 계약 적용

## 1. Task Purpose

- [x] 검색 결과 화면이 독립 메뉴/페이지처럼 보이지 않고 Penpot 20260721의 `Global Search / One Entry Point` 정체성을 따르도록 만든다.
- [x] 이 태스크는 `.tasks/plan.md`의 Phase 5 `Global Search / One Entry Point` 중 overlay copy, single entry identity, path/id exposure audit에 기여한다.
- [x] 완료 후 검색 surface는 sidebar Search 메뉴 없이 상단 검색에서 열린 전역 검색 오버레이임을 semantic attribute와 사용자 문구로 표현한다.

## 2. Current Context

- [x] Search route는 sidebar navigation에서 이미 제외되어 있다.
- [x] 현재 결과 화면 title은 `검색과 발견`이고, 설명은 문서 제목/본문만 언급해 첨부 파일 검색 목표와 맞지 않는다.
- [x] 검색은 route로 구현되어 있지만 사용자-facing UI는 전역 검색 overlay로 보이도록 정리해야 한다.
- [x] 이번 태스크는 route state 자체를 제거하지 않고 overlay identity와 copy contract를 먼저 적용한다.

## 3. Scope

### Included

- [x] navigator/search surface root에 전역 검색 overlay semantic attribute를 추가한다.
- [x] Penpot `03` 기준 문구 `제목, 본문, 첨부 파일 이름을 한 번에 검색합니다.`를 적용한다.
- [x] 검색 결과가 내부 id/path/filename을 노출하지 않는 기존 audit를 유지한다.

### Excluded

- [x] 실제 첨부 파일 검색 backend/result group 구현은 이번 태스크에서 다루지 않는다.
- [x] Search route state 제거와 modal focus trap 구현은 후속 태스크로 넘긴다.
- [x] 검색 성능 측정값 `NNms` 표시 구현은 후속 태스크로 넘긴다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] Search surface가 `data-global-search-overlay="open"`을 렌더링한다.
- [x] 입력은 `DocumentNavigatorModel`과 callback set이다.
- [x] 출력은 workspace shell root attribute다.
- [x] Search가 sidebar button으로 나타나면 실패한다.

### Functional Unit 2

- [x] Search heading과 설명 문구를 Penpot `03` 기준으로 교체한다.
- [x] 입력은 Search model의 state와 filter다.
- [x] 출력은 `전체 검색` heading과 첨부 파일 이름을 포함한 설명 문구다.
- [x] 기존 `검색과 발견` 문구는 더 이상 표시하지 않는다.

### Functional Unit 3

- [x] 기존 검색 결과 노출 audit를 유지한다.
- [x] 입력은 document result의 title, path, snippet이다.
- [x] 출력은 title/snippet/category만 표시하고 path/internal id는 숨긴 markup이다.
- [x] 구현 중 로그나 설정을 추가하지 않는다.

## 5. Architecture Notes

- [x] 변경 계층은 React navigator presenter와 render tests로 제한한다.
- [x] 검색 query execution, route controller, transport, index adapter는 변경하지 않는다.
- [x] Search route는 내부 상태로 유지하되 sidebar navigation에는 노출하지 않는다.
- [x] 외부 시스템 접근은 없다.

## 6. Configuration Rules

- [x] 새 설정 파일을 만들지 않는다.
- [x] 환경 값을 읽지 않는다.
- [x] overlay 문구는 runtime config가 아니라 ko-KR UI contract로 고정한다.

## 7. Logging Requirements

### Product Log

- [x] 단순 presenter 문구/attribute 변경이므로 Product Log를 추가하지 않는다.

### Field Debug Log

- [x] Field Debug Log가 필요하지 않다.

### Development Log

- [x] Development Log를 추가하지 않는다.

## 8. State Machine Requirements

- [x] 새 상태머신은 필요하지 않다.
- [x] 기존 Search route/search return context 상태를 변경하지 않는다.

## 9. TDD Plan

- [x] 실패하는 render test를 먼저 작성한다.
- [x] overlay semantic attribute, Penpot copy, old copy 제거를 검증한다.
- [x] sidebar Search nav 부재와 path/id exposure audit를 유지한다.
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
- [x] 상태 관리 변경이 없음을 확인한다.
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

- [x] 수행한 변경 사항: 검색 결과 surface에 전역 검색 overlay semantic attribute와 Penpot `03` 문구를 적용했다.
- [x] 생성하거나 수정한 파일: `.tasks/task009.md`, `apps/desktop/src/react_document_navigator.ts`, `apps/desktop/tests/desktop_react_navigator_render_tests.ts`.
- [x] 실행한 테스트 명령과 결과: `node --test --experimental-strip-types apps/desktop/tests/desktop_react_navigator_render_tests.ts apps/desktop/tests/workspace_shell_contract_tests.ts apps/desktop/tests/react_workspace_shell_tests.ts apps/desktop/tests/desktop_entry_route_integration_tests.ts` 통과.
- [x] 검증한 항목: overlay attribute, Penpot copy, old copy removal, sidebar Search absence, path/id exposure audit.
- [x] 남은 위험 요소: 실제 modal focus trap과 attachment result grouping은 아직 구현되지 않았다.
- [x] 후속 태스크에서 이어받아야 할 내용: Search overlay state machine과 result grouping/document-asset mixed model을 구현한다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 도달했는지 확인한다.
- [x] 도달하지 못했다면 남은 목표를 정리한다.
- [x] 남은 목표 중 가장 우선순위가 높은 작업을 선택한다.
- [x] 다음 태스크가 기능 2~3개 단위를 넘지 않도록 범위를 제한한다.
- [x] 다음 태스크가 테스트와 검증을 포함하도록 정의한다.
- [x] 다음 태스크가 `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 태스크 파일명을 `.tasks/task010.md`로 결정한다.
- [ ] 다음 태스크를 `task010.md`로 생성한다.
- [ ] 다음 태스크 생성을 완료한 뒤 즉시 실행을 시작한다.

## 14. Stop Conditions

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
