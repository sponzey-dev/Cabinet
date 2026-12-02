# Task 020: same-Mac current-source packaged workflow smoke
Status: Completed

## Goal and scope
- [x] Build one fresh unsigned arm64 macOS app/DMG from the current source and bind all checks to its exact source/app/DMG receipt.
- [x] Verify packaged initial/restart UI workflow, guarded-delete/shared-data preservation across restart, and synthetic local REST using only isolated profiles.
- [x] Synchronize release evidence only if the same artifact passes every required probe stage.
- Include existing packaged app workflows for document authoring, attachment, Graph/Canvas/Search, Quick Capture/Inbox, and backup/restore.
- Exclude real user profiles/Keychain, other computers, MCP, signed/notarized/public release, human GUI approval, and new product behavior unless a reproducible defect requires a scoped fix.

## Baseline
- [x] Read the active Phase 10 contract, Task 019 outcome, package runner/probe and modified package-smoke implementation/tests; current artifact output paths are `target/aarch64-apple-darwin/release/bundle/{macos,dmg}`.
- [x] Confirmed the existing bundle outputs are generated app/DMG tooling artifacts and will be replaced by the explicitly requested fresh-current-source build. Receipt destination `.tasks/task020-local-release-receipt.json` was checked as unused.
- [x] Reviewed modified v2 preservation fixture contract: expected-version delete, drained projections, deleted-current absence, history/shared-asset retention and restart readback. No user credential/data profile is used.

## Verification
- [x] RED/GREEN: focused Tauri packaged smoke contracts and TypeScript release-runner/package-probe/orchestration/shell contracts pass; fix only a reproduced failure with TDD.
- [x] BUILD: fresh unsigned arm64 app and DMG pass source-stability, bundle structure, approved icon/notices, and DMG-contained app identity; write a new path-free receipt.
- [x] PROBE: same receipt verifies unchanged source/app/DMG before and after UI initial/restart, preservation initial/restart, and synthetic in-memory-credential REST stages.
- [x] DURABLE READBACK: restart assertions cover saved document/attachment/Canvas/Search/Quick Capture-Inbox and backup restore; preservation profile confirms exact-current delete absent, history/shared asset retained, projections drained, and deleted Graph/Search current absent.
- [x] DOCS/REVIEW: exact-identity pass, receipt recorded in `MVP_RELEASE.md`, and Phase 10 status synchronized in owning project docs; no clean-machine, human GUI, other-platform or final RC approval implied.
- [x] REVIEW: `git diff --check`, plan/task state, source indexes and release claim agree; no staging or commit.

## Commands
```sh
node --experimental-strip-types --test --test-concurrency=1 \
  apps/desktop/tests/unsigned_macos_release_runner_tests.ts \
  apps/desktop/tests/unsigned_macos_package_probe_tests.ts \
  apps/desktop/tests/packaged_ui_smoke_tests.ts \
  apps/desktop/tests/unsigned_macos_rest_package_smoke_script_tests.ts
cargo test -p cabinet-desktop-shell --test packaged_ui_smoke_contract \
  --test packaged_data_preservation_smoke_tests -- --test-threads=1
node scripts/build_unsigned_macos_release.mjs \
  --receipt-file .tasks/task020-local-release-receipt.json
node scripts/probe_unsigned_macos_package.mjs \
  --receipt "$PWD/.tasks/task020-local-release-receipt.json" \
  --app "$PWD/target/aarch64-apple-darwin/release/bundle/macos/Sponzey Cabinet.app" \
  --dmg "$PWD/target/aarch64-apple-darwin/release/bundle/dmg/Sponzey Cabinet_1.0.0_aarch64.dmg"
```

## Results
- Current-source receipt: passed on macOS 27.0 arm64; 1,385 inputs, source `d8204db90f52fe282e5bee84a2f2ba9df41d659287d60195e09c411d57b3947a`, app `3fd735fa2ea4210a5e83582ff11e0942b0b203112df3d05eb509004c867bc87c`, DMG `b1fc13ffdae256373b9f9be57b8617fe5d29465a4b8174fdd4e8c4f4b9da1ada`; same-receipt probe passed all five stages.
- Focused contracts: 124/124 passed (desktop TypeScript 85/85; Tauri packaged data-preservation 1/1 and UI smoke contracts 38/38).
- Same-artifact package stages: 5/5 passed (`initial,restart,preservation,preservation_restart,rest`); receipt identity rechecked at every stage boundary.
- Product code change: none. Focused tests and docs only; no additional source index changes were needed because the existing smoke/probe indexes already describe these paths.
- Primary docs: `.tasks/plan.md`, `PROJECT.md`, `README.md`, `ROADMAP.md`, `SCHEDULE.md` and `MVP_RELEASE.md` now report Phase 1–10 completion consistently; release identity is recorded only in `MVP_RELEASE.md` and this task.
- Remaining release limits: final RC, signing/notarization, user GUI acceptance, clean-machine install and other-computer validation are outside this task.
