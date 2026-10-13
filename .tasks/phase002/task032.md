# Task 032. Proven topology renderer/layout dependency gate

## 1. Task Purpose

- [x] hand-written circular layout을 대체할 maintained renderer/layout 후보를 동일 기준으로 평가하고 한 조합을 승인한다.
- [x] Phase 5의 `GRF-006` dependency gate와 replaceable adapter 목표에 기여한다.
- [x] 완료 후 승인 dependency, pinning, license, worker/lifecycle, fallback, rollback 근거가 기술 결정 문서와 adapter contract로 고정되어야 한다.

## 2. Current Context

- [x] UI는 hand-written `graphPosition` circular layout과 별도 DOM/SVG 좌표를 사용한다.
- [x] plan은 최소 두 maintained candidate, background layout, disposal, semantic fallback을 요구한다.
- [x] 현재 package에는 topology-specific renderer/layout dependency가 없다.
- [x] Task 031로 renderer에 전달할 authoritative bounded graph data는 준비됐다.

## 3. Scope

### Included

- [x] 최소 두 후보의 공식 license, maintenance, renderer, layout worker, lifecycle, accessibility/fallback 적합성을 비교한다.
- [x] 승인 조합과 정확한 version pin/rollback 조건을 `TECHNICAL_DECISIONS.md`에 기록한다.
- [x] application-owned renderer/layout adapter contract와 fake lifecycle test를 먼저 정의한다.

### Excluded

- [x] 이 태스크에서 전체 topology UI를 새 renderer로 교체하지 않는다.
- [x] durable graph/query schema를 변경하지 않는다.
- [x] hand-written physics/layout을 구현하지 않는다.

## 4. Functional Units

### Functional Unit 1. Candidate evidence

- [x] 후보 A와 B를 같은 matrix로 비교한다.
- [x] license, release/maintenance, 1,000-node suitability, worker/off-main-thread layout, WebView support, event/dispose API를 공식 출처로 확인한다.
- [x] accelerated renderer 실패 시 semantic DOM fallback을 유지할 수 있는지 판단한다.

### Functional Unit 2. Decision and dependency policy

- [x] 승인 dependency를 exact version으로 pin한다.
- [x] bundle/provenance/license와 transitive layout dependency를 기록한다.
- [x] rollback은 기존 semantic list와 old renderer를 feature-neutral fallback으로 유지하는 방식으로 정의한다.

### Functional Unit 3. Application-owned port

- [x] mount/update/resize/focus/fit/camera/events/dispose 입력과 출력을 framework-neutral TypeScript contract로 정의한다.
- [x] layout request에 generation, nodes, edges, seed, cancellation/dispose semantics를 포함한다.
- [x] fake adapter로 mount-update-dispose와 stale generation rejection을 테스트한다.

## 5. Architecture Notes

- [x] controller/application contract는 vendor type을 노출하지 않는다.
- [x] vendor renderer/layout은 presentation adapter에만 존재한다.
- [x] graph truth와 layout/camera state를 분리한다.
- [x] renderer가 document/asset repository를 직접 조회하지 않는다.

## 6. Configuration Rules

- [x] dependency 선택에 runtime 환경 설정을 추가하지 않는다.
- [x] reduced motion, seed, iteration bounds는 명시적 policy/input으로 전달한다.
- [x] runtime 중 vendor를 동적으로 교체하는 hidden config를 만들지 않는다.

## 7. Logging Requirements

### Product Log

- [x] dependency 평가 로그를 production에 추가하지 않는다.

### Field Debug Log

- [x] renderer failure 진단은 향후 adapter error code와 node/edge count bucket만 허용한다.

### Development Log

- [x] prototype timing은 benchmark evidence로만 기록하고 production default에 넣지 않는다.

## 8. State Machine Requirements

- [x] contract는 `Unmounted -> Initializing -> Ready -> LayingOut -> Stable | Failed -> Disposing -> Unmounted` 상태를 표현한다.
- [x] generation이 다른 layout completion은 상태를 변경하지 않는다.
- [x] dispose는 worker/listener/observer를 0으로 만든다.

## 9. TDD Plan

- [x] renderer lifecycle contract test를 먼저 작성한다.
- [x] stale layout generation과 idempotent dispose 테스트를 먼저 작성한다.
- [x] candidate prototype의 1,000-node nonblank/update/dispose 측정 기준을 정의한다.

## 10. Implementation Checklist

- [x] 공식 출처를 조사하고 matrix를 기록한다.
- [x] 실패하는 lifecycle contract tests를 확인한다.
- [x] vendor-neutral port/state reducer와 fake adapter를 구현한다.
- [x] 승인 dependency를 exact pin으로 추가한다.
- [x] tests, package lock, license/decision review를 실행한다.

## 11. Validation Checklist

- [x] application contract에 vendor type/import가 없다.
- [x] dispose 후 live resource count가 0이다.
- [x] stale generation completion이 무시된다.
- [x] semantic fallback이 dependency 없이 유지된다.
- [x] dependency license와 exact version이 기록된다.
- [x] 환경/로그/계층 정책을 위반하지 않는다.

## 12. Completion Report

- [x] Sigma 3.0.3 + Graphology 0.26.0 + ForceAtlas2 0.10.1을 승인하고 Cytoscape.js 3.34.0을 rollback 후보로 비교했다.
- [x] `TECHNICAL_DECISIONS.md`, package manifest/lock, renderer-neutral port와 lifecycle tests를 생성 또는 수정했다.
- [x] `npm ls sigma graphology graphology-layout-forceatlas2 --all`은 exact version을 확인했고 npm audit은 취약점 0건이었다.
- [x] `node --experimental-strip-types --test apps/desktop/tests/topology_renderer_port_tests.ts`: 3 passed, 0 failed.
- [x] 전체 desktop test glob은 topology tests를 포함해 359건 통과했지만 이전 attachment action manifest 누락 5건과 인자 기반 remote executable smoke 1건 때문에 2건 실패했다. 후속 Task 033에서 녹색 기준선을 복구한다.
- [x] 다음 production adapter integration은 baseline 복구 후 application-owned port를 구현하는 presentation adapter로 제한한다.

## 13. Next Task Decision Hook

- [x] 전체 테스트 기준선 복구를 production integration의 선행 태스크로 정의한다.
- [x] `task033.md`를 생성하고 즉시 실행한다.

## 14. Stop Conditions

- [ ] 후보 license가 배포 요구와 맞지 않는다.
- [ ] 두 후보 모두 background layout/dispose/fallback 요구를 충족하지 못한다.
- [ ] package 설치 또는 provenance 확인이 불가능하다.
