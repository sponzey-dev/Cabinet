# 작업 001: 공유 첨부·복원·backup 기준선
Status: Completed

## 목표와 범위
- [x] REQ-04/06/07/13/14 계약을 현재 usecase·adapter·native test 근거에 연결한다.
- [x] synthetic temp root에서 관련 crate/native 회귀를 실행하고, 개별 계약 통과와 결합 시나리오 미검증을 분리한다.
- 제외: 기능 변경, 실제 사용자 app-data, UI 재배치, DOC-09 엔진 선택.

## 방법 선택
- 현재 순간: 첨부·복원·backup 경계 및 성공/실패/재시작 회귀가 이미 다수 존재하나 end-to-end 공유 asset round-trip coverage는 아직 확인되지 않았다.
- 대상 언어·실행 단위: Rust workspace packages `cabinet-usecases`, `cabinet-adapters`, `cabinet-desktop-shell`; Cargo test binaries와 OS 임시 디렉터리.
- 지배적 위험: 서로 분리된 단위/adapter 테스트를 하나의 보존 흐름 증거로 잘못 합산하는 것.
- 선택한 방법론·패턴: 기준선·characterization 및 증거 매핑; 확인되지 않은 기능은 상태표와 별도 후속 task에 남기고 불필요한 RED를 만들지 않는다.
- 검증 근거·종료 기준: focused crate/native suites의 정확한 pass/fail, source fingerprint 전제, 명시적 scenario-to-test matrix.

## 계약 매트릭스

| 계약 | 확인된 근거 | 현재 증명 범위 | 결합 흐름 gap |
| --- | --- | --- | --- |
| 첨부 import/link/unlink·재시도 | `import_asset_operation_tests::{import_usecase_completes_object_metadata_association_operation_and_log,import_usecase_maps_staging_metadata_and_link_failures_to_exact_states}`; `mutate_document_attachments_tests::{fresh_link_preserves_body_and_commits_known_attachment_revision,committed_operation_replays_without_new_metadata_or_commit,unlink_preserves_other_references_and_uses_unlink_operation_kind}`; desktop `asset_import_operation_runtime_tests`·`asset_import_selection_runtime_tests` | usecase 단계별 실패, 임시 저장소 import/restart, stale guard, active staging 복구, 멱등 projection handoff가 통과 | restore와 workspace backup까지 이어진 동일 shared-object scenario 여부는 별도 확인 |
| 공유 asset 원본·Canvas 참조 | `document_attachment_mutation_runtime_tests::shared_asset_unlink_preserves_other_document_object_and_canvas_across_restart`; `asset_detail_unlink_tests::metadata_remove_requires_no_references_and_enqueues_a_tombstone_after_commit` | 실제 temp store에서 두 문서 공유, 한 문서 unlink 후 다른 연결·object bytes·Canvas node 재시작 보존 | version restore와 backup round-trip을 같은 fixture에 결합하지 않음 |
| version restore·복구 | `local_restore_document_revision_runtime_tests::{local_restore_commits_new_revision_projects_attachments_and_replays_after_restart,interruption_after_handoff_restarts_nonterminal_and_reuses_restore_version,missing_target_asset_blocks_restore_before_new_history_or_pointer_write,stale_local_restore_does_not_publish_revision_or_attachment_projection,projection_failure_logs_primary_commit_before_recovery_required}`; `document_authoring_runtime_tests` crash/handoff tests | conflict write-free, 새 version, attachment projection, 같은 operation 재사용, 실패 후 current 보존/RecoveryRequired | backup 후 복원된 asset association까지 동일 operation 계보에서 검증하는 결합 시나리오 미확인 |
| package·restore·upgrade | `durable_backup_package_store_tests` (manifest/checksum/object tamper/schema 1); `local_backup_restore_store_tests` (staging/rollback/startup recovery); `phase011_upgrade_backup_restore_e2e::phase011_fixture_upgrades_extends_backs_up_restores_and_reopens` | phase011 migration, current/history, 단일 imported asset bytes, Canvas와 projections의 backup/restore 재시작 readback | phase011 scenario는 하나의 문서 연결 asset이며 shared two-document unlink→revision restore는 포함하지 않음 |
| 지원 migration·fail closed | `document_store_migration_tests::{clean_profile_initializes_authoritative_document_store_targets,clean_startup_projection_reads_revisions_created_after_runtime_construction,migrates_legacy_history_and_pointer_for_authoritative_query_without_changing_source,resumes_pointer_publish_after_version_only_partial_state,rejects_conflicting_target_and_corrupt_or_symlinked_legacy_without_overwrite,rejects_a_future_document_store_marker_without_mutating_authoritative_roots,desktop_startup_runs_document_store_migration_before_authoritative_runtimes}`; phase011 e2e 및 adapter migration tests | clean/legacy 초기화·부분 publish 재개·corrupt/future 거부, backup/restore 단일 asset readback 경로가 통과 | migration과 결합한 공유 two-document asset→restore→backup 경로는 별도 시나리오 |

## 검증
- [x] RED 또는 BASELINE: `cargo test -p cabinet-usecases -p cabinet-adapters --locked --offline` exit 0; native `backup_recovery_runtime_tests`, `document_assets_runtime_tests`, `document_attachment_mutation_runtime_tests`, `document_authoring_runtime_tests`, `document_store_migration_tests`, `phase011_upgrade_backup_restore_e2e`, `asset_import_operation_runtime_tests`, `asset_import_selection_runtime_tests` 56/56 통과.
- [x] GREEN: 기존 구현의 회귀 pass; 이 기준선 task에서는 source behavior를 바꿀 결함이 재현되지 않음.
- [x] REFACTOR: Not required: 이 task는 source 동작·구조를 변경하지 않는다.
- [x] DOCS: matrix를 결과와 결합 흐름 gap에 동기화; 구현 책임 변경이 없어 source index 갱신 불필요.
- [x] REVIEW: 기능 diff 없음. 네이티브 테스트는 임시 root fixture만 사용; 기존 사용자 app-data 접근 없음.

## 결과
- 변경: 기능 코드 없음; 기존 계약과 결과를 REQ/test matrix로 연결
- 테스트: `cargo test -p cabinet-usecases -p cabinet-adapters --locked --offline` — PASS (exit 0); 8개 관련 native target — PASS (56/56)
- 문서: 완료; `source.md` 변경 불필요
- 위험/다음: import/link/unlink, restore, backup 각각은 통과했으나 공유 2문서 asset→unlink→historical restore→workspace backup/restore→restart를 같은 fixture에서 통합한 oracle이 없음. 후속 task에서 test-first로 결합 흐름을 고정한다.
