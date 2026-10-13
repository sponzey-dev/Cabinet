# 작업 014: 삭제 후 native process restart 보존 smoke
Status: Completed

## 목표와 범위
- [x] Local native desktop binary initial stage performs the synthetic attachment/delete/restore/backup workflow and drains derived projections.
- [x] A separate binary process after relaunch proves deleted current absence, preserved history, surviving shared asset and drained projections.
- 제외: `.app`/DMG receipt or release certification, user profile/data, human GUI, other-computer test.

## 방법 선택
- 현재 순간: usecase/native runtime and UI deletion contracts pass. `packaged_data_preservation_smoke_tests.rs` launches the test-built desktop binary twice against a temporary named fixture, but its implementation and scope must be inspected before execution.
- 대상 언어·실행 단위: Rust Tauri desktop binary and integration test, two distinct OS processes.
- 지배적 위험: a runtime-object reconstruction test can be mistaken for real relaunch persistence, or the smoke could touch data outside its isolated profile.
- 선택한 방법론·패턴: inspect explicit CLI fixture boundaries/removal targets, run the current source-built binary subprocess test, verify exact bounded output and temp-profile cleanup.
- 검증 근거·종료 기준: both process stages pass exact markers for deleted current absence, history/shared asset preservation and drained projections; no release identity claim.

## 검증
- [x] RED 또는 BASELINE: inspected subprocess CLI safety, temp root validation, synthetic-only data setup, and bounded cleanup targets before launch.
- [x] GREEN: `cargo test -q -p cabinet-desktop-shell --test packaged_data_preservation_smoke_tests --locked --offline -- --nocapture` — 1/1 PASS; test launches distinct initial and restart OS processes (3.32s).
- [x] REFACTOR: Not required; no product code change.
- [x] DOCS: Phase 4 evidence/progress updated without adding an artifact receipt.
- [x] REVIEW: exact process markers and exit success verified; cleanup is limited to the isolated temp profile; final documentation `git diff --check` PASS.

## 결과
- 변경: no product source changes; verified existing smoke boundary in `packaged_data_preservation_smoke.rs` and the integration test.
- 테스트: 1/1 PASS. Restart process confirms deleted current document is absent, history remains, surviving document/shared asset association and exact bytes remain, and derived projections are drained.
- 문서: Phase 4 REQ-08 evidence recorded in the active plan, PROJECT, README, ROADMAP, and SCHEDULE; `.tasks/context.md` and `.tasks/state.md` advanced to Phase 5/task015.
- 위험/다음: source-built native binary synthetic-profile evidence is local functional evidence only, not a fresh `.app`/DMG receipt, signed/clean-machine validation, human GUI approval, or final RC.
