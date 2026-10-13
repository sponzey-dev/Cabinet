# 작업 004: preview 기반 복원과 내구성 있는 복구
Status: Completed

## 목표와 범위
- [x] Restore preview is read-only and binds the command to the exact current version observed at preview time.
- [x] Apply appends a new version without mutating old snapshots; stale current and failed/interrupted paths preserve current and converge through idempotent retry/recovery.
- [x] Completed restore verifies durable body/title/attachments and required projections after runtime/process restart.
- 포함: REQ-06 preview→apply→verify lifecycle, expected-current guard, restore operation identity and recovery handoff.
- 제외: permanent current deletion (Task 005), attachment feature work (Phase 4), format/API expansion, actual user workspace/Keychain and package receipt.

## 방법 선택
- 현재 순간: Phase 3 Task 003 established current/history authority and `LocalVersionStore` boundaries. Plan and root rules require `RecoveryRequired` after incomplete publication and forbid in-place snapshot overwrite.
- 대상 언어·실행 단위: Rust restore usecase, local adapter/runtime, Tauri mutation/restart boundary; isolated temporary stores with synthetic Markdown/asset references.
- 지배적 위험: stale preview or crash between version append, current-pointer publication, projection handoff and terminal journal completion can misreport success or lose/duplicate revisions.
- 선택한 방법론·패턴: inspect nearest usecase/adapter/Tauri source indexes and failure tests; add exact failing regression before any behavior fix; keep structural cleanup separate.
- 검증 근거·종료 기준: focused preview/apply/recovery suites assert stale no-write, append-only history, exact operation replay, durable readback and restart convergence; affected indexes/PROJECT REQ-06 and diff-check clean.

## 검증
- [x] BASELINE: restore input/preview/command contracts and crash boundaries directly inspected.
- [x] GREEN: current-source usecase 19/19, adapter 14/14 and Tauri authoring/backup-restore 19/19; restart recovery included.
- [x] REFACTOR: Not required; no behavior change was needed.
- [x] DOCS: owning usecase/adapter/Tauri source indexes and PROJECT REQ-06 updated; active status documents point to Task 005.
- [x] REVIEW: expected-version no-write, append-only/version uniqueness, current/history/assets/projection ownership and synthetic-only boundaries reviewed; `git diff --check` passed.

## 결과
- 변경: No production behavior change; existing focused restore implementation satisfied the current contract.
- 테스트: `cargo test -p cabinet-usecases --test authoritative_restore_preview_tests --test preview_document_restore_tests --test restore_document_revision_tests --test recover_document_revision_operation_tests --test restore_target_asset_preflight_tests --test restore_projection_rebuild_tests --locked --offline` (19/19); `cargo test -p cabinet-adapters --test local_restore_document_revision_runtime_tests --test local_restore_projection_recovery_runtime_tests --locked --offline` (14/14); `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --test document_authoring_runtime_tests --test shared_attachment_restore_backup_roundtrip_e2e --locked --offline` (19/19).
- 문서: `PROJECT.md` REQ-06, Tauri source index, README/ROADMAP/SCHEDULE, plan/state/context synchronized. No package receipt created.
- 위험/다음: Focused synthetic tests establish these paths, not every fault combination, packaged certification, or human GUI acceptance. Task 005 verifies exact-current permanent deletion and retry/restart projection recovery.
