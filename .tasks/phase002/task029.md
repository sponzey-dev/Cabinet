# Task 029. Global topology node-kind filter end-to-end contract

## 1. Task Purpose

- [x] 전역 topology의 `미해결 링크`와 `첨부 포함` 컨트롤이 실제 native query 결과를 변경하게 한다.
- [x] Phase 4의 node-kind filtering과 `GRF-005`, `GRF-007` 요구에 기여한다.
- [x] 완료 후 global filter 변경은 pagination을 처음부터 다시 시작하고 숨긴 kind에 연결된 edge도 함께 제거한다.

## 2. Current Context

- [x] local graph query는 `includeUnresolved`, `includeAssets`를 usecase까지 전달한다.
- [x] global controller는 같은 query state를 보유하지만 transport/native DTO/usecase는 filter를 전달하지 않는다.
- [x] UI에는 global scope에서도 두 filter control이 표시되어 사용자가 동작한다고 기대한다.
- [x] Task 028은 cursor page 누적을 구현했으므로 filter 변경 시 이전 page를 반드시 reset해야 한다.

## 3. Scope

### Included

- [x] global usecase input에 unresolved/attachment visibility를 명시한다.
- [x] desktop DTO와 TypeScript transport가 filter를 끝까지 전달한다.
- [x] filter 변경 시 cursor와 누적 graph를 reset하고 endpoint가 사라진 edge를 제거한다.

### Excluded

- [x] global direction/depth semantics를 추가하지 않는다.
- [x] renderer/layout을 변경하지 않는다.
- [x] document/attachment 표시 label 정책을 변경하지 않는다.

## 4. Functional Units

### Functional Unit 1. Usecase filtering

- [x] unresolved와 attachment node visibility를 input boolean으로 받는다.
- [x] document/external node는 현재 global 기본 정책에 따라 유지한다.
- [x] 숨겨진 node를 endpoint로 가진 edge는 반환하지 않는다.
- [x] candidate count는 filtering 전 후보 수를 유지한다.

### Functional Unit 2. Native and transport mapping

- [x] Rust request DTO와 TypeScript query/request에 동일한 camelCase 필드를 추가한다.
- [x] 누락/타입 오류 response/request를 fixture 기본값으로 추정하지 않는다.
- [x] local query 계약과 global query 계약을 혼합하지 않는다.

### Functional Unit 3. Filter reset

- [x] filter 변경은 `globalCursor`를 제거하고 기존 accumulated graph를 새 첫 page로 교체한다.
- [x] next-page 요청만 기존 page를 누적한다.
- [x] scope 전환과 filter 변경 후 stale cursor를 재사용하지 않는다.

## 5. Architecture Notes

- [x] filter 규칙은 global query usecase에 둔다.
- [x] DTO/transport는 명시적 값을 전달하고 비즈니스 필터를 재구현하지 않는다.
- [x] UI controller는 query reset/continuation만 관리한다.
- [x] filesystem과 platform bridge는 기존 adapter 경계를 유지한다.

## 6. Configuration Rules

- [x] 외부 설정을 추가하지 않는다.
- [x] filter는 request별 명시적 immutable input이다.
- [x] 환경 재조회나 global mutable preference를 만들지 않는다.

## 7. Logging Requirements

### Product Log

- [x] 성공 filter 로그를 추가하지 않는다.

### Field Debug Log

- [x] 추가하지 않는다. 필요 시 kind별 반환 count만 허용한다.

### Development Log

- [x] fixture count를 console log로 검증하지 않는다.

## 8. State Machine Requirements

- [x] filter change는 `Ready -> Loading -> Ready | Empty | Stale | Failed`의 새 query transition이다.
- [x] cursor continuation과 filter reset을 boolean flag가 아닌 query event 내용으로 구분한다.

## 9. TDD Plan

- [x] usecase에서 unresolved/attachment node와 incident edge가 제거되는 실패 테스트를 먼저 작성한다.
- [x] native DTO와 transport filter mapping 실패 테스트를 먼저 작성한다.
- [x] controller filter 변경 시 stale cursor/page가 유지되는 실패 테스트를 먼저 작성한다.

## 10. Implementation Checklist

- [x] 실패 테스트를 확인한다.
- [x] usecase input/filter를 최소 구현한다.
- [x] Rust DTO와 TypeScript transport/controller를 연결한다.
- [x] usecase/native/controller/render 회귀와 형식 검사를 실행한다.

## 11. Validation Checklist

- [x] hidden node kind가 response에 없다.
- [x] hidden node를 참조하는 dangling edge가 없다.
- [x] filter 변경 후 첫 page cursor semantics가 다시 시작된다.
- [x] safe labels와 selection 계약이 유지된다.
- [x] local graph filter 동작이 회귀하지 않는다.
- [x] 외부 설정/로그/상태 정책을 위반하지 않는다.

## 12. Completion Report

- [x] usecase constructor 부재, transport field 누락, filter 변경 후 stale cursor 유지 실패를 먼저 확인했다. boolean filter를 usecase까지 전달하고 hidden endpoint edge를 제거하며 filter/scope reset을 명시했다.
- [x] global/local usecase 8개, desktop global/Canvas/projection 17개, controller/transport/render 34개가 통과했고 benchmark binary가 컴파일됐다. local 120-node cap을 global에 재사용하는 page-cap 불일치와 performance/freshness/renderer 범위가 남았다.

## 13. Next Task Decision Hook

- [x] 계획의 다음 미충족 기준을 평가했다.
- [x] `task030.md`를 생성하고 즉시 실행한다.

## 14. Stop Conditions

- [ ] 기존 command wire format을 호환 가능하게 확장할 수 없다.
- [ ] filter가 durable projection 자체를 변경해야 한다.
- [ ] global node-kind 정책에 사용자 결정이 필수다.
