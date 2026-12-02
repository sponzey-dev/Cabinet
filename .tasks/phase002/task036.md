# Task 036. React topology visual host orchestration and semantic fallback

## 1. Task Purpose

- [x] 승인 renderer와 worker layout을 실제 Graph route의 visual host에 조립한다.
- [x] hand-written circular SVG 경로를 제거하면서 keyboard/assistive semantic navigation을 유지한다.
- [x] 완료 후 실제 graph route가 Sigma host, ForceAtlas2 positions, controller selection/navigation, explicit renderer fallback을 사용해야 한다.

## 2. Current Context

- [x] Task 034 renderer adapter와 Task 035 worker adapter가 build/local gate를 통과했다.
- [x] 현재 Graph route는 `graphPosition` circular coordinates와 SVG line, absolute DOM node를 사용한다.
- [x] controller는 authoritative safe labels, selection, local/global query state를 제공한다.
- [x] static rendering tests와 packaged smoke는 semantic node actions를 요구한다.

## 3. Scope

### Included

- [x] graph DTO를 renderer-neutral model로 변환하고 layout positions를 model update에 적용한다.
- [x] mount/update/resize/select/activate/zoom/fit/dispose를 orchestration class와 React host로 연결한다.
- [x] accelerated host 실패 시 blank surface 대신 semantic node list와 user-facing failure 상태를 유지한다.

### Excluded

- [x] graph query/native schema를 변경하지 않는다.
- [x] Canvas renderer를 Sigma로 변경하지 않는다.
- [x] renderer 좌표를 durable store에 저장하지 않는다.

## 4. Functional Units

### Functional Unit 1. Model and orchestration

- [x] safe display graph, selected node, center identity를 renderer model로 변환한다.
- [x] layout result generation이 current일 때만 renderer model positions를 적용한다.
- [x] update와 dispose는 이전 layout/renderer resources를 취소한다.

### Functional Unit 2. React visual host

- [x] real browser host ref에 production renderer/layout adapter를 mount한다.
- [x] resize, zoom, fit, node select/activate를 application callbacks로 연결한다.
- [x] route unmount에서 listener, observer, renderer, worker를 모두 dispose한다.

### Functional Unit 3. Semantic fallback

- [x] 모든 visible node를 safe label과 kind를 가진 keyboard button list로 유지한다.
- [x] visual initialization/layout failure를 user-facing Korean 상태로 표시한다.
- [x] semantic selection과 open action은 accelerated renderer 상태와 무관하게 동작한다.

## 5. Architecture Notes

- [x] React component는 adapter composition만 수행하고 query/repository를 호출하지 않는다.
- [x] orchestration class는 injected renderer/layout ports로 test한다.
- [x] Sigma/ForceAtlas vendor imports는 production adapter에만 남긴다.
- [x] presentation model에 position은 optional replaceable state이며 graph truth가 아니다.

## 6. Configuration Rules

- [x] layout policy는 immutable in-code defaults와 explicit reduced-motion input으로 전달한다.
- [x] environment/config file/runtime setting을 추가하지 않는다.

## 7. Logging Requirements

- [x] UI는 raw error를 표시하거나 console에 graph payload를 출력하지 않는다.
- [x] failure는 stable renderer error state로만 mapping한다.
- [x] Product/Field Debug logging wiring은 controller policy task 전까지 추가하지 않는다.

## 8. State Machine Requirements

- [x] renderer lifecycle reducer의 generation과 host orchestration generation을 일치시킨다.
- [x] stale layout completion은 renderer update를 수행하지 않는다.
- [x] failure에서도 semantic fallback은 terminal blank 상태가 아니다.

## 9. TDD Plan

- [x] model mapping, generation rejection, event, resize, dispose orchestration tests를 먼저 작성한다.
- [x] React static semantic fallback/host/action tests를 먼저 보강한다.
- [x] 최소 integration 후 unit, render, packaged asset build, local gate를 실행한다.

## 10. Implementation Checklist

- [x] failing orchestration/render tests를 작성하고 확인한다.
- [x] optional layout positions와 orchestrator를 구현한다.
- [x] React host를 Graph route에 연결하고 circular SVG renderer를 제거한다.
- [x] CSS, action manifest, packaged smoke compatibility를 검증한다.
- [x] build와 local desktop gate를 실행한다.

## 11. Validation Checklist

- [x] `graphPosition` circular renderer가 production route에서 제거된다.
- [x] renderer/layout ports만 orchestration에 주입된다.
- [x] stale generation과 unmount 이후 update가 없다.
- [x] semantic node labels/actions에 internal ID/filename/path가 보이지 않는다.
- [x] renderer failure가 blank 화면을 만들지 않는다.
- [x] desktop asset build와 local tests가 통과한다.

## 12. Completion Report

- [x] `topology_visual_orchestrator.ts`, `react_topology_visual_host.ts`, `react_exploration_surfaces.ts`, `sigma_topology_renderer_adapter.ts`, 관련 CSS와 테스트를 변경했다.
- [x] renderer/layout orchestration 2개와 Graph route integration 27개를 포함해 전체 desktop test 369개가 모두 통과했다.
- [x] `node scripts/build_desktop_assets.mjs`와 대상 파일 `git diff --check`가 통과했다.
- [x] 실제 브라우저/WebView의 nonblank canvas, viewport별 겹침, 반복 route 전환 누수는 Task 037에서 검증하도록 남겼다.

## 13. Next Task Decision Hook

- [x] host integration이 녹색이므로 real browser/WebView nonblank interaction evidence를 Task 037로 생성한다.
- [x] 자동 테스트에서 fallback 또는 disposal 실패가 남지 않았다.

## 14. Stop Conditions

- [ ] React composition 구조가 host lifecycle을 안전하게 소유할 수 없다.
- [ ] packaged build가 worker 또는 WebGL bundle을 로드하지 못한다.
