# Task 010. 검색 결과 Bounded Window와 상태 표현 완성

## 1. Task Purpose
- [x] 검색 결과를 제한된 window로 렌더링하고 사용자가 결과 구간을 명시적으로 이동하게 한다.
- [x] `SEARCH-008`, `SEARCH-009`, `SEARCH-012`와 Phase 1 검색 완료 기준에 기여한다.
- [x] 완료 후 최대 50개 native 결과 중 화면에는 최대 20개만 표시되고 query generation 변경 시 첫 구간으로 복귀해야 한다.

## 2. Current Context
- [x] native 검색 요청은 50개로 제한되어 있으나 React는 반환 결과 전체를 한 번에 렌더링한다.
- [x] navigator model은 Loading, Filtering, Ready, EmptyResult, Degraded, Failed를 구분하고 generation guard를 가진다.
- [x] 결과 window는 UI view state이며 native cursor나 runtime config로 취급하지 않는다.

## 3. Scope
### Included
- [x] generation, offset, page size를 가진 순수 bounded window state를 구현한다.
- [x] 검색 결과에 현재 범위, 이전/다음 action과 disabled boundary를 표시한다.
- [x] 새 query/view generation과 결과 길이 변경 시 window를 결정적으로 reconcile한다.
### Excluded
- [x] native search cursor schema 추가는 제외한다.
- [x] 검색 ranking과 index writer는 변경하지 않는다.
- [x] 태그, 첨부 내용과 OCR 검색은 추가하지 않는다.

## 4. Functional Units
### Functional Unit 1
- [x] 최대 page size 20, non-negative offset과 bounded total을 검증한다.
- [x] Next/Previous event가 범위를 넘지 않고 결정적 state를 반환한다.
- [x] generation 변경은 offset 0으로 reset한다.
### Functional Unit 2
- [x] React 결과 목록은 현재 window slice만 렌더링한다.
- [x] 전체 결과 수와 `시작-끝` 범위를 사용자 문구로 표시한다.
- [x] 내부 cursor, document ID와 path를 pagination 문구에 표시하지 않는다.
### Functional Unit 3
- [x] desktop composition이 navigator completion과 window state를 reconcile한다.
- [x] 이전/다음 callback을 명시적으로 전달한다.
- [x] Loading/Filtering/Empty/Failed에서는 pagination control을 표시하지 않는다.

## 5. Architecture Notes
- [x] window transition은 React, DOM, native client에 의존하지 않는다.
- [x] controller의 native result generation을 UI window 입력으로 명시적으로 전달한다.
- [x] 외부 I/O와 검색 usecase 계약은 기존 port 경계를 유지한다.
- [x] UI adapter는 slice와 action dispatch만 담당한다.

## 6. Configuration Rules
- [x] page size 20은 UI 계약 상수이며 외부 환경 설정으로 만들지 않는다.
- [x] 환경 조회, runtime 설정 변경과 singleton을 추가하지 않는다.
- [x] window state는 component state와 명시적 callback으로 전달한다.

## 7. Logging Requirements
### Product Log
- [x] view window 이동은 운영 핵심 상태가 아니므로 로그를 추가하지 않는다.
### Field Debug Log
- [x] 검색 query와 선택 내용을 기록하지 않는다.
### Development Log
- [x] 테스트 assertion만 사용한다.

## 8. State Machine Requirements
- [x] `ReadyWindow(generation, offset, pageSize, total)` 상태와 `Next`, `Previous`, `Reconcile` event를 정의한다.
- [x] 경계에서는 동일 상태를 반환하고 숨겨진 boolean flag를 추가하지 않는다.
- [x] query generation이 바뀌면 이전 offset을 유지하지 않는다.

## 9. TDD Plan
- [x] 0, 1, 20, 21, 50 결과와 generation 변경 RED test를 먼저 작성한다.
- [x] React에 20개만 렌더링되고 action 경계가 맞는 RED test를 작성한다.
- [x] entry callback/reconcile 조립 RED test를 작성한다.
- [x] 최소 구현 후 focused/전체 desktop test와 asset build를 실행한다.

## 10. Implementation Checklist
- [x] RED를 확인했다. 모듈, React window와 entry 조립 부재가 각각 실패했다.
- [x] bounded window transition과 selector를 구현한다.
- [x] navigator React 옵션과 callbacks를 확장한다.
- [x] action manifest와 entry composition을 연결한다.
- [x] 전체 회귀 검증을 수행한다.

## 11. Validation Checklist
- [x] Ready 결과 DOM에는 최대 20개 문서 row만 존재한다.
- [x] 21개 이상이면 다음 이동이 가능하고 마지막 window에서는 비활성화된다.
- [x] query generation 변경 뒤 첫 결과가 다시 표시된다.
- [x] 비-Ready 상태에는 pagination action이 없다.
- [x] 사용자 문구에 내부 ID, cursor와 path가 없다.

## 12. Completion Report
- [x] `desktop_search_result_window.ts`, React navigator, entry composition, action manifest와 CSS를 변경했다.
- [x] focused 28/28, 전체 desktop 463/463와 asset build를 통과했다.
- [x] Phase 1에는 `SEARCH-010` Escape 단계적 닫기 흐름이 남았다.

## 13. Next Task Decision Hook
- [x] Phase 1은 `SEARCH-010` 미충족으로 아직 완료되지 않았다.
- [x] Phase 2로 넘어가지 않고 Escape 검색 state/keyboard 흐름을 선택했다.
- [x] 다음 태스크를 순수 intent, keyboard adapter, route composition의 3개 기능으로 제한한다.

## 14. Stop Conditions
- [ ] plan 최종 목표에 도달했다.
- [ ] native cursor 도입에 사용자 결정이 필요하다.
- [ ] 테스트 환경에서 검증할 수 없다.
