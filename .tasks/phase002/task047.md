# Task 047. 선택 이웃 강조와 시맨틱 라벨 계층

## 1. Task Purpose
- [x] 선택 노드의 직접 이웃과 연결을 강조하고 무관 노드를 낮춰 복잡한 지도를 읽기 쉽게 만든다.
- [x] Phase 6의 neighbor emphasis와 semantic label readability 목표에 기여한다.
- [x] 완료 후 강조 규칙이 renderer-neutral model에 존재하고 local/global 화면에서 동일하게 적용되어야 한다.

## 2. Current Context
- [x] 선택과 center는 표시되지만 직접 이웃과 무관 노드가 같은 시각 우선순위를 가진다.
- [x] Sigma는 label threshold와 forceLabel을 지원한다.
- [x] graph query/display projection에는 이 UX 규칙이 없어야 한다.

## 3. Scope
### Included
- [x] renderer model에 `primary | neighbor | muted | normal` emphasis를 계산한다.
- [x] Sigma mapper가 emphasis에 따라 node/edge 색상, 크기, label 강제를 매핑한다.
- [x] 선택·center·neighbor label은 보존하고 나머지는 vendor semantic zoom threshold에 맡긴다.
### Excluded
- [x] durable graph, query, preference schema를 변경하지 않는다.
- [x] hover 전용 vendor event와 애니메이션은 포함하지 않는다.
- [x] label font를 최소 크기 아래로 축소하지 않는다.

## 4. Functional Units
### Functional Unit 1. Renderer-neutral emphasis
- [x] selected는 primary, 직접 연결 node는 neighbor, 그 외는 muted다.
- [x] 선택이 없으면 모든 node/edge는 normal이다.
- [x] dangling edge는 기존 fail-closed mapper 규칙을 유지한다.
### Functional Unit 2. Sigma presentation
- [x] primary/neighbor 연결은 높은 z-index와 읽을 수 있는 색을 사용한다.
- [x] muted node/edge는 삭제하지 않고 낮은 대비로 남긴다.
- [x] selected/center/neighbor만 forceLabel하며 일반 label은 threshold로 제어한다.

## 5. Architecture Notes
- [x] emphasis는 pure presentation model에서 계산하고 vendor mapper가 시각 속성으로 변환한다.
- [x] React, controller, domain에 Sigma 타입을 노출하지 않는다.

## 6. Configuration Rules
- [x] 새 설정이나 환경 조회를 추가하지 않는다.

## 7. Logging Requirements
- [x] emphasis와 label visibility를 로그에 기록하지 않는다.

## 8. State Machine Requirements
- [x] 별도 상태머신은 불필요하며 selection이라는 명시적 입력으로 결정적 model을 만든다.

## 9. TDD Plan
- [x] selected/neighbor/muted 및 no-selection model test를 먼저 작성한다.
- [x] Sigma node/edge attribute mapping test를 먼저 작성한다.

## 10. Implementation Checklist
- [x] 실패 테스트를 확인한다.
- [x] model과 mapper의 최소 구현을 작성한다.
- [x] 전체 회귀, build, visual gate, diff check를 실행한다.

## 11. Validation Checklist
- [x] local/global이 같은 model builder를 사용한다.
- [x] selected direct neighbor만 강조된다.
- [x] forceLabel 범위가 bounded하다.
- [x] 접근 가능한 semantic list는 시각 감쇠와 무관하게 전체 결과를 유지한다.

## 12. Completion Report
- [x] 변경 파일: renderer port/model, Sigma mapper와 unit tests를 갱신했다.
- [x] 검증 결과: focused 10/10, desktop 전체 395/395, build, Phase 015 visual baseline, validator 4/4, diff check를 통과했다.
- [x] 남은 gap: 문서 없음/연결 없음/필터 결과 없음 구분과 external kind advanced filter다.

## 13. Next Task Decision Hook
- [x] 강조가 통과했으므로 empty state 구분을 `task048`의 다음 우선순위로 선택한다.

## 14. Stop Conditions
- [ ] 강조 계산에 vendor runtime 조회가 필요하다.
- [ ] 접근성 목록에서 muted node를 제거해야 한다.
