# 작업 018: 최초 실행과 지원 document-store migration
Status: Completed

## 목표와 범위
- [x] 빈 개인 프로필이 수동 설정 없이 authoritative current/version 저장소를 자동 초기화한다.
- [x] 지원하는 legacy document-store migration은 current/history를 보존하고 반복 실행에 안전하다.
- [x] corrupt/future/conflicting/dangling/symlink 입력과 partial recovery가 fail-closed이며 거부 입력 전후 legacy data가 보존된다.
- [x] clean init 및 legacy migration readback이 새 OS process에서도 일치한다.
- 포함: first-run store, supported document-version/pointer migration, migration marker/recovery, Tauri bootstrap ordering and process restart evidence.
- 제외: 임의 저장 위치, 외부 서비스/환경 설정, workspace backup package migration(Phase 9), 새 package receipt/다른 컴퓨터, 사용자 문서, MCP.

## 방법 선택
- 현재 순간: Phase 7 Task 017 Quick Capture/Inbox checks passed 56/56; Phase 8 owns first-run initialization and the specifically supported local document-store migration.
- 대상 언어·실행 단위: Rust adapter and Tauri migration integration suites over named synthetic temporary roots; the process-restart case launches the same test binary against its isolated profile.
- 지배적 위험: classifying an invalid legacy root as a clean install, publishing a partial migration, changing legacy source before durable validation, or treating a same-process test as restart evidence.
- 선택한 방법론·패턴: inspect current migration/index owners, modified test diffs and exact supported input formats first; reuse existing source tests and apply RED→GREEN only if a failure reproduces.
- 검증 근거·종료 기준: clean init, supported legacy current/history preservation, idempotent rerun, partial recovery and corrupt/future/conflicting/dangling/symlink rejection with unchanged source roots, plus child-process readback.

## 검증
- [x] BASELINE: inspected adapter/Tauri migration source indexes and formats; reviewed existing user diffs adding child-process clean/legacy readback and dangling-legacy-symlink fail-closed coverage, and will preserve them.
- [x] GREEN: adapter first-run/migration suites passed 27/27 and Tauri document-store migration/process-restart passed 9/9 on synthetic isolated roots (36/36 total).
- [x] REFACTOR: not required; existing behavior met the migration contracts and no product code changed.
- [x] DOCS: adapter/Tauri source indexes and PROJECT REQ-14 synchronized; app package smoke remains Phase 10.
- [x] REVIEW: initialization ordering, migration publication/recovery, legacy preservation, fail-closed errors and separate-process readback match evidence; no user data was touched.

## 결과
- 변경: tests and documentation only; no product behavior change. Pre-existing migration regressions in `local_document_store_migration_tests.rs` and `document_store_migration_tests.rs` were reviewed, preserved and passed.
- 테스트: adapters 27/27 (`local_document_store_migration`, `local_version_store`, `local_first_run_store`, `local_migration_store`); Tauri 9/9 (`document_store_migration`, including new-process clean and legacy readback). Total 36/36.
- 문서: adapter/Tauri source indexes and PROJECT REQ-14 updated; no app package receipt.
- 위험/다음: evidence is limited to supported synthetic local roots; clean packaged-app initialization remains Phase 10. Phase 9 Task 019 verifies workspace backup/restore data ownership and failure recovery.
