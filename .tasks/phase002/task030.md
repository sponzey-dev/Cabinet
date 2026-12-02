# Task 030. Global topology page-cap policy와 1,000-node 초기 범위

## 1. Task Purpose

- [x] local graph의 120-node UI cap을 global query에 재사용해 정상 projection page가 거부되는 문제를 제거한다.
- [x] Phase 4의 global initial 1,000-node cap, hard 10,000 loaded-node cap과 `PERF-001`, `GRF-005`에 기여한다.
- [x] 완료 후 global initial/continuation 요청은 전용 불변 policy를 사용하고 누적 graph가 10,000 nodes를 넘기 전에 명시적으로 중단한다.

## 2. Current Context

- [x] Task 027은 한 projection page를 부분 소비하고 cursor를 전진시키는 silent skip을 invalid-input으로 거부한다.
- [x] controller는 global 요청에도 local query state의 `nodeLimit=120`, `edgeLimit=240`, `projectionLimit=50`을 전달한다.
- [x] local projection은 최대 500 nodes일 수 있어 현재 global 기본 요청이 정상 projection을 거부할 수 있다.
- [x] Task 028은 page 누적을 구현했지만 loaded-session hard cap은 아직 없다.

## 3. Scope

### Included

- [x] global 전용 initial page policy를 명시적 상수/값 객체로 정의한다.
- [x] controller transport request가 projection/page bounds 2/1,000/2,000을 사용하게 한다.
- [x] accumulated global graph가 10,000 nodes 또는 정책 edge cap을 넘기면 stable non-retryable failure로 중단한다.

### Excluded

- [x] node-level cursor wire format을 추가하지 않는다.
- [x] durable graph schema를 변경하지 않는다.
- [x] renderer/layout 성능을 변경하지 않는다.

## 4. Functional Units

### Functional Unit 1. Explicit global query policy

- [x] projection page cap 2, node page cap 1,000, edge page cap 2,000을 controller-owned immutable policy로 사용한다.
- [x] transport query에 local cap을 전달하지 않는다.
- [x] policy 값은 환경이나 외부 파일에서 읽지 않는다.

### Functional Unit 2. Loaded-session hard cap

- [x] merge 전 unique node/edge 수를 계산한다.
- [x] unique node가 10,000 또는 edge가 20,000을 초과하면 `GLOBAL_GRAPH_SESSION_LIMIT_EXCEEDED`로 실패한다.
- [x] 실패 시 기존 graph와 selection을 보존하고 cursor를 임의 전진시키지 않는다.

### Functional Unit 3. Benchmark compatibility

- [x] benchmark는 500-node/2,000-edge standard global page와 10,000-node local stress projection을 구분한다.
- [x] 한 10,000-node local projection을 정상 standard page로 위장하지 않는다.
- [x] page query와 display projection 측정을 renderer/layout과 분리한다.

## 5. Architecture Notes

- [x] page/session bounds는 presentation/application input policy이며 domain identity를 변경하지 않는다.
- [x] backend usecase는 요청 cap 안에 page 전체가 들어오는지 계속 검증한다.
- [x] UI merge는 hard cap을 검증하지만 durable truth를 변경하지 않는다.
- [x] 환경/파일 I/O를 추가하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정 파일과 환경 값을 추가하지 않는다.
- [x] policy는 module-local immutable object로 선언하고 request마다 명시적으로 전달한다.
- [x] runtime 중간 변경과 hidden global mutable state를 금지한다.

## 7. Logging Requirements

### Product Log

- [x] 정상 page 로그를 추가하지 않는다. session cap은 stable UI error만 반환한다.

### Field Debug Log

- [x] 추가하지 않는다. 필요 시 node/edge count bucket만 허용한다.

### Development Log

- [x] benchmark 결과는 명시적 benchmark output이며 production log가 아니다.

## 8. State Machine Requirements

- [x] session cap은 `Loading -> Failed` 전이며 기존 graph는 read-only로 보존한다.
- [x] retry로 같은 cursor를 반복할 수 있으므로 cursor를 전진시키지 않는다.

## 9. TDD Plan

- [x] global request가 2/1,000/2,000을 전달하지 않는 실패 테스트를 먼저 작성한다.
- [x] 10,001 unique node continuation을 거부하고 기존 graph를 보존하는 테스트를 먼저 작성한다.
- [x] terminal cursor와 filter reset 회귀를 실행한다.

## 10. Implementation Checklist

- [x] 실패 테스트를 확인한다.
- [x] immutable global page/session policy를 구현한다.
- [x] loader request와 merge cap을 연결한다.
- [x] benchmark fixture 의미를 정리한다.
- [x] controller/transport/native benchmark 회귀와 형식 검사를 실행한다.

## 11. Validation Checklist

- [x] global request가 local 120/240 cap을 사용하지 않는다.
- [x] standard page는 최대 1,000 nodes다.
- [x] loaded session은 최대 10,000 unique nodes다.
- [x] cap 실패 시 기존 graph와 selection이 유지된다.
- [x] cursor가 조용히 건너뛰지 않는다.
- [x] 외부 설정/로그/계층 정책을 위반하지 않는다.

## 12. Completion Report

- [x] 50/120/240 request와 10,001-node merge가 먼저 실패했다. 불변 2/1,000/2,000 page policy와 10,000/20,000 session hard cap을 적용했다.
- [x] UI 관련 35개 테스트가 통과했다. 10,000-document native benchmark는 오류 0건이며 p95가 global 4.54ms, local 19.31ms, asset 41.75ms, search 72.72ms로 모두 300ms 이내였다. current pointer 대비 global freshness와 renderer 범위가 남았다.

## 13. Next Task Decision Hook

- [x] 계획의 다음 미충족 기준을 평가했다.
- [x] `task031.md`를 생성하고 즉시 실행한다.

## 14. Stop Conditions

- [ ] 실제 local projection이 1,000-node page에도 들어오지 않는다.
- [ ] current cursor 계약으로 bounded page를 만들 수 없다.
- [ ] hard cap 이후 데이터 폐기 정책에 사용자 결정이 필요하다.
