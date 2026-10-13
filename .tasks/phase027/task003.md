# 작업 003: production 문서 writer 참여 감사
Status: Completed

## 목표와 범위
- [x] 실제 Tauri 문서·첨부·import/capture 변경 entry와 constructor/startup의 공통 authority·complete scope·readback/handoff 근거를 연결한다.
- [x] selected 문서 경로의 추가 미보호 entry는 확인되지 않았다. Canvas/Search/backup 등 전체 writer 인증은 별도이며 Phase2로 넘긴다.
- 제외: Canvas/Search/backup 구현, 삭제 action, 신규 API/앱 인증/성능 인증.

## 방법 선택
- 현재 순간: task002 adapter510/Native107/추가Native45 terminal PASS, actual main import commands는 revision-guarded runtime에 연결됨.
- 대상 언어·실행 단위: Rust Native composition/port adapters와 실제 Tauri command 등록.
- 지배적 위험: 테스트/compatibility helper를 production entry와 혼동하거나 내부 scoped 구현만 보고 외부 우회를 놓침.
- 방법론·패턴: 비동작 감사, command→runtime→scoped ports 추적, 기존 terminal 회귀 근거의 scope 확인.
- 종료 기준: 모든 selected 문서 writer/startup이 동일 Root→Doc 및 complete-or-error 검증을 유지하고 변경~handoff의 lease가 확인됨. 미확인 경로는 명시.

## 검증
- [x] BASELINE: actual main import/inline-image는 revision guarded; current/legacy/Capture/attachment/direct Assets Root→Doc와 scoped handoff 근거 확인. task002 adapter510/Native107/추가Native45 terminal 확인; cfg(test) direct put_current와 query-only Navigator를 분리.
- [x] GREEN: command→runtime→exact-origin scoped ports의 complete physical/current/expected/target scope와 retained handoff 확인; owning Native tests와 adapter510 terminal에 연결.
- [x] REFACTOR: Not required: production 동작/파일 책임/public 계약 변경 없는 감사. 동일 source의 510/107/45를 새 실행으로 재합산하지 않음.
- [x] DOCS: plan/major5/state/context의 Phase1 완료·Phase2 미보호 범위 동기화. source index 경계 보존, exact147 paths/missing0/duplicates0.
- [x] REVIEW: main selected revision import, queries, cfg(test) direct writer 구분; root/Doc/complete scopes와 handoff lexical lifetime 확인, diff-check PASS.

## 결과
- 변경: 문서 감사만 수행. production 코드/테스트 동작 변경 없음; Phase1의 문서 변경·startup 검증을 닫되 전체 writer/제품 인증은 미완료.
- 근거: mutation execute(lib.rs:3419) Root→Doc/create/update with_guards; authoring execute(:5908) Root→Doc와 restore borrowed guards; attachment constructor(:9453) leased startup; direct Assets(:10135) old/new complete scope; Capture(:5385) private draft 뒤 Root→Doc/scoped ports. Navigator(:8375)는 query-only. lib.rs direct put_current(:13827)는 cfg(test) module(:13291) 안이다.
- import: main.rs import_desktop_asset(:1177)/inline_image(:1197)는 run_started_revision_guarded; compatibility run_started도 Root→Doc이지만 canonical 참조 인증 근거로 대신하지 않는다.
- restore/delete: LocalRestoreDocumentRevisionRuntime::execute_with_logger_and_handoff_with_guards는 exact-origin 검증과 old/new preflight·compensation/handoff까지 lease 유지; startup recover_with_handoff는 live operation/current 재조회 후 scope 검사. LocalCurrentDocumentDeletionAuthority::authorize는 expected history refs를 current/physical 범위와 합치고 durable current/pointer absence를 검증한다.
- 계약 근거: Native owning tests current_create_and_save_respect_root_authority_and_ready_readback, current_delete_authorizes_complete_physical_old_scope_and_allows_unrelated_reservation, legacy_commands_reject_corrupt_and_over_capacity_complete_physical_scope, native_restore_refuses_common_claim_then_retries_without_duplicate_history, attachment_startup_common_claim_defers_all_writes_then_repairs_graph_after_release 및 Capture contention/retry·import old-ref/startup/cancel tests. constructor/migration은 task001/002 terminal에 연결.
- 테스트/문서/다음: 감사에서 production 동작을 변경하지 않아 기존 adapter510/Native107/추가Native45를 재사용, 새 실행 없음. 상세 결과는 task002 귀속, 미실행 성능/앱 인증을 대신하지 않는다. Phase2 Canvas 변경·과거 revision 활성화·startup projection부터 보호한다.
