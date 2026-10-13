# Task 028. Global topology progressive page accumulation

## 1. Task Purpose

- [x] 전역 topology의 `다음 관계 불러오기`가 기존 page를 버리지 않고 새 page를 누적하도록 한다.
- [x] `GRF-005`, `GRF-007`의 bounded progressive expansion과 truthful interaction 목표에 기여한다.
- [x] 완료 후 사용자는 page를 확장해도 이미 보던 node, edge, selection을 잃지 않고 마지막 cursor에서 더 보기 동작이 종료된다.

## 2. Current Context

- [x] Task 027은 backend composite keyset cursor와 page integrity를 고정했다.
- [x] `loadDesktopGlobalKnowledgeGraph`는 매 응답을 `applyDesktopGraphResult`에 전달해 이전 graph를 교체한다.
- [x] UI 버튼은 `globalCursor`만 바꿔 같은 load 경로를 호출하므로 progressive expansion이 실제로 동작하지 않는다.

## 3. Scope

### Included

- [x] global continuation 요청과 initial/reset 요청을 controller state에서 구분한다.
- [x] node/edge를 stable identity로 deduplicate하며 page를 누적한다.
- [x] selection, status, candidate count, next cursor와 endpoint integrity를 누적 결과에 맞게 갱신한다.

### Excluded

- [x] durable query/adapter를 변경하지 않는다.
- [x] renderer/layout dependency를 추가하지 않는다.
- [x] local graph loading과 projection repair state를 변경하지 않는다.

## 4. Functional Units

### Functional Unit 1. Continuation intent

- [x] global cursor가 없는 load는 새 query로 간주해 기존 page를 교체한다.
- [x] 현재 graph의 next cursor와 일치하는 continuation만 누적한다.
- [x] stale generation 또는 임의 cursor 응답은 기존 state를 오염시키지 않는다.

### Functional Unit 2. Deterministic merge

- [x] node와 edge를 opaque identity로 deduplicate한다.
- [x] identity가 같은 항목의 표현이 충돌하면 silent overwrite 대신 실패 상태를 반환한다.
- [x] 모든 edge endpoint가 merged node set에 존재하는지 검증한다.

### Functional Unit 3. Progressive presentation state

- [x] 기존 selection이 merged graph에 있으면 보존한다.
- [x] status는 어느 page라도 degraded면 degraded를 유지한다.
- [x] next cursor가 없으면 UI의 다음-page 버튼 조건이 사라진다.

## 5. Architecture Notes

- [x] page merge는 presentation controller의 순수 함수로 구현한다.
- [x] renderer와 transport는 pagination 판단을 하지 않는다.
- [x] opaque ID는 equality/callback에만 사용하고 label로 노출하지 않는다.
- [x] domain/usecase와 filesystem 경계는 변경하지 않는다.

## 6. Configuration Rules

- [x] 설정/환경 값을 추가하지 않는다.
- [x] controller query bounds는 기존 명시적 query state를 사용한다.
- [x] 런타임 설정 변경이나 전역 mutable cache를 만들지 않는다.

## 7. Logging Requirements

### Product Log

- [x] page 성공 로그를 추가하지 않는다. 기존 transport failure mapping을 유지한다.

### Field Debug Log

- [x] 추가하지 않는다. 필요 시 page count와 cursor 존재 여부만 허용한다.

### Development Log

- [x] console 출력으로 테스트를 대체하지 않는다.

## 8. State Machine Requirements

- [x] 기존 `Loading -> Ready | Empty | Stale | Failed` 상태를 유지한다.
- [x] continuation 여부는 cursor 계약으로 결정하고 boolean flag 조합을 추가하지 않는다.

## 9. TDD Plan

- [x] initial page 후 continuation page가 누적되지 않는 실패 테스트를 먼저 작성한다.
- [x] duplicate identity, degraded status, selection 보존, terminal cursor 테스트를 먼저 작성한다.
- [x] malformed continuation conflict와 stale generation 테스트를 작성한다.

## 10. Implementation Checklist

- [x] 실패하는 controller 테스트를 확인한다.
- [x] 순수 page merge와 conflict validation을 구현한다.
- [x] global loader에 continuation 조건을 연결한다.
- [x] controller/render/transport 회귀와 형식 검사를 실행한다.

## 11. Validation Checklist

- [x] 첫 page node가 다음 page 후 유지된다.
- [x] 중복 node/edge가 하나만 남는다.
- [x] dangling edge가 merged graph에 없다.
- [x] 마지막 page 후 next cursor가 없다.
- [x] label 대신 internal cursor/ID가 표시되지 않는다.
- [x] local graph와 repair 경로가 회귀하지 않는다.

## 12. Completion Report

- [x] continuation page가 기존 `doc-1`을 버리는 실패와 동일 ID의 다른 kind를 수용하는 실패를 먼저 확인했다. cursor 일치 시에만 순수 merge를 수행하고 conflict/dangling edge는 `GLOBAL_GRAPH_PAGE_CONFLICT`로 거부한다.
- [x] graph controller, global transport, exploration render, display presenter 회귀 33개가 통과했다. Phase 4에는 global filter 계약과 performance/freshness 증거가, Phase 5에는 renderer/layout 교체가 남았다.

## 13. Next Task Decision Hook

- [x] 계획의 다음 미충족 사용자 흐름을 코드와 테스트로 대조했다.
- [x] `task029.md`를 생성하고 즉시 실행한다.

## 14. Stop Conditions

- [ ] transport response가 stable identity를 제공하지 않는다.
- [ ] continuation과 reset을 현재 query 계약으로 구분할 수 없다.
- [ ] 누적 cap을 강제하려면 사용자 결정이 필요한 데이터 폐기 정책이 필요하다.
