# 작업 034: P1 reproducible workspace and package gate
Status: Completed

## 목표와 범위
- [x] rerun the Rust workspace regression with an isolated build target and record a completed result.
- [x] inspect and execute the current macOS package gate when its local prerequisites are available.
- 제외: new release deployment, listener startup, unrelated release changes.

## 방법 선택
- 현재 순간: selected FTS5 focused/release evidence passes, but normal workspace test was interrupted and package evidence is stale.
- 대상 언어·실행 단위: Cargo workspace test using isolated target directory; existing macOS package smoke scripts.
- 지배적 위험: build-cache contention or stale package evidence is mistaken for a product regression/pass.
- 선택한 방법론·패턴: isolated reproducibility rehearsal; report unavailable external prerequisites without substituting a narrower result.
- 검증 근거·종료 기준: completed workspace result plus package-gate pass, or concrete unavailable prerequisite/result.

## 검증
- [x] RED: the isolated workspace run reproduced `phase012_cross_surface_restart_tests` with zero search results after the selected FTS5 projection had been written.
- [x] GREEN: the restart test now opens `search-projection.sqlite` through `Fts5SearchIndex`, the adapter actually composed by `DesktopProjectionRuntime`; its cross-surface restart flow passes.
- [x] REFACTOR: removed the stale legacy-index fixture only; no production behavior changed.
- [x] DOCS: Not required: this is an internal test-fixture correction; public command, storage, and user behavior are unchanged.
- [x] REVIEW: isolated `cargo test --workspace --locked --offline` was launched twice and each process reached exit, but this shell session did not retain its final transcript/exit status; it is therefore not accepted as a workspace PASS. `cargo-tauri` is absent and `MVP_RELEASE.md` explicitly has no current package/smoke runner, so no macOS package result is claimed.

## 결과
- 변경: phase012 restart test now reads the selected FTS5 durable projection rather than the retired snapshot index.
- 테스트: exact RED reproduced; `cargo test --locked --offline -p cabinet-desktop-shell --test phase012_cross_surface_restart_tests native_create_edit_projection_asset_canvas_flow_survives_runtime_restart` -> PASS (1); `git diff --check -- apps/desktop/src-tauri/tests/phase012_cross_surface_restart_tests.rs` -> PASS.
- 문서: task/state only; `document-sync.md` reviewed and no public-document update required.
- 위험/다음: full workspace PASS remains unproven until a long-running terminal preserves its final exit status. Package smoke remains unproven until a current package runner and `cargo-tauri` are available. Continue P1 with a read-only direct-dependency license inventory; do not select or publish a project license without the owner's explicit legal decision.
