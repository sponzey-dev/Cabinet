# 작업 047: 위치 보존 Timeline Renderer Visibility
Status: Completed

## 목표와 범위
- [x] timeline visibility를 node/edge key 제거 없이 renderer model의 hidden 속성으로 적용한다.
- [x] Sigma/Graphology runtime이 hidden node/edge를 그리지 않도록 mapping한다.
- [x] visibility-only update가 layout generation, position과 camera를 변경하지 않음을 검증한다.
- 제외: React timer/control, semantic accessibility filtering, preference 저장.

## 기능 단위
- [x] Projection: visible key 집합을 검증하고 모든 renderer node/edge에 hidden 값을 불변 적용한다.
- [x] Adapter: renderer port와 Sigma runtime graph가 node/edge hidden 속성을 전달한다.
- [x] Stability: orchestrator의 same-topology 판정이 hidden 변경에서 새 layout을 시작하지 않는다.

## 아키텍처와 정책
- [x] pure projection은 renderer presentation model만 받고 I/O, timer와 React state에 접근하지 않는다.
- [x] hidden node의 key와 position은 보존하고 edge는 timeline controller가 계산한 visibility만 따른다.
- [x] Sigma adapter 외 계층은 vendor hidden attribute를 알지 못한다.

## TDD와 검증
- [x] RED: projection module과 hidden runtime attribute 부재를 확인했다.
- [x] GREEN: port/projection/Sigma mapping의 최소 변경으로 집중 테스트를 통과시켰다.
- [x] REFACTOR: visibility key 검증을 공통 helper로 정리하고 인접 renderer 회귀를 재실행했다.
- [x] DOCS: 사용자 control 연결 전이므로 plan 구현 증거만 갱신했다.
- [x] REVIEW: node 삭제, layout restart, camera reset, hidden node interaction과 dangling edge가 없음을 확인했다.

## 결과
- 변경: immutable renderer visibility projection과 Sigma/Graphology hidden mapping을 추가했다.
- 테스트: timeline/renderer/Sigma/orchestrator 30/30 PASS; desktop asset build와 diff check PASS.
- 문서: .tasks/plan.md 구현 증거를 동기화했다.
- 위험/다음: React host는 visible semantic node만 접근성 목록에 제공하고 timer를 unmount 시 정리해야 한다.
