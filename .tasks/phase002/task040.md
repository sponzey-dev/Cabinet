# Task 040. Topology node drag and session pinning

## 1. Task Purpose

- [x] pointer로 node를 이동하고 현재 탐색 세션에서 위치를 pin할 수 있게 한다.
- [x] drag가 camera pan과 충돌하지 않고 layout completion이 pinned 위치를 덮어쓰지 않게 한다.
- [x] reset과 route disposal이 pinned presentation state를 명시적으로 제거하게 한다.

## 2. Current Context

- [x] Task 039에서 reset/pause/resume generation semantics가 구현되었다.
- [x] Sigma는 pointer pan/wheel/pinch를 기본 제공하지만 node drag event는 연결되지 않았다.
- [x] 위치는 durable graph truth가 아니라 presentation/session state여야 한다.

## 3. Scope

### Included

- [x] renderer-neutral node-position event와 optional pinned presentation field를 정의한다.
- [x] Sigma down/move/up events를 graph coordinates와 node-position event로 변환한다.
- [x] orchestrator가 dragged node를 pin하고 layout/reset/dispose와 일관되게 처리한다.

### Excluded

- [x] 위치를 DB, document, version history, settings에 저장하지 않는다.
- [x] touch 전용 custom gesture를 새로 구현하지 않는다; Sigma 기본 pinch를 유지한다.
- [x] multi-node selection/drag를 구현하지 않는다.

## 4. Functional Units

### Functional Unit 1. Renderer drag bridge

- [x] downNode는 camera 기본 동작을 막고 active drag identity를 설정한다.
- [x] moveBody는 viewport 좌표를 graph 좌표로 바꾸고 해당 node만 갱신한다.
- [x] upNode/upStage는 하나의 final position event를 발생시키고 drag state를 지운다.

### Functional Unit 2. Session pin policy

- [x] final position event는 node에 position과 pinned=true를 적용한다.
- [x] layout result는 pinned node position을 유지하고 다른 node만 갱신한다.
- [x] reset은 모든 position/pinned state를 제거한다.

### Functional Unit 3. Disposal and accessibility

- [x] dispose는 drag listeners와 active identity를 제거한다.
- [x] semantic list selection/open 동작은 drag 여부와 무관하게 유지한다.
- [x] drag-only 동작이 문서 열기나 내부 ID 표시를 추가하지 않는다.

## 5. Architecture Notes

- [x] pointer/Sigma API는 vendor adapter 안에만 둔다.
- [x] orchestrator는 renderer-neutral position event만 처리한다.
- [x] controller/usecase/domain/durable storage는 위치나 pin에 의존하지 않는다.

## 6. Configuration Rules

- [x] drag/pin에 환경 설정이나 외부 파일을 추가하지 않는다.
- [x] 좌표는 finite graph-space value로 검증한다.

## 7. Logging Requirements

- [x] drag 성공에 Product/Field Debug Log를 추가하지 않는다.
- [x] node identity와 좌표를 production console에 기록하지 않는다.

## 8. State Machine Requirements

- [x] drag는 `Idle -> Dragging(node) -> Pinned | Idle`로 표현한다.
- [x] dispose는 Dragging에서도 terminal Idle cleanup을 수행한다.
- [x] layout/reset generation과 drag state를 boolean 조합으로 추론하지 않는다.

## 9. TDD Plan

- [x] vendor runtime fake로 down/move/up coordinate/event 테스트를 먼저 작성한다.
- [x] orchestrator pinned merge/reset/dispose 테스트를 먼저 작성한다.
- [x] 실제 browser pointer drag와 visual position change를 검증한다.

## 10. Implementation Checklist

- [x] failing renderer drag contract tests를 작성한다.
- [x] failing orchestrator pin merge tests를 작성한다.
- [x] renderer-neutral event와 Sigma bridge를 구현한다.
- [x] orchestrator pin/reset policy를 구현한다.
- [x] browser drag, camera, disposal evidence를 실행한다.
- [x] asset build와 전체 local desktop gate를 실행한다.

## 11. Validation Checklist

- [x] node drag가 finite graph coordinate를 생성한다.
- [x] pinned node는 layout settle 후 같은 위치를 유지한다.
- [x] reset이 pin을 제거한다.
- [x] route disposal 후 drag callback/listener가 남지 않는다.
- [x] 전체 local desktop gate가 통과한다.

## 12. Completion Report

- [x] `topology_renderer_port.ts`, `sigma_topology_renderer_adapter.ts`, `topology_visual_orchestrator.ts`, React host와 관련 테스트에 renderer-neutral drag/pin 계약을 반영했다.
- [x] 당시 visual baseline 검증에서 실제 CDP pointer drag 108px, reset 완료, route 종료 후 canvas/worker/observer 0, browser error 0을 검증했다.
- [x] 데스크톱 테스트 375/375와 `node scripts/build_desktop_assets.mjs`, `git diff --check`가 통과해 Phase 5를 완료하고 Phase 6 local graph로 진행한다.

## 13. Next Task Decision Hook

- [x] drag/pin과 Phase 5 gate가 통과했으므로 document local graph replacement를 Task 041로 진행한다.
- [x] pointer/camera 충돌과 수명주기 누수가 남지 않았음을 실제 브라우저 evidence로 확인했다.

## 14. Stop Conditions

- [ ] Sigma coordinate conversion 또는 event cleanup을 adapter 경계에서 안전하게 구현할 수 없다.
- [ ] pin semantics가 durable 저장을 요구한다.
