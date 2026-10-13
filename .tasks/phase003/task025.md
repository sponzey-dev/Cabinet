# Task 025. Canvas catalog native boundary와 transport

## 1. Task Purpose
- [x] durable Canvas catalog/selection을 native command와 typed desktop transport에 연결한다.
- [x] `CANVAS-001`~`CANVAS-003`의 UI 연결 전 마지막 boundary를 완성한다.
- [x] 완료 후 React controller가 hard-coded Canvas identity 없이 initial catalog를 load하고 선택을 저장할 수 있어야 한다.

## 2. Current Context
- [x] task023은 initial selection usecase를 정의했다.
- [x] task024는 workspace catalog와 last-selection durable adapter를 구현했다.
- [x] 현재 Tauri canvas transport는 aggregate mutation만 제공하고 catalog command가 없다.
- [x] Canvas identity는 DTO callback payload에만 허용하고 visible title로 사용하지 않는다.

## 3. Scope
### Included
- [x] active Canvas 선택을 검증하고 durable selection port에 저장하는 유스케이스를 추가한다.
- [x] native initial catalog query와 select command DTO/runtime을 추가한다.
- [x] TypeScript transport가 DTO를 fail-closed로 parsing한다.
### Excluded
- [x] React picker/shell route 변경은 task026으로 넘긴다.
- [x] create/rename/archive mutation UI를 변경하지 않는다.
- [x] catalog pagination UI와 multi-tab을 추가하지 않는다.

## 4. Functional Units
### Functional Unit 1
- [x] selection input workspace/canvas/limit을 검증한다.
- [x] missing 또는 archived Canvas 선택을 거부하고 write를 수행하지 않는다.
- [x] active Canvas만 last-selection port에 저장한다.
### Functional Unit 2
- [x] native query는 entries, selected identity와 source를 camelCase safe DTO로 반환한다.
- [x] native select는 selected identity와 안정적인 error/retryable만 반환한다.
- [x] filesystem adapter는 runtime composition 내부에만 생성한다.
### Functional Unit 3
- [x] TS transport는 catalog 배열, lifecycle, revision과 source를 검증한다.
- [x] path/content/checksum 등 금지 키가 있거나 identity가 불일치하면 bridge failure로 거부한다.
- [x] command 이름과 payload casing을 contract test로 고정한다.

## 5. Architecture Notes
- [x] React -> typed transport -> Tauri adapter -> usecase -> ports 방향을 유지한다.
- [x] native runtime은 selection domain rule을 재구현하지 않는다.
- [x] DTO mapper 외부에 filesystem/JSON parsing을 누출하지 않는다.

## 6. Configuration Rules
- [x] catalog limit은 request의 bounded integer이며 native maximum을 초과하면 거부한다.
- [x] 환경 조회와 runtime 설정 변경이 없다.

## 7. Logging Requirements
### Product Log
- [x] query와 local navigation preference에 Product Log를 추가하지 않는다.
### Field Debug Log
- [x] Field Debug Log를 추가하지 않는다.
### Development Log
- [x] DTO 원문과 identity/path dump를 추가하지 않는다.

## 8. State Machine Requirements
- [x] native query/select는 단일 command라 별도 상태머신이 필요 없다.
- [x] Loading/Ready/Empty/Failed UI 상태는 task026 controller에서 구현한다.

## 9. TDD Plan
- [x] select active/missing/archived/write failure 유스케이스 테스트를 먼저 작성한다.
- [x] native response/corruption/limit tests를 먼저 작성한다.
- [x] TS transport valid/malformed/error tests를 먼저 작성한다.
- [x] 최소 구현 후 Rust/Node focused tests를 실행한다.

## 10. Implementation Checklist
- [x] 실패 테스트를 확인한다.
- [x] select usecase와 stable errors를 구현한다.
- [x] native runtime/commands/registration을 구현한다.
- [x] TS transport와 contract tests를 구현한다.
- [x] 관련 tests와 `git diff --check`를 실행한다.

## 11. Validation Checklist
- [x] archived/missing 선택이 durable write를 만들지 않는다.
- [x] DTO에 path/checksum/content가 없다.
- [x] native/TS 양쪽 limit과 enum validation이 일치한다.
- [x] 환경/전역 상태/숨겨진 I/O가 없다.
- [x] existing Canvas mutation transport가 회귀하지 않는다.

## 12. Completion Report
- [x] `SelectCanvasUsecase`, durable catalog/selection runtime, 두 Tauri command와 fail-closed TypeScript transport를 구현했다.
- [x] `cargo test -p cabinet-usecases --test canvas_catalog_tests` 6개, adapter 8개, native runtime/registration 3개가 통과했다.
- [x] `cargo check -p cabinet-desktop-shell --bin cabinet-desktop-shell`과 Canvas transport Node 테스트 8개가 통과했다.
- [x] React 후속 계약은 `Loading | Ready | Empty | Failed`, exact selection persistence와 visible title-only presentation이다.

## 13. Next Task Decision Hook
- [x] 완료 후 hard-coded `default-canvas` route 제거와 Canvas picker UI를 task026으로 선정한다.
- [x] Phase 5가 미완료이므로 task026을 생성하고 실행한다.

## 14. Stop Conditions
- [ ] native command 등록 구조가 catalog query를 안전하게 수용하지 못한다.
- [ ] visible DTO에서 내부 identity를 제거할 수 없는 UI 의존이 발견된다.
- [ ] selection persistence 정책이 archive lifecycle과 충돌한다.
