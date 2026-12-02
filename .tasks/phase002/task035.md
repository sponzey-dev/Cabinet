# Task 035. ForceAtlas2 bounded worker layout adapter

## 1. Task Purpose

- [x] topology-aware layout을 primary interaction thread 밖에서 계산하는 replaceable adapter를 구현한다.
- [x] Phase 015 Phase 5의 generation, cancellation, reduced motion, timeout, disposal 요구에 기여한다.
- [x] 완료 후 layout promise는 bounded policy 안에서 settle하고 stale/cancelled worker가 위치를 적용할 수 없어야 한다.

## 2. Current Context

- [x] Task 034에서 Sigma renderer adapter가 production boundary와 tests를 통과했다.
- [x] ForceAtlas2 package는 continuous worker supervisor를 제공하며 start/stop/kill lifecycle을 가진다.
- [x] application port는 generation, seed, reduced motion, iteration limit과 positions result를 정의한다.
- [x] worker budget과 timeout을 명시적 request로 보강해야 한다.

## 3. Scope

### Included

- [x] layout request의 timeout을 명시하고 입력을 검증한다.
- [x] ForceAtlas2 supervisor를 생성, 시작, bounded settle, stop, read, kill하는 adapter를 구현한다.
- [x] matching generation cancel, replacement, reduced-motion, dispose를 구현한다.

### Excluded

- [x] React topology host와 renderer-layout orchestration은 다음 태스크로 분리한다.
- [x] 위치를 durable graph에 저장하지 않는다.
- [x] hand-written physics/layout algorithm을 만들지 않는다.

## 4. Functional Units

### Functional Unit 1. Bounded worker execution

- [x] 입력은 generation, nodes, edges, seed, reduced motion, iteration limit, timeout이다.
- [x] 출력은 같은 generation과 모든 node 위치를 가진 immutable result다.
- [x] invalid bounds, duplicate/dangling identity, missing worker output은 stable error로 실패한다.

### Functional Unit 2. Cancellation and replacement

- [x] 새 layout은 이전 active generation을 cancel하고 worker를 kill한다.
- [x] matching cancel은 promise를 stable cancellation error로 종료한다.
- [x] stale cancel은 현재 worker를 건드리지 않는다.

### Functional Unit 3. Reduced motion and disposal

- [x] reduced motion은 worker animation 없이 deterministic staging positions를 즉시 반환한다.
- [x] dispose는 active timer/supervisor를 한 번만 정리한다.
- [x] dispose 이후 layout 요청은 stable error로 거부한다.

## 5. Architecture Notes

- [x] ForceAtlas2/Graphology는 presentation infrastructure adapter에만 import한다.
- [x] timer와 supervisor factory를 주입해 unit test에서 실제 Worker 없이 검증한다.
- [x] layout result는 renderer input이며 repository나 durable store를 호출하지 않는다.

## 6. Configuration Rules

- [x] timeout/iteration/seed/reduced-motion은 immutable request로 전달한다.
- [x] 환경 변수, hidden global, runtime mutation을 추가하지 않는다.

## 7. Logging Requirements

- [x] adapter에서 로그를 직접 출력하지 않는다.
- [x] cancellation/timeout/disposed는 stable error로 상위 상태머신에 반환한다.
- [x] node keys와 positions를 로그 payload로 만들지 않는다.

## 8. State Machine Requirements

- [x] 내부 상태는 `Ready | Running(generation) | Disposed`로 제한한다.
- [x] running replacement와 cancel은 supervisor kill 후 terminal rejection을 만든다.
- [x] completion 후 active generation/timer/supervisor 참조를 제거한다.

## 9. TDD Plan

- [x] successful bounded result와 exact lifecycle test를 먼저 작성한다.
- [x] replacement, stale cancel, matching cancel, reduced-motion, dispose tests를 작성한다.
- [x] 최소 adapter 구현 후 build와 local desktop gate를 실행한다.

## 10. Implementation Checklist

- [x] failing tests를 작성하고 확인한다.
- [x] port timeout contract와 fake supervisor/scheduler를 정의한다.
- [x] production ForceAtlas2 supervisor factory를 구현한다.
- [x] validation, lifecycle, tests, build, local gate를 완료한다.

## 11. Validation Checklist

- [x] worker supervisor start/stop/kill 순서가 검증된다.
- [x] cancellation과 replacement promise가 매달리지 않는다.
- [x] stale generation이 current run을 취소하지 않는다.
- [x] reduced motion은 worker를 생성하지 않는다.
- [x] dispose 후 live timer/worker가 0이다.
- [x] desktop local tests가 통과한다.

## 12. Completion Report

- [x] layout port에 explicit timeout을 추가하고 `forceatlas2_topology_layout_adapter.ts` 및 3개 lifecycle tests를 추가했다.
- [x] adapter tests 9건, desktop asset build, local desktop tests 366건이 통과했다.
- [x] 다음 범위는 renderer와 layout을 React visual host에 조립하고 semantic fallback을 유지하는 것이다.

## 13. Next Task Decision Hook

- [x] worker adapter가 녹색이므로 topology host orchestration Task 036을 생성한다.
- [x] cancellation/resource leak이 남지 않았다.

## 14. Stop Conditions

- [ ] worker package가 current bundler/WebView에서 로드되지 않는다.
- [ ] finite bounded lifecycle을 supervisor API로 구현할 수 없다.
