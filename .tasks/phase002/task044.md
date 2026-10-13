# Task 044. 로컬·전역 그래프 공유 검색과 모드 연결

## 1. Task Purpose

- [x] 전역 Graph에만 있던 node 검색을 문서 local graph와 공유하고 local/global mode 이동 의미를 일치시킨다.
- [x] Phase 6의 search, mode switch, visual filter/query filter 분리 목표에 기여한다.
- [x] 완료 후 동일한 검색 상태가 local preview와 full Graph에서 일관되게 node/edge를 필터링해야 한다.

## 2. Current Context

- [x] global Graph는 component-local `query` state로 검색하지만 문서 local graph에는 검색이 없다.
- [x] 문서 local graph의 "전체 화면"은 현재 문서 중심이 아니라 global scope로 이동한다.
- [x] query depth/direction/include fields는 graph controller가 관리하므로 visual text filter와 분리해야 한다.

## 3. Scope

### Included

- [x] renderer-neutral visual search normalization/filter helper를 정의한다.
- [x] Desktop composition root가 shared visual search를 소유하고 local/global presentation에 명시적으로 전달한다.
- [x] 문서 local graph의 full-screen action을 current document 중심 local Graph route로 변경한다.

### Excluded

- [x] 검색어를 durable setting에 저장하지 않는다; storage port는 후속 태스크다.
- [x] graph query transport에 text search field를 추가하지 않는다.
- [x] fuzzy search, ranking, highlighting을 추가하지 않는다.

## 4. Functional Units

### Functional Unit 1. Visual filter policy

- [x] 검색은 user-facing label/kind label/breadcrumb만 대상으로 하며 internal identity를 검색하지 않는다.
- [x] visible edge는 양 끝 node가 모두 visible일 때만 유지한다.
- [x] 빈 query는 원래 immutable ordering을 유지한다.

### Functional Unit 2. Shared controlled search

- [x] local/global search input은 동일한 explicit string state와 callback을 사용한다.
- [x] presentation은 search input 변경 시 transport를 호출하지 않는다.
- [x] route 전환 후 검색어를 유지하며 명시적 지우기로 초기화할 수 있다.

### Functional Unit 3. Mode navigation

- [x] authoring full-screen action은 `Graph(scope=Local, center=current document)`로 이동한다.
- [x] full Graph의 local/global controls는 기존 controller query를 사용한다.
- [x] Graph에서 document open 후 local preview는 열린 문서를 새 center로 조회한다.

## 5. Architecture Notes

- [x] visual filter는 presentation helper이며 query controller를 오염시키지 않는다.
- [x] route와 shared state 조립은 desktop composition root에 둔다.
- [x] domain/usecase/transport에는 search UI state를 추가하지 않는다.

## 6. Configuration Rules

- [x] 환경 변수, 외부 파일, runtime config mutation을 추가하지 않는다.
- [x] shared search는 현재 process session의 명시적 React state로만 유지한다.

## 7. Logging Requirements

- [x] 검색어 원문을 Product/Field Debug/Development Log에 기록하지 않는다.
- [x] 검색 입력과 route 이동에 console log를 추가하지 않는다.

## 8. State Machine Requirements

- [x] visual search state와 graph query/loading/renderer state를 별도로 유지한다.
- [x] route 이동이 visual search를 암묵적으로 초기화하지 않는다.

## 9. TDD Plan

- [x] pure filter의 label/kind/breadcrumb/identity exclusion과 edge filtering 테스트를 먼저 작성한다.
- [x] local/global SSR input value 및 callback interaction test를 먼저 작성한다.
- [x] current document local full-screen route contract test를 먼저 작성한다.

## 10. Implementation Checklist

- [x] 실패 테스트를 작성하고 확인한다.
- [x] shared visual filter helper와 controlled props를 구현한다.
- [x] composition root state와 local route action을 연결한다.
- [x] focused/full tests, build, visual gate, diff check를 실행한다.

## 11. Validation Checklist

- [x] 내부 ID 검색만으로 node가 노출되지 않는다.
- [x] 검색 결과 edge에 missing endpoint가 없다.
- [x] local/global input 값이 route 전환 후 동일하다.
- [x] 검색 input은 accessible name과 stable data-action을 가진다.
- [x] local full screen은 current document center를 보존한다.

## 12. Completion Report

- [x] 변경 파일: `topology_visual_filter.ts`, local/global React surfaces, desktop composition root, action manifest, 관련 테스트 및 Phase 015 browser baseline을 갱신했다.
- [x] 테스트 결과: 집중 테스트 54/54, 데스크톱 전체 회귀 384/384, baseline validator 4/4, asset build, `attachment_topology_visual_baseline=passed`, `git diff --check`를 통과했다.
- [x] browser evidence: local 검색으로 `doc-002` 한 개만 노출되고, local full Graph 전환 후 `Design` 검색어와 local scope가 유지되며, 초기화 후 기존 zoom/layout/drag/keyboard/lifecycle 검증이 통과했다.
- [x] durable preference port의 다음 우선순위를 기록한다: workspace별 camera/filter preference를 schema-validated local settings port로 저장한다.

## 13. Next Task Decision Hook

- [x] shared search가 통과했으므로 validated local settings preference port를 `task045`로 정의한다.
- [x] route 전환에서 search/query state 충돌이 없음을 browser baseline으로 확인했다.

## 14. Stop Conditions

- [ ] shared state를 위해 global singleton이 필요하다.
- [ ] visual search를 구현하려면 native graph query contract 변경이 필요하다.
