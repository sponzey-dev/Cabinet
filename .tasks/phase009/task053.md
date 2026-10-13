# 작업 053: P1 search recovery bootstrap coordinator contract
Status: Completed

## 목표와 범위
- [x] corrupt/unavailable selected index에서 generation state, workspace catalog, per-workspace reconcile과 verification을 순서대로 조합하는 usecase contract를 TDD로 정의한다.
- 제외: desktop runtime wiring, selected-index recreation adapter, UI, candidate decision.

## 방법 선택
- 현재 순간: recovery에 필요한 catalog, lifecycle and durable state boundaries exist independently.
- 대상 언어·실행 단위: usecase orchestration with fake ports and focused tests.
- 지배적 위험: verification 전 healthy state activation, catalog error masking, or history/query-time fallback.
- 선택한 방법론·패턴: explicit coordinator state transitions and side-effect ports; fail closed before/after every external operation.
- 검증 근거·종료 기준: corrupt detection -> rebuilding -> reconcile all workspaces -> verified activation; any failure preserves recovery-required/degraded state.

## 검증
- [x] RED: coordinator tests initially failed because the recovery bootstrap module did not exist.
- [x] GREEN: the coordinator persists rebuilding before catalog access, reconciles every bounded canonical workspace, verifies the rebuilt projection, then persists build/validation/active transitions. Any catalog/runner failure records `BuildFailed` and returns fail-closed.
- [x] REFACTOR: added pure `BuildFailed` transition so initial build failure becomes `RecoveryRequired` and a rebuild failure remains `Degraded`; existing per-workspace reconcile remains outside the coordinator.
- [x] DOCS: ports/usecases source indexes updated.
- [x] REVIEW: usecase sees only ports and domain values; desktop/filesystem/index recreation remain outside.

## 결과
- 변경: recovery runner port, bootstrap coordinator usecase and explicit failed-build lifecycle transition added.
- 테스트: `cargo test --locked --offline -p cabinet-ports --test search_projection_generation_tests` -> PASS (5); `cargo test --locked --offline -p cabinet-usecases --test search_projection_recovery_bootstrap_tests` -> PASS (2); targeted `git diff --check` -> PASS.
- 위험/다음: task054 must implement a desktop recovery-runner adapter with bounded reconcile/run/readback semantics before startup composition can call the coordinator.
