# Task 051. 캔버스 시작 복구 relation budget 정상화

## 1. Task Purpose
- [x] 대규모 text-card 캔버스가 토폴로지에 투영할 관계가 없을 때 시작 복구에 실패하지 않게 한다.
- [x] Phase 7의 workspace/native/performance 전체 회귀 gate를 다시 통과시킨다.
- [x] 자동 gate 통과 후 실제 macOS file dialog 수동 gate만 남았는지 판정한다. 전체 재검증에서 별도 global graph fixture isolation 결함이 발견되어 Task 052로 넘겼다.

## 2. Current Context
- [x] Task 050의 focused, packaged, visual, security, query 성능 gate는 통과했다.
- [x] `cargo test --workspace --all-targets`에서 2,000 node/4,000 edge 캔버스가 `CANVAS_GRAPH_STARTUP_RECOVERY_FAILED`로 실패했다.
- [x] 캔버스 전체 edge 수를 topology projection relation 한도로 사용해 text-only edge가 잘못 거부되는 원인을 확인했다.

## 3. Scope
### Included
- [x] topology에 투영 가능한 캔버스 edge만 relation budget에 포함한다.
- [x] relation limit 초과 거부 계약은 실제 투영 관계에 대해 유지한다.
- [x] focused 성능과 전체 workspace 회귀를 재실행한다.
### Excluded
- [x] 캔버스 저장 형식, topology renderer, UI 동작을 변경하지 않는다.
- [x] relation limit 자체를 외부 설정이나 runtime mutable 값으로 만들지 않는다.

## 4. Functional Units
### Functional Unit 1
- [x] text-card끼리의 edge는 topology projection에서 skipped로 집계한다.
- [x] 입력은 current canvas record이며 출력은 empty durable projection batch와 skipped count다.
- [x] graph-eligible edge가 policy 한도를 넘으면 기존 stable error를 유지한다.
### Functional Unit 2
- [x] startup recovery가 대규모 text-only canvas를 처리하고 bounded viewport query를 허용한다.
- [x] 2,000 node/4,000 edge fixture의 query p95가 300ms 미만이어야 한다.

## 5. Architecture Notes
- [x] relation eligibility와 budget 판단은 usecase에 유지하고 desktop runtime은 이를 조합한다.
- [x] filesystem은 durable repository adapter에서만 접근한다.
- [x] domain, port, 저장 schema와 UI 타입은 변경하지 않는다.

## 6. Configuration Rules
- [x] 기존 immutable `CanvasGraphProjectionPolicy`를 사용한다.
- [x] 환경 변수, 외부 설정 파일, runtime 재설정을 추가하지 않는다.

## 7. Logging Requirements
- [x] Product Log를 추가하지 않는다. 기존 stable startup recovery error contract를 유지한다.
- [x] Field Debug Log와 Development Log를 추가하지 않는다.

## 8. State Machine Requirements
- [x] 새 상태머신은 필요하지 않다. startup recovery의 성공/실패 계약만 바로잡는다.

## 9. TDD Plan
- [x] policy보다 많은 text-only edge가 성공해야 하는 usecase 테스트를 먼저 작성하고 `RelationLimitExceeded` 실패를 확인했다.
- [x] 최소 구현 후 usecase 4/4와 native canvas performance 1/1 통과를 확인했다.
- [x] 전체 workspace all-target 회귀를 실행해 캔버스 성능 회귀 통과를 확인했다. 후속 실행에서 별도 global graph fixture isolation 결함을 발견했다.

## 10. Implementation Checklist
- [x] 실패 테스트를 먼저 작성하고 실패 이유를 기록했다.
- [x] raw canvas edge 선검사를 제거하고 graph-eligible edge에만 bounded counter를 적용했다.
- [x] 기존 graph-eligible over-limit 테스트가 계속 통과하는지 확인했다.
- [x] 전체 Rust gate에서 캔버스 회귀는 통과했으며 별도 테스트 격리 결함을 Task 052로 분리했다. desktop/package/visual/security는 Task 050 증거가 통과 상태다.

## 11. Validation Checklist
- [x] text-only edge는 skipped count에 포함되고 topology relation budget을 소비하지 않는다.
- [x] 실제 document/asset/external graph relation은 policy 한도를 초과할 수 없다.
- [x] 대규모 캔버스의 bounded native query가 300ms 미만이다.
- [x] 이 태스크가 소유한 캔버스 usecase와 native performance gate가 통과한다.

## 12. Completion Report
- [x] 수정 파일: `crates/cabinet-usecases/src/canvas_graph_projection.rs`, `crates/cabinet-usecases/tests/canvas_graph_projection_tests.rs`.
- [x] 실패 관찰: focused test가 `RelationLimitExceeded`, workspace gate가 `CANVAS_GRAPH_STARTUP_RECOVERY_FAILED`로 실패했다.
- [x] focused 검증: usecase 4/4, native canvas performance 1/1 통과.
- [x] 전체 회귀 재실행에서 `canvas_performance_tests`는 통과했다. 이후 `global_graph_runtime_tests`의 PID+clock 임시 경로 충돌을 독립 결함으로 확인했다.

## 13. Next Task Decision Hook
- [ ] 전체 자동 gate가 통과하면 새 기능 태스크를 만들지 않고 수동 file-dialog gate를 보고한다.
- [x] 다른 자동 gate 실패 원인 하나를 Task 052로 분리했다.

## 14. Stop Conditions
- [ ] 실제 macOS file dialog를 사람이 확인해야 하는 release candidate gate에 도달한다.
