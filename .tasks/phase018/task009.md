# 작업 009: restore 실패·재시작 recovery
Status: Completed

## 목표와 범위
- [x] restore projection/handoff 실패는 success로 끝나지 않고 current/association을 복구하거나 `RecoveryRequired`로 남는다.
- [x] process interruption 후 startup recovery는 committed/prepared/pending operation을 operation identity/current pointer guard로 수렴시킨다.
- [x] 실패 attempt를 completed history로 승격하지 않고 더 최신 current를 되돌리지 않는다.
- 제외: diff/history 성능 측정(별도 slice), UI redesign, package receipt.

## 방법 선택
- 현재 순간: normal restore, stale guard, same-operation replay가 통과했다. Adapter/native source indexes에 failure injection과 startup recovery suites가 있으나 이번 plan에서 실행 전이다.
- 대상 언어·실행 단위: Rust durable adapter, desktop Tauri runtime, process-interruption unit harness.
- 지배적 위험: interrupted restore가 current pointer와 attachment projection을 서로 다른 version으로 남기거나 이후 사용자의 더 새로운 current를 되돌릴 수 있다.
- 선택한 방법론·패턴: failed projection/handoff과 prepared/pending restart characterization을 실제 process exit/runtime reconstruction으로 실행하고 uncovered contract에만 TDD 보완한다.
- 검증 근거·종료 기준: current/history/journal/associations/projection readback agrees after recovery; same operation never duplicates a restore version.

## 검증
- [x] BASELINE: adapter failure injection/startup recovery, authoring recovery and actual child process exit tests inspected and run.
- [x] GREEN: no defect found; projection/handoff failures preserve previous current or remain retryable, and recovery respects exact operation/current identity.
- [x] REFACTOR: Not required; recovery state/journal/pointer/derived work boundaries remain separate.
- [x] DOCS: Not required: no public recovery contract or source ownership changed.
- [x] REVIEW: 22 focused tests pass, including actual child exit/restart boundaries; targeted `git diff --check` passes.

## 결과
- 변경: Production behavior unchanged; adapter and desktop recovery evidence confirms current/history/association and derived handoff convergence after injected failures and process interruption.
- 테스트: adapter restore/recovery suites 14/14; desktop authoring restore recovery 6/6; Tauri child-process crash boundaries 2/2 — 22/22 PASS. Child exits 77/78 verified recovery-required rollback and terminal preservation/replay with no duplicate history.
- 문서: Not required: existing source indexes accurately describe recovery; no public contract changed; `git diff --check` PASS.
- 위험/다음: performance remains to be measured with the documented small-history fixture and standard 1,024-line Markdown corpus.
