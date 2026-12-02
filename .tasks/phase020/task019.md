# 작업 019: workspace backup/restore 데이터 보존·복구
Status: Completed

## 목표와 범위
- [x] 지원하는 backup package schema와 manifests만 받아들이며 unsupported/corrupt/tampered packages는 live workspace를 변경하지 않는다.
- [x] staged restore cancel/failure/retry가 operation 상태를 보존하고 기존 live workspace를 안전하게 유지하거나 재개 가능한 상태로 남긴다.
- [x] 성공 restore 후 documents/current+history, shared asset bytes/associations, Canvas authoritative state와 derived Graph/Search가 일치한다.
- [x] separate-process/restart readback에서 동일한 current/history/asset/Canvas/Search 결과를 확인한다.
- 포함: supported local workspace package build/inspect/stage/restore, recovery journal, safe desktop transport/controller and current cross-surface readback.
- 제외: 새 schema/destination/cloud, self-host/shared/SaaS, real user data, package/other-machine acceptance (Phase 10), MCP.

## 방법 선택
- 현재 순간: Phase 8 Task 018 clean initialization/supported document-store migration passed 36/36; Phase 9 owns workspace package backup/restore, not document-store migration.
- 대상 언어·실행 단위: Rust domain/usecase/adapter/Tauri integration and TypeScript local IPC contracts on isolated synthetic workspace roots; restart tests use a separate process where already provided.
- 지배적 위험: accepting an unsupported/tampered package, mutating live state before restore validation, losing shared asset references/history/Canvas ownership, or returning success before Search/Graph readback.
- 선택한 방법론·패턴: inspect all relevant indexes and existing dirty test diffs first; preserve user changes; use only existing package schemas and target failure/recovery tests; apply RED→GREEN only on a reproduced contract failure.
- 검증 근거·종료 기준: package success/cancel/corrupt/future schema, staging and restore recovery/retry, exact pre/post live-state fingerprints on rejected/cancelled input, current/history/association/Canvas/Graph/Search readback after restart, and safe DTO mapping.

## 검증
- [x] BASELINE: inspected domain/usecase/adapter/Tauri/desktop backup owners and indexes, supported schema 1/2, and isolated-profile contracts; reviewed and preserved modified package-validation, restore-cancel live-state, and cross-surface Search readback tests.
- [x] GREEN: domain 17/17, usecase 32/32, adapter 27/27, Tauri backup/recovery/cross-surface 12/12, desktop transport/presentation 27/27 (115/115 total) passed on synthetic roots.
- [x] REFACTOR: not required; existing behavior met package/restore contracts and no product code changed.
- [x] DOCS: domain/usecase/adapter/Tauri/desktop indexes and PROJECT REQ-13 synchronized; no package receipt was created.
- [x] REVIEW: unsupported/tampered/cancelled paths preserve live data; recovery/retry and package restart work; current/history/assets/Canvas/Graph/Search readback remains consistent; no app/DMG claim inferred.

## 결과
- 변경: tests and documentation only; no product behavior change. Pre-existing modified package validation, restore cancellation live-state fingerprint and shared-asset/Search readback regressions were inspected, preserved and passed.
- 테스트: domain 17/17 (manifest schema, backup workflow state and attachment snapshot); usecase 32/32 (catalog, package creation, durable operation/cancel, confirmed restore, recovery and target preflight); adapter 27/27 (package schema/tamper/symlink, live restore transaction/cancel/rollback/restart recovery); Tauri 12/12 (operation/recovery, package restart, fixture upgrade, shared-asset restore, Canvas/Search cross-surface restart); desktop TypeScript 27/27 (safe manifest/controller/transport and restore staging smoke). Total 115/115.
- 문서: domain/usecase/adapter/Tauri/desktop test indexes and PROJECT REQ-13 updated; no package receipt.
- 위험/다음: verification uses supported synthetic local packages and does not replace Phase 10 same-Mac packaged workflow. Phase 10 Task 020 validates integrated local-app initialization, document/attachment/Graph/Canvas/Search/capture/backup/restore/restart and only records a new receipt if the same artifact passes the approved probe.
