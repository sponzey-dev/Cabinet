# 작업 054: P1 desktop search recovery runner adapter
Status: Completed

## 목표와 범위
- [x] existing desktop projection runtime의 canonical reconcile, durable worker와 verified readback을 `SearchProjectionRecoveryRunner` adapter로 TDD 연결한다.
- 제외: startup composition call, index file recreation, UI, candidate decision.

## 방법 선택
- 현재 순간: coordinator contract is ready, while desktop exposes separate reconcile/run/freshness methods.
- 대상 언어·실행 단위: desktop boundary adapter and focused runtime tests.
- 지배적 위험: workspace reconcile만 하고 worker/readback 없이 active를 허용하거나 document-level freshness를 whole workspace verification으로 오인하는 것.
- 선택한 방법론·패턴: adapter captures per-workspace reconciliation ledger and verifies all recorded current documents after the worker completes.
- 검증 근거·종료 기준: runner cannot verify before reconcile/run; a stale/retry failure stays typed fail-closed; successful two-workspace readback verifies every catalogued document.

## 검증
- [x] RED: concrete runner test initially returned `CorruptedState`, exposing that the current-document catalog had a fixed pointer root while desktop runtime selects a compatible root.
- [x] GREEN: `DesktopSearchProjectionRecoveryRunner` records canonical document identities before per-workspace reconcile, runs the existing worker once, and requires every recorded document freshness to be `ready`.
- [x] REFACTOR: current-document catalog accepts the composition-selected pointer root; desktop runtime and runner use the same compatibility decision rather than duplicating document/projection logic.
- [x] DOCS: adapters and desktop source indexes updated.
- [x] REVIEW: runner returns typed errors only; it exposes no path/document id in UI/log and startup remains unchanged.

## 결과
- 변경: desktop recovery runner adapter plus compatible pointer-root catalog construction.
- 테스트: `cargo test --locked --offline -p cabinet-desktop-shell --test projection_runtime_tests desktop_recovery_runner_reconciles_and_verifies_every_current_document` -> PASS (1); `cargo test --locked --offline -p cabinet-adapters --test local_current_document_projection_catalog_tests` -> PASS (1); `cargo test --locked --offline -p cabinet-desktop-shell --lib` -> PASS (18); targeted `git diff --check` -> PASS.
- 위험/다음: task055 should wire the bootstrap coordinator into a startup-safe composition seam that can create a replacement selected index before construction failure, while retaining unavailable state until verified activation.
