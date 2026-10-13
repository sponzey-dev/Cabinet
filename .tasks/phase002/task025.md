# Task 025. Desktop Canvas mutation과 local/global topology 연결

## 1. Task Purpose

- [x] 실제 Canvas 쓰기 결과를 relation projection에 반영하고 desktop graph query에 composite reader를 주입한다.
- [x] `.tasks/plan.md` Phase 4의 owning-usecase relation provenance를 제품 runtime에서 완성한다.
- [x] 완료 후 Canvas edge 생성/삭제/archive가 재시작 전후 local/global topology에 즉시 반영된다.

## 2. Current Context

- [x] Task 023/024는 Canvas 변환 usecase, durable relation store, composite graph adapter를 제공한다.
- [x] DesktopCanvasRuntime은 모든 mutation 후 최신 `CanvasRecord`를 보유하지만 relation projection을 호출하지 않는다.
- [x] Desktop local/global graph runtime은 아직 base durable graph store만 사용한다.
- [x] Canvas 저장과 relation projection은 서로 다른 원자 경계이므로 projection 실패는 recovery-required로 드러내야 한다.

## 3. Scope

### Included

- [x] Create/Rename/Recover/Archive/node/edge/geometry/viewport/arrange 성공 후 current Canvas record를 projection한다.
- [x] Desktop local/global graph runtime에 같은 composite store와 immutable source-limit policy를 조립한다.
- [x] edge 생성/삭제/archive 및 runtime restart 통합 테스트를 작성한다.

### Excluded

- [x] 시작 시 모든 Canvas를 스캔하는 복구는 다음 태스크로 넘긴다.
- [x] renderer/layout/UI control은 변경하지 않는다.
- [x] query usecase 계약은 변경하지 않는다.

## 4. Functional Units

### Functional Unit 1

- [x] 실제 write request만 projection side effect를 실행하고 Get/viewport query/arrange preview는 실행하지 않는다.
- [x] projection input은 request workspace와 성공한 current record를 명시적으로 전달한다.
- [x] relation limit은 Canvas mutation edge limit과 일치하는 불변 policy다.

### Functional Unit 2

- [x] projection 실패는 `CANVAS_GRAPH_PROJECTION_RECOVERY_REQUIRED` 계열 stable code로 실패 응답한다.
- [x] Canvas 저장 성공 사실을 숨기지 않도록 `recovery_required=true`와 retryability를 정확히 표시한다.
- [x] URL, text card, path, opaque ID를 Product Log payload에 추가하지 않는다.

### Functional Unit 3

- [x] local/global runtime은 base revision graph와 Canvas relation을 composite adapter로 조회한다.
- [x] ConnectEdge 후 `canvas_relation` edge가 나타나고 RemoveEdge/Archive 후 사라진다.
- [x] runtime 재생성 후에도 relation과 safe node labels가 유지된다.

## 5. Architecture Notes

- [x] Desktop runtime은 composition root/adapter 역할만 수행한다.
- [x] Canvas mapping 규칙을 desktop 코드에 복제하지 않고 usecase를 호출한다.
- [x] query usecase는 composite 구현체를 모르고 기존 port만 소비한다.
- [x] filesystem은 durable adapters 안에만 존재한다.

## 6. Configuration Rules

- [x] 환경 변수나 사용자 설정을 추가하지 않는다.
- [x] graph relation source limit과 edge limit은 constructor 내부 검증된 policy로 한 번 조립한다.
- [x] 실행 중 설정 재조회/변경을 금지한다.

## 7. Logging Requirements

### Product Log

- [x] 기존 Canvas mutation failure event에 stable projection error code만 기록한다.
- [x] document/asset/URL/text 원문은 기록하지 않는다.

### Field Debug Log

- [x] 추가하지 않는다. 후속 recovery 진단이 필요하면 count/revision match만 허용한다.

### Development Log

- [x] 통합 fixture 값은 테스트에만 둔다.

## 8. State Machine Requirements

- [x] write flow는 `CanvasPersisted -> RelationProjected | RecoveryRequired`로 명시한다.
- [x] 실패 후 성공으로 응답하거나 UI boolean flag로 숨기지 않는다.

## 9. TDD Plan

- [x] Canvas connect -> local/global `canvas_relation` 테스트를 먼저 작성한다.
- [x] remove/archive -> relation 제거 테스트를 먼저 작성한다.
- [x] runtime restart 유지 테스트를 먼저 작성한다.
- [x] 기존 Canvas runtime과 graph runtime 회귀를 실행한다.

## 10. Implementation Checklist

- [x] 실패하는 desktop integration test를 확인한다.
- [x] Canvas write-success projection hook과 error mapping을 구현한다.
- [x] local/global runtime composition을 composite store로 교체한다.
- [x] restart/remove/archive 경로를 통과시킨다.
- [x] targeted tests와 형식 검사를 실행한다.

## 11. Validation Checklist

- [x] query/preview request는 durable relation write를 만들지 않는다.
- [x] mutation revision과 relation source revision이 일치한다.
- [x] local/global response에 dangling edge가 없다.
- [x] Canvas archive 후 base document relations는 보존된다.
- [x] 내부 ID는 callback identity 외 표시 label로 사용되지 않는다.
- [x] 환경/로그/계층 정책을 위반하지 않는다.

## 12. Completion Report

- [x] Desktop write-success projection hook, stable graph projection errors, composite local/global composition과 end-to-end Canvas graph fixture를 추가했다. 최초 테스트는 Canvas 저장 후 topology edge가 없는 상태로 실패했다.
- [x] 전체 Canvas runtime 9개, local graph 5개, global graph 3개, document projection runtime 5개가 통과했고 test rustfmt와 `git diff --check`가 통과했다. Canvas 저장과 projection 사이 crash의 startup recovery는 다음 태스크로 남긴다.

## 13. Next Task Decision Hook

- [x] projection 누락/partial-index startup recovery를 평가했다.
- [x] `task026.md`를 생성하고 즉시 실행한다.

## 14. Stop Conditions

- [ ] mutation 성공 record를 projection usecase에 전달할 수 없다.
- [ ] composite query가 기존 local/global DTO 계약을 깨야 한다.
- [ ] projection 실패를 사용자에게 recovery-required로 표현할 수 없다.
