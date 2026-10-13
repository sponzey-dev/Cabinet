# 작업 001: 개인 로컬 기능과 문서 기준선
Status: Completed

## 목표와 범위
- [x] 현재 핵심 기능 source와 prior artifact evidence를 분리하고 삭제 command 연결 상태를 확인한다.
- [x] 주요 문서의 낡은 미착수/현재 인증 주장과 active/archive 경로를 정정한다.
- 제외: 기능 구현, 신규 기능 편입, package 재빌드.

## 방법 선택
- 현재 순간: phase021 task001~009 계약 작업 완료 기록과 task010 미완료 source가 있고 주요 문서는 삭제 구현을 미착수로 서술한다.
- 대상 언어·실행 단위: Markdown 주요 문서와 Rust focused compilation baseline.
- 지배적 위험: 이전 fingerprint의 통과를 현 source 또는 새 삭제 기능의 완료로 오인.
- 선택한 방법론·패턴: source/test evidence audit와 비동작 문서 정정.
- 검증 근거·종료 기준: production entrypoints/test paths 확인, focused command compile baseline, active scope/archive/receipt 링크와 주장 교차 검증.

## 검증
- [x] BASELINE: 주요 문서와 phase021 task/state 및 실제 module registration 대조. 기존 삭제 test는 unresolved module로 exit 101.
- [x] GREEN: 주요 문서 상태와 historical receipt 범위 정정. 현재 UseCase 계약 11 suites 48/48 PASS.
- [x] REFACTOR: Not required: 문서 사실 정정만 수행한다.
- [x] DOCS: PROJECT/README/ROADMAP/SCHEDULE/MVP_RELEASE 동기화.
- [x] REVIEW: stale 미착수 주장 검색, 현존 archive/receipt paths, scope/privacy 및 targeted diff/whitespace PASS.

## 결과
- 변경: 주요 문서의 삭제 진행 상태·새 5단계 계획·phase021 archive 및 prior source/artifact 범위를 통일했다.
- 테스트: `cargo test -p cabinet-usecases --test preview_original_asset_deletion_tests --test get_current_document_tests --test get_document_history_tests --test document_diff_tests --test restore_target_asset_preflight_tests --test authoritative_global_graph_tests --test canvas_lifecycle_usecase_tests --test capture_note_execution_tests --test backup_package_usecase_tests --test search_knowledge_tests --test local_knowledge_access_guard_tests --locked --offline` -> 48/48 PASS. 삭제 command baseline는 missing public module로 예상 미완료 확인.
- 문서: PROJECT 요구표는 contract-level current baseline과 과거 package를 구분한다. 주요 다섯 문서와 active plan 동기화.
- 위험/다음: baseline는 fake-port contract이며 실제 runtime/package 검증은 Phase 3–4에 남음. Phase 2에서 command 연결·실패/재시도 matrix를 완성한다.
