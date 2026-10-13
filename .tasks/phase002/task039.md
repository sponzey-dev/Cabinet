# Task 039. Topology layout reset pause and resume controls

## 1. Task Purpose

- [x] 사용자가 자동 layout을 명시적으로 초기화하고 일시정지하고 재개할 수 있게 한다.
- [x] layout 제어를 orchestrator generation/cancel 상태로 관리한다.
- [x] 텍스트 glyph camera controls를 Lucide icon과 tooltip이 있는 접근 가능한 controls로 교체한다.

## 2. Current Context

- [x] Task 038에서 10k layout 성능과 main-thread responsiveness를 검증했다.
- [x] topology lifecycle reducer에는 Paused 전이가 있지만 production orchestrator/UI에 연결되지 않았다.
- [x] zoom/fit은 동작하지만 `+`, `−`, `⌗` glyph를 직접 사용한다.
- [x] node drag/pin은 후속 태스크로 분리한다.

## 3. Scope

### Included

- [x] orchestrator에 reset, pause, resume 명령과 generation-safe semantics를 추가했다.
- [x] React host에 reset과 pause/resume controls 및 상태를 연결했다.
- [x] zoom, fit, reset, pause/resume controls를 icon, accessible name, tooltip으로 렌더했다.

### Excluded

- [x] node drag/pin과 durable position 저장은 다루지 않는다.
- [x] graph query/filter 정책을 변경하지 않는다.
- [x] layout 설정을 외부 config로 노출하지 않는다.

## 4. Functional Units

### Functional Unit 1. Orchestrator commands

- [x] pause는 current generation을 cancel하고 update의 새 layout 시작을 막는다.
- [x] resume은 최신 model에서 새 generation layout을 시작한다.
- [x] reset은 임시 position을 제거하고 deterministic seed layout을 다시 시작한 뒤 fit한다.

### Functional Unit 2. Accessible UI controls

- [x] pause/resume은 하나의 상태 기반 toggle command로 노출한다.
- [x] reset과 camera controls는 familiar icons, Korean aria-label, native tooltip을 가진다.
- [x] Initializing/Failed 상태에서는 layout controls를 실행할 수 없다.

### Functional Unit 3. State and disposal safety

- [x] pause 중 stale layout completion은 renderer를 갱신하지 않는다.
- [x] dispose 이후 reset/pause/resume은 stable error로 거부된다.
- [x] 50회 route 이탈 visual gate에서 worker/observer/canvas가 재생성되지 않는다.

## 5. Architecture Notes

- [x] layout 명령은 React가 port를 직접 호출하지 않고 orchestrator를 통한다.
- [x] temporary positions와 paused state는 presentation/session state이며 durable graph에 저장하지 않는다.
- [x] vendor-specific API를 React와 controller에 노출하지 않는다.

## 6. Configuration Rules

- [x] 기존 immutable layout policy를 사용한다.
- [x] 환경 변수, 설정 파일, runtime mutation을 추가하지 않는다.

## 7. Logging Requirements

- [x] reset/pause/resume 성공에 Product Log를 추가하지 않았다.
- [x] raw graph data 또는 camera coordinates를 console에 기록하지 않는다.
- [x] 개발 상태는 테스트 assertion으로 검증하고 production log에 포함하지 않는다.

## 8. State Machine Requirements

- [x] `Running -> Paused -> Running` 명시적 layout mode를 orchestrator command와 맞췄다.
- [x] reset은 새 generation이며 stale generation을 무효화한다.
- [x] dispose는 모든 interaction state의 terminal cleanup이다.

## 9. TDD Plan

- [x] fake layout/renderer로 pause cancel, paused update, resume generation, reset position 제거 테스트를 먼저 작성했다.
- [x] React static controls의 action identity, icon, label, disabled state 테스트를 먼저 작성했다.
- [x] 최소 구현 후 visual interaction과 전체 local gate를 실행했다.

## 10. Implementation Checklist

- [x] failing orchestrator command tests를 작성했다.
- [x] reset/pause/resume command를 최소 구현했다.
- [x] failing React action/icon tests를 작성했다.
- [x] React host controls와 action manifest를 연결했다.
- [x] browser visual interaction과 resource cleanup을 검증했다.
- [x] asset build와 전체 local desktop gate를 실행했다.

## 11. Validation Checklist

- [x] pause는 active layout을 cancel하고 stale update를 차단한다.
- [x] resume은 최신 model로 정확히 한 layout을 시작한다.
- [x] reset은 temporary positions를 제거하고 fit한다.
- [x] 모든 controls가 visible icon, Korean accessible name, tooltip을 가진다.
- [x] internal identity나 raw error가 UI/log에 노출되지 않는다.
- [x] 전체 local desktop gate 374개가 통과한다.

## 12. Completion Report

- [x] orchestrator, React host, action manifest, unit/static/visual tests를 변경했다.
- [x] Phase 015 visual report가 pause/resume/reset, 50회 disposal, 1024/1440 controls를 검증한다.
- [x] node drag/pin은 Task 040 범위로 남겼다.

## 13. Next Task Decision Hook

- [x] reset/pause/resume이 통과해 Task 040을 생성한다.
- [x] lifecycle cancellation 결함이 남지 않았다.

## 14. Stop Conditions

- [ ] layout adapter가 generation-safe cancel/resume을 지원하지 않는다.
- [ ] control semantics가 durable graph position 저장을 요구한다.
