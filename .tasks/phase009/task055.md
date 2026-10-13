# 작업 055: P1 selected-index recovery startup composition
Status: Completed

## 목표와 범위
- [x] selected-index open failure에서 fail-closed recovery generation을 시작하고 replacement projection, coordinator와 verified activation을 composition-safe하게 연결하는 seam을 TDD로 설계한다.
- 제외: listener/server, UI exposure, candidate decision, destructive canonical migration.

## 방법 선택
- 현재 순간: coordinator, durable state, catalog and desktop runner exist but `DesktopProjectionRuntime::new` returns before recovery can run when FTS5 open fails.
- 대상 언어·실행 단위: desktop composition boundary and restart/corruption tests.
- 지배적 위험: corrupted file deletion opens an empty index as healthy, or recovery bypasses durable state.
- 선택한 방법론·패턴: explicit unavailable/replacement bootstrap state; canonical current reconcile then verified activation before runtime availability.
- 검증 근거·종료 기준: corrupt selected file causes durable recovery state and no query runtime until replacement reconcile/verification succeeds; failed replacement remains unavailable.

## 검증
- [x] RED: existing `DesktopProjectionRuntime::new` corruption test proves normal startup fails closed and cannot run recovery.
- [x] GREEN: `open_or_recover` preserves `new` fail-closed behavior, atomically moves only a regular corrupted selected-index file aside, creates a replacement runtime, then executes the durable generation coordinator and desktop runner before returning it.
- [x] REFACTOR: main composition uses `open_or_recover` before dependent document/asset search runtimes; existing FTS5 adapter, canonical workspace catalog, reconcile and worker stay reused.
- [x] DOCS: desktop source index updated.
- [x] REVIEW: recovery failure returns unavailable and drops the replacement runtime; no empty healthy index, history scan, UI/log locator or external configuration was added.

## 결과
- 변경: selected-index startup recovery seam and main composition integration added.
- 테스트: `cargo test --locked --offline -p cabinet-desktop-shell --test projection_runtime_tests` -> PASS (8); `cargo check --locked --offline -p cabinet-desktop-shell --bin cabinet-desktop-shell` -> PASS; targeted `git diff --check` -> PASS.
- 위험/다음: task056 should add restart characterization for a failed recovery record to ensure a later normal open cannot bypass durable `RecoveryRequired` state.
