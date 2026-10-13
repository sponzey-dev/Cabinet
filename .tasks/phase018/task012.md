# 작업 012: 삭제 fan-out 실패와 retry 수렴
Status: Completed

## 목표와 범위
- [x] projection fan-out failure must not be reported as delete success; it returns retryable `RecoveryRequired`.
- [x] same expected-current retry completes remaining pointer cleanup idempotently without recreating current or deleting history.
- 제외: saved-only UI confirmation, route/selection updates (후속 slice), package receipt.

## 방법 선택
- 현재 순간: current-only deletion and successful restart not-found/history/shared-asset preservation pass. Native mutation runtime has a focused fan-out failure/retry injection test not yet executed in this active plan.
- 대상 언어·실행 단위: Rust Tauri local mutation runtime and current/pointer/history readback.
- 지배적 위험: partial fan-out may be mislabeled complete or repeated deletion may mutate unrelated state.
- 선택한 방법론·패턴: run the existing failure-injection/retry characterization test against an isolated store; add TDD only for an observed gap.
- 검증 근거·종료 기준: exact recovery error/retryability, pointer absence, history preservation and final successful retry are asserted.

## 검증
- [x] BASELINE: `delete_fanout_failure_is_recovery_required_and_retry_finishes_pointer_cleanup` inspected and passed against the isolated runtime.
- [x] GREEN: no defect found; failed fan-out returns the typed recovery-required outcome and the same expected-current retry finishes deletion.
- [x] REFACTOR: Not required; existing durable delete recovery path is explicit.
- [x] DOCS: Not required: public failure/retry behavior and source ownership did not change.
- [x] REVIEW: pointer remains absent after retry, command does not claim false success on first failure; targeted `git diff --check` passes.

## 결과
- 변경: Production behavior unchanged; deletion fan-out recovery and same-request retry are verified.
- 테스트: Tauri mutation runtime failure/retry test 1/1 PASS.
- 문서: Not required: current native test source index already names delete/recovery runtime responsibility.
- 위험/다음: saved-only UI confirmation, exact delete completion identity and Home/Graph refresh remain for task013.
