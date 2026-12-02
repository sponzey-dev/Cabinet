# 작업 056: P1 recovery-required restart gate
Status: Completed

## 목표와 범위
- [x] durable `RecoveryRequired`/`Degraded` generation state가 selected-index open 성공만으로 runtime availability를 허용하지 않는 restart gate를 TDD로 확인·수정한다.
- 제외: new recovery UI, listener/server, candidate decision.

## 방법 선택
- 현재 순간: corrupt-open path runs coordinator, but a later healthy empty replacement file could make `open_or_recover` return before consulting durable generation state.
- 대상 언어·실행 단위: desktop composition and restart characterization tests.
- 지배적 위험: a failed recovery is bypassed after restart and an empty projection becomes queryable.
- 선택한 방법론·패턴: generation state is authoritative for selected projection availability; resume coordinator before returning a non-active generation.
- 검증 근거·종료 기준: RecoveryRequired/Degraded restart remains unavailable or completes verified recovery; never returns a normal query runtime merely because SQLite opens.

## 검증
- [x] RED: an openable empty FTS5 file plus durable `RecoveryRequired` state was previously returned by `open_or_recover` without coordinator execution.
- [x] GREEN: composition reads durable generation state after selected-index open; only absent/active state returns directly, while degraded/recovery-required resumes coordinator and all transitional/corrupt state returns unavailable.
- [x] REFACTOR: extraction reuses the existing coordinator/runner/durable repository; no state file is manually edited by composition.
- [x] DOCS: desktop source index updated.
- [x] REVIEW: failed resumption returns `PROJECTION_SEARCH_RECOVERY_REQUIRED`, preserves canonical data and never exposes an empty index as normal runtime.

## 결과
- 변경: state-aware selected-index restart gate added to desktop recovery composition.
- 테스트: `cargo test --locked --offline -p cabinet-desktop-shell --test projection_runtime_tests` -> PASS (9); `cargo check --locked --offline -p cabinet-desktop-shell --bin cabinet-desktop-shell` -> PASS; targeted `git diff --check` -> PASS.
- 위험/다음: task057 resumes P1 candidate decision hard-gate derivation from actual runner/probe evidence; license compatibility remains owner-gated.
