# Task 037. Accelerated topology visual and lifecycle evidence

## 1. Task Purpose

- [x] 실제 브라우저에서 Sigma WebGL topology가 비어 있지 않게 렌더링되는지 검증한다.
- [x] 선택, 확대/축소, 화면 맞춤과 semantic fallback이 같은 graph controller 상태를 사용하는지 검증한다.
- [x] 반복 route 전환과 unmount 이후 renderer, observer, worker가 잔존하지 않는다는 증거를 만든다.

## 2. Current Context

- [x] Task 036에서 Graph route의 circular SVG를 Sigma host와 ForceAtlas2 worker orchestration으로 교체했다.
- [x] unit/static render/asset build/local gate 369개 테스트가 통과했다.
- [x] WebGL canvas pixel, 실제 pointer interaction, viewport layout은 아직 자동 증거가 없다.
- [x] 현재 인증 범위는 macOS 개인용 로컬 데스크톱이며 타 OS와 서버 기능은 제외한다.

## 3. Scope

### Included

- [x] 실제 배포 자산을 사용하는 로컬 browser fixture에서 graph route를 연다.
- [x] 1440x900과 1024x768에서 canvas nonblank, controls visibility, semantic labels, node selection을 검증한다.
- [x] Graph와 다른 route를 50회 전환한 뒤 detached canvas/observer/worker 또는 중복 event callback이 없는지 검증한다.

### Excluded

- [x] node drag/pin, reset layout, pause/resume 기능은 구현하지 않는다.
- [x] 1k/5k/10k 성능 계측과 Document local graph 교체는 후속 태스크로 넘긴다.
- [x] Windows/Linux/Web/iOS/Android 인증을 수행하지 않는다.

## 4. Functional Units

### Functional Unit 1. Real renderer evidence

- [x] 입력은 production desktop bundle과 deterministic graph fixture다.
- [x] 출력은 WebGL canvas 존재와 renderer 표시/숨김 사이의 실제 pixel 차이다.
- [x] renderer가 Ready가 되고 노드와 엣지가 보이면 성공한다.
- [x] canvas가 blank이거나 failure banner만 나타나면 실패한다.

### Functional Unit 2. Interaction and responsive evidence

- [x] node selection 입력이 controller selection과 detail state를 변경한다.
- [x] zoom in과 fit 입력이 카메라 상태를 변경하고 controls를 숨기거나 레이아웃을 밀어내지 않는다.
- [x] 1440x900과 1024x768에서 toolbar, graph, semantic fallback의 shell overlap이 없다.
- [x] internal id, markdown filename, local path가 사용자-visible label에 노출되지 않는다.

### Functional Unit 3. Lifecycle repetition

- [x] Graph 진입/이탈 50회를 입력으로 수행한다.
- [x] 각 진입의 canvas 수가 최초 7개를 넘지 않고 이탈 후 canvas, worker, observer가 0개다.
- [x] detached canvas 누적, browser error, unhandled rejection이 없다.

## 5. Architecture Notes

- [x] 검증 harness는 presentation/adapter 경계를 관찰하며 domain/usecase를 변경하지 않는다.
- [x] graph fixture는 controller port 결과로 주입하고 UI에서 repository/filesystem을 직접 호출하지 않는다.
- [x] production vendor adapter를 사용하며 test-only renderer 구현을 visual evidence에 사용하지 않는다.
- [x] 계측 hook이 필요하면 development-only adapter seam으로 제한하고 production 기본 동작에서 제거한다.

## 6. Configuration Rules

- [x] 기존 production bundle과 deterministic in-memory fixture를 사용한다.
- [x] 새 환경 변수나 수동 설정 파일을 추가하지 않는다.
- [x] viewport와 반복 횟수는 test input으로 명시적으로 전달한다.

## 7. Logging Requirements

### Product Log

