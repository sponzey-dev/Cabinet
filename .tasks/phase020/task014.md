# 작업 014: current-only Search projection freshness와 복구
Status: Completed

## 목표와 범위
- [x] Search index는 canonical current document revision만 내보내고 stale/deleted/version-history-only 문서를 노출하지 않는다.
- [x] create/edit/delete/restore 뒤 projection handoff·repair/reconcile/restart가 durable current 상태로 수렴하며 실패를 성공으로 숨기지 않는다.
- 포함: Search usecase, projection worker/writer/generation/recovery, durable index/work repository, Tauri Search runtime/repair, desktop projection transport/synchronizer의 현재 기능 계약.
- 제외: 10k 검색 p95/load 측정 (별도 Task 016 검토), 기존 local REST 인증·요청 parity (Task 015), MCP/new endpoint, UI redesign, real user data, package/human GUI.

## 방법 선택
- 현재 순간: Phase 5 Graph/Canvas completed; Phase 6 owns current-only Search, freshness/recovery, bounded queries and existing local REST only.
- 대상 언어·실행 단위: Rust usecase/adapters/Tauri runtime plus TypeScript desktop projection transport, isolated synthetic documents/indexes.
- 지배적 위험: an older or deleted revision re-entering Search, or a failed projection handoff being reported complete and surviving restart.
- 선택한 방법론·패턴: inspect the indexed current owners and changed paths; characterize only current-source contracts, and use RED→GREEN for any reproduced stale/recovery defect.
- 검증 근거·종료 기준: current revision visibility after create/edit/restore; deletion and stale-write exclusion; projection repair/reconcile restart; stable failure mapping; sync relevant indexes and PROJECT REQ-11 without carrying archived counts forward.

## 검증
- [x] BASELINE: identified Search/projection source owners and test contracts from source indexes.
- [x] GREEN: usecase 26/26, adapter 14/14, Tauri projection/search/restore 21/21 and desktop projection/search 13/13 (74/74).
- Suite targets: usecase `search_knowledge`, `search_projection_writer`, `projection_freshness`, `projection_worker`, `search_projection_generation_state`, `search_projection_recovery_bootstrap`, `reconcile_current_projections`, `reindex_current_projection`, `restore_projection_rebuild`; adapter `durable_local_search_index`, `durable_projection_work_repository`, `durable_search_projection_generation_repository`; Tauri `projection_runtime`, `projection_repair_operation_runtime`, `projection_repair_operation_transport_contract`, `document_search_runtime`, and restore-filtered `document_authoring_runtime`; desktop `desktop_projection_synchronizer`, `tauri_projection_transport`, `desktop_search_navigation`, `desktop_search_result_window`.
- [x] REFACTOR: not required; no product behavior change was needed.
- [x] DOCS: usecase/adapter/Tauri/desktop test indexes and PROJECT REQ-11 reflect verified current-source state.
- [x] REVIEW: current authority, stale/deleted exclusion, recovery states and restart readback align; final `git diff --check` pending.

## 결과
- 변경: tests and source/requirement documentation only; no product behavior change.
- 테스트: usecase 26/26; adapter 14/14; Tauri 21/21; desktop TypeScript 13/13. Total 74/74. Verified current-revision writer/query, stale/deleted removal, repair/reconcile restart, and idempotent restored-projection handoff with recovery.
- 문서: usecase/adapter/Tauri/desktop test indexes and PROJECT REQ-11 updated; no package receipt.
- 위험/다음: local REST allowlist/access/parity (Task 015) and Search/commit freshness p95 (Task 016) remain in Phase 6.
