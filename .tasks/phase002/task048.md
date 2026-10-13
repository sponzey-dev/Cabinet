# Task 048. 지식 지도 빈 상태 원인 구분

## 1. Task Purpose
- [x] 문서 없음, 연결 없음, 검색/필터 결과 없음을 서로 다른 사용자 상태로 표시한다.
- [x] Phase 6의 truthful empty topology 목표를 완성한다.
- [x] 완료 후 local/global 지도가 성공한 빈 화면을 모호한 단일 문구로 표시하지 않아야 한다.

## 2. Current Context
- [x] global은 `표시할 문서 관계가 없습니다` 하나만 사용한다.
- [x] visual search가 모든 node를 숨겨도 별도 설명이 없다.
- [x] local graph의 center-only/no-edge 상태도 원인이 불명확하다.

## 3. Scope
### Included
- [x] renderer-neutral empty-state presenter를 정의한다.
- [x] local/global graph가 underlying/visible node와 edge, active search/filter로 원인을 계산한다.
- [x] 각 상태를 `role=status`와 명확한 한국어 문구로 표시한다.
### Excluded
- [x] graph query/native projection을 변경하지 않는다.
- [x] 빈 상태에서 가짜 node/edge를 생성하지 않는다.

## 4. Functional Units
### Functional Unit 1. Empty-state policy
- [x] source node 0은 `NoDocuments`다.
- [x] source는 있으나 visible 0이고 검색/필터가 활성화되면 `NoFilterResults`다.
- [x] source node는 있으나 edge 0이면 `NoRelations`다.
### Functional Unit 2. Consistent presentation
- [x] local/global에서 같은 정책과 문구를 사용한다.
- [x] loading/failed/stale overlay보다 성공 empty 안내가 앞서지 않는다.
- [x] internal count/identity를 사용자 문구에 포함하지 않는다.

## 5. Architecture Notes
- [x] pure presenter는 React, controller, vendor에 의존하지 않는다.
- [x] UI는 이미 받은 safe projection만 입력으로 사용한다.

## 6. Configuration Rules
- [x] 설정 변경이 없다.

## 7. Logging Requirements
- [x] empty 상태를 로그로 중복 기록하지 않는다.

## 8. State Machine Requirements
- [x] query 상태머신은 변경하지 않고 Ready/Empty presentation만 파생한다.

## 9. TDD Plan
- [x] 세 원인과 non-empty 우선순위 테스트를 먼저 작성한다.
- [x] local/global 연결을 집중 SSR 회귀와 exposure gate로 검증한다.

## 10. Implementation Checklist
- [x] 실패 테스트를 확인한다.
- [x] presenter와 local/global 연결을 구현한다.
- [x] 전체 회귀, build, visual gate, diff check를 실행한다.

## 11. Validation Checklist
- [x] 세 empty 원인이 정확히 구분된다.
- [x] filter를 지우면 빈 안내가 사라진다.
- [x] renderer semantic list와 UI 상태가 모순되지 않는다.

## 12. Completion Report
- [x] 변경: pure empty presenter와 local/global `role=status` presentation을 추가했다.
- [x] 검증: focused 50/50, desktop 전체 397/397, build, Phase 015 visual baseline, validator 4/4, diff check를 통과했다.
- [x] remaining Phase 6 gap은 external node opt-in filter와 compact advanced control 정리다.

## 13. Next Task Decision Hook
- [x] empty state 통과 후 external node opt-in filter와 preference migration을 `task049` 우선순위로 선택한다.

## 14. Stop Conditions
- [ ] 원인 구분을 위해 history 전체 스캔이나 새 native 조회가 필요하다.
