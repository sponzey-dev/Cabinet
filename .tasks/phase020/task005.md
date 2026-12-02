# 작업 005: current 문서 완전 삭제와 복구
Status: Completed

## 목표와 범위
- [x] Delete command는 저장 완료 문서의 exact expected current version에만 성공하고 stale 요청은 모든 write 전 conflict로 끝난다.
- [x] 성공 후 current catalog/projection/pointer에서 삭제 문서를 찾을 수 없고, version history와 공유 asset 원본·다른 참조는 보존된다.
- [x] fan-out/cleanup 일부 실패는 성공으로 보고하지 않고 `RecoveryRequired`에 남으며 같은 expected-version command 재시도와 process restart로 멱등 완료된다.
- [x] desktop 성공 후 열린 문서/recent/Graph selection이 일치하고 실패 시 현재 화면과 재시도 정보가 보존된다.
- 포함: REQ-08 current permanent-delete command, `DocumentDeleted` fan-out, Capture Inbox metadata 정리, pointer 정리 및 UI state readback.
- 제외: history와 asset 원본 삭제, restore(완료), asset 기능(Phase 4), 신규 API, 실제 사용자 자료/Keychain, package/RC·사람 GUI 인증.

## 방법 선택
- 현재 순간: Task 003 current/history authority와 Task 004 restore operation/recovery 경계가 검증됨. 삭제는 history와 shared asset을 건드리지 않는 별도 command다.
- 대상 언어·실행 단위: Rust usecase/Tauri mutation runtime 및 영향받는 desktop TypeScript controller/presentation; 임시 합성 store/profile만 사용.
- 지배적 위험: current 제거, `DocumentDeleted` projection fan-out, pointer/Inbox cleanup이 부분 완료돼 stale Graph/Search/Home 노출 또는 history/asset 손실이 생기는 것.
- 선택한 방법론·패턴: owning source index와 실제 test/code를 확인하고, 누락된 동작은 실패 회귀부터 추가한다. 기존 green unchanged suites는 재실행하지 않는다.
- 검증 근거·종료 기준: expected-version stale no-write, deleted current restart readback, history/shared asset preservation, failure `RecoveryRequired` + same-operation retry, desktop success/failure selection contracts; 영향 인덱스와 PROJECT REQ-08 동기화.

## 검증
- [x] BASELINE: delete command/authority/fan-out/retry/UI owner와 Capture Inbox cleanup wiring을 직접 확인; cleanup usecase/adapter 구현의 호출자가 빠진 상태를 발견.
- [x] GREEN: usecase 5/5, Tauri mutation runtime 11/11, desktop delete/navigation contracts 53/53, current-source binary synthetic-profile restart 1/1.
- [x] REFACTOR: Not needed; no behavior-preserving cleanup was mixed in.
- [x] DOCS: usecase/adapter/Tauri/desktop source indexes와 PROJECT REQ-08 및 활성 상태 문서를 동기화.
- [x] REVIEW: exact current guard·no-write conflict·history/asset preservation·Inbox metadata recovery·private output 검토; `git diff --check` final pass pending.

## 결과
- 변경: wired the existing idempotent `CleanupDeletedCaptureInboxMetadataUsecase` into the desktop delete boundary after `DocumentDeleted` fan-out and before final current-pointer deletion; retry resumes with the same expected version when current projection is already absent. Added positive and failure/retry integration regressions.
- 테스트: `cargo test -p cabinet-usecases --test delete_document_tests --test cleanup_deleted_capture_inbox_metadata_tests --locked --offline` (5/5); `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --test document_mutation_runtime_tests --locked --offline` (11/11); `node --experimental-strip-types --test apps/desktop/tests/document_delete_presentation_tests.ts apps/desktop/tests/desktop_document_authoring_controller_tests.ts apps/desktop/tests/desktop_graph_refresh_wiring_contract_tests.ts apps/desktop/tests/graph_refresh_contract_tests.ts apps/desktop/tests/desktop_document_menu_target_tests.ts apps/desktop/tests/desktop_entry_route_integration_tests.ts apps/desktop/tests/all_route_shared_shell_tests.ts` (53/53); `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --test packaged_data_preservation_smoke_tests --locked --offline` (1/1, source-built binary + synthetic profile + child-process restart; not a package receipt).
- 문서: usecase/adapter/Tauri/desktop indexes and PROJECT REQ-08 updated; Phase 3 close and Phase 4 next priority synchronized after final checks. No `MVP_RELEASE` package receipt created.
- 위험/다음: Current-source focused tests do not cover every storage failure combination or UI/package certification. Phase 4 Task 006 begins attachment import/staging/association recovery.