- [x] 이 검증만을 위해 Product Log를 추가하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 활성화하지 않으며 graph payload를 기록하지 않는다.

### Development Log

- [x] renderer lifecycle count와 browser error count를 test artifact로만 수집한다.
- [x] development evidence가 production 기본 UI나 배포 로그에 포함되지 않는다.

## 8. State Machine Requirements

- [x] `Initializing -> Ready -> Disposed` 전이를 실제 browser lifecycle에서 확인한다.
- [x] route 이탈 이후 canvas, worker, observer가 다시 생성되지 않는지 확인한다.
- [x] interaction 검증은 reducer 상태를 우회하는 production DOM-local boolean을 추가하지 않는다.

## 9. TDD Plan

- [x] 제거된 `.graph-node`를 기다리는 기존 visual smoke 실패를 먼저 확인했다.
- [x] production bundle fixture와 renderer visible/hidden pixel-difference assertion을 작성했다.
- [x] select/zoom/fit와 두 viewport assertion을 작성했다.
- [x] 50회 lifecycle repetition assertion을 작성했다.
- [x] harness의 GPU 강제 비활성화와 stale selector만 수정하고 production renderer 코드는 변경하지 않았다.
- [x] 수정 후 대상 테스트, asset build, 전체 local desktop gate를 다시 실행했다.

## 10. Implementation Checklist

- [x] 기존 Phase 012/015 visual baseline 경로를 재사용했다.
- [x] production bundle을 로컬 Headless Chrome에서 실행했다.
- [x] 26,098개 renderer signal pixel과 `Ready` 상태를 검증했다.
- [x] `Design Decisions` 선택, 125% 확대, 100% fit 동작을 검증했다.
- [x] 1024x768과 1440x900 screenshot 및 shell overlap 0을 검증했다.
- [x] 50회 route 전환과 browser error/unhandled rejection 0을 검증했다.
- [x] stale selector와 WebGL을 막던 test Chrome flag를 최소 수정했다.
- [x] 전체 local desktop gate 369개를 실행했다.

## 11. Validation Checklist

- [x] WebGL canvas가 실제 노드/엣지 signal pixel을 가진다.
- [x] semantic list가 renderer와 함께 유지되고 선택 동작을 수행한다.
- [x] 선택과 camera controls가 controller/orchestrator를 통해 동작한다.
- [x] 1440x900과 1024x768에서 primary controls와 shell이 겹치지 않는다.
- [x] 50회 route 전환 후 resource 누적이 없다.
- [x] browser error와 출력 artifact에 raw graph payload, filename/path가 없다.
- [x] asset build, visual validator 4개, 전체 local desktop tests 369개가 통과한다.

## 12. Completion Report

- [x] production `apps/desktop/dist` fixture를 1024x768, 1280x800, 1440x900, 1728x1117에서 실행했고 1024/1440 증거를 release report에 고정했다.
- [x] `.tasks/release/attachment-topology-visual-baseline.json`에 renderer canvas 7개, signal pixel 26,098개, 50회 전환, resource/error 0 결과를 기록했다.
- [x] `run_exploration_visual_evidence.mjs`, Phase 015 validator/runner/tests를 수정했고 build, 4개 validator test, 369개 local test, `git diff --check`가 통과했다.
- [x] 1k/5k/10k 성능과 editor responsiveness, reset/pause/drag/pin은 후속 작업이다.

## 13. Next Task Decision Hook

- [x] visual/lifecycle gate가 녹색이므로 Task 038을 생성한다.
- [x] renderer 결함은 남지 않았고 local decorative map은 Phase 6 범위로 명시했다.

## 14. Stop Conditions

- [ ] production bundle을 실행할 browser/WebView 검증 환경을 사용할 수 없다.
- [ ] WebGL 자체가 현재 환경에서 지원되지 않아 실제 renderer 결과를 판정할 수 없다.
- [ ] 재현에 사용자 데이터나 외부 서비스가 필수다.
