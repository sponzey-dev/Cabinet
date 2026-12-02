# Task 038. Topology scale budget and editor responsiveness

## 1. Task Purpose

- [x] 1k, 5k, 10k 노드 topology의 model mapping, worker layout, renderer update 비용을 재현 가능한 budget으로 고정한다.
- [x] 대규모 global layout 중에도 document editor 입력 처리 경로가 막히지 않는지 검증한다.
- [x] 용량 또는 시간 budget을 넘으면 fail-closed finding을 반환하는 validator를 구현한다.

## 2. Current Context

- [x] Task 037은 실제 WebGL nonblank와 50회 lifecycle disposal을 검증했다.
- [x] 현재 adapter는 최대 10,000 nodes와 50,000 edges를 허용하고 worker layout을 사용한다.
- [x] 기존 query/render benchmark는 bounded graph query를 측정하지만 Sigma/ForceAtlas 대규모 adapter 비용은 측정하지 않는다.
- [x] Phase 5 완료에는 1k/5k/10k profile과 editor responsiveness 증거가 필요하다.

## 3. Scope

### Included

- [x] deterministic 1k/5k/10k topology fixture와 performance report validator를 만들었다.
- [x] model mapping p95와 production Sigma/ForceAtlas browser preparation 및 resource 정리를 측정했다.
- [x] layout 실행 중 editor input scheduling probe가 100ms budget 안에 실행되는지 검증했다.

### Excluded

- [x] global query/database p95는 기존 query benchmark를 유지한다.
- [x] node drag/pin/reset/pause controls는 이 태스크에서 구현하지 않는다.
- [x] 10k 초과 전체 vault 무제한 렌더링을 허용하지 않는다.

## 4. Functional Units

### Functional Unit 1. Deterministic scale profiles

- [x] 고정된 생성 규칙, node count, node당 2개 edge를 입력으로 safe renderer model을 생성한다.
- [x] 1k/5k/10k profile은 같은 topology와 identity order를 재현한다.
- [x] 기존 adapter의 dangling edge, duplicate identity, 10k/50k cap 검증을 유지한다.

### Functional Unit 2. Performance and capacity gate

- [x] 각 profile의 mapping과 browser renderer preparation, worker-layout input delay를 구분해 측정한다.
- [x] warmup 3회, mapping 표본 30개, 비민감 runtime 요약, nearest-rank p95를 기록한다.
- [x] budget 초과는 stable finding으로 실패하며 통과로 숨기지 않는다.

### Functional Unit 3. Editor responsiveness probe

- [x] 각 profile의 layout 시작 직후 main-thread input callback을 예약한다.
- [x] worker가 실행되는 동안 callback 지연이 100ms 이내인지 측정한다.
- [x] layout settle 및 dispose 후 worker와 renderer canvas가 잔존하지 않는지 harness가 검증한다.

## 5. Architecture Notes

- [x] fixture와 metric collector는 development/test 경계에 두었다.
- [x] domain/usecase는 renderer 규모나 vendor type에 의존하지 않는다.
- [x] production adapter는 renderer/layout ports 뒤에 유지한다.
- [x] report validator는 순수 함수이며 실제 benchmark는 monotonic performance clock을 경계에서 사용한다.

## 6. Configuration Rules

- [x] profile과 sample/budget은 immutable test policy로 고정했다.
- [x] 환경 변수나 외부 설정 파일을 runtime 중간에 읽지 않는다.
- [x] 사용자에게 renderer tuning을 필수 설정으로 노출하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] benchmark를 위해 Product Log를 추가하지 않았다.

### Field Debug Log

- [x] report는 node/edge count, duration, resource/error count만 포함하고 label/identity를 기록하지 않는다.

### Development Log

- [x] profile별 측정값은 `.tasks/release` artifact에만 기록하고 production 기본 빌드에는 포함하지 않는다.

## 8. State Machine Requirements

- [x] profile 실행 순서를 build, warmup, measurement, validation의 명시적 runner 단계로 고정했다.
- [x] layout은 기존 generation/cancel/dispose 전이를 사용하고 별도 production boolean 조합을 만들지 않는다.
- [x] timeout/capacity 또는 budget 초과는 stable finding/exception으로 종료한다.

## 9. TDD Plan

- [x] report validator의 missing profile, stale fingerprint, budget 초과 실패 테스트를 작성했다.
- [x] deterministic count/edge 계약을 report validation에 포함했다.
- [x] percentile과 fail-closed validation을 순수 테스트로 고정했다.
- [x] 실제 production adapters를 사용하는 browser benchmark를 실행했다.
- [x] 최초 실패가 renderer mount와 layout input을 합친 측정 오류임을 분리하고 production 코드는 변경하지 않았다.

## 10. Implementation Checklist

- [x] nearest-rank p95 계약을 재사용 가능한 순수 함수로 구현했다.
- [x] 1k/5k/10k deterministic profiles를 구현했다.
- [x] mapping, render preparation, layout input delay metric을 구분했다.
- [x] editor input scheduling probe를 구현했다.
- [x] capacity/budget finding validator를 구현했다.
- [x] actual benchmark report를 생성했다.
- [x] 대상 tests, asset build, 전체 local desktop gate를 실행했다.

## 11. Validation Checklist

- [x] 세 profile이 모두 누락 없이 측정된다.
- [x] 기존 adapter가 10k/50k cap 초과를 실행 전에 거부한다.
- [x] 실제 layout이 Worker 경계에서 실행된다.
- [x] 최대 editor input delay 28.2ms로 100ms budget을 만족한다.
- [x] settle/dispose 후 worker와 renderer canvas가 남지 않는다.
- [x] report에 raw title, internal identity, local path가 없다.
- [x] 전체 local desktop gate 372개가 통과한다.

## 12. Completion Report

- [x] 1k/2k edges mapping p95 0.630ms, browser ready 52.7ms, input 5.0ms를 기록했다.
- [x] 5k/10k edges mapping p95 3.512ms, browser ready 108.9ms, input 15.5ms를 기록했다.
- [x] 10k/20k edges mapping p95 5.671ms, browser ready 164.0ms, input 28.2ms를 기록했다.
- [x] `.tasks/release/topology-scale-budget.json`에 sample, p50/p95/max, runtime, error 0 결과를 기록했다.

## 13. Next Task Decision Hook

- [x] scale와 responsiveness gate가 통과해 reset/pause/resume interaction을 Task 039로 생성한다.
- [x] 10k profile이 budget 안이므로 progressive rendering 선행 태스크는 만들지 않는다.

## 14. Stop Conditions

- [ ] 현재 환경에서 worker 또는 WebGL production adapter를 실행할 수 없다.
- [ ] 재현 가능한 monotonic timing을 수집할 수 없다.
- [ ] budget 결정을 위해 사용자의 제품 정책 선택이 필요하다.
