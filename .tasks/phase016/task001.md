# 작업 001: 문서 삭제 시 공유 asset·이력 보존
Status: Completed

## 목표와 범위
- [x] 한 문서 삭제 시 삭제 문서의 version history는 보존되고, 공유 asset의 다른 문서 association·metadata·object bytes는 계속 읽힌다.
- [ ] 다른 문서가 공유하는 association, asset metadata와 object bytes는 삭제 전/후·재시작 뒤 보존된다.
- 제외: UI 재설계, history purge, asset 원본 삭제, user app-data, package smoke orchestration.

## 방법 선택
- 현재 순간: document delete runtime은 current projection을 제거하고 delete event를 발행하지만 asset association catalog는 event sink에서 처리되는지 확인이 필요하다.
- 대상 언어·실행 단위: Rust integration test, `apps/desktop/src-tauri/tests/document_attachment_mutation_runtime_tests.rs`와 desktop mutation/event-sink adapter.
- 지배적 위험: 삭제 경로가 version history 또는 다른 문서의 asset reference/object를 잘못 제거할 수 있다.
- 선택한 방법론·패턴: TDD characterization/regression; current document delete와 asset unlink의 책임 경계를 유지하고 최소 port/event fan-out 보완만 허용한다.
- 검증 근거·종료 기준: stale conflict 무변경, delete success, other-doc detail/reference, metadata/bytes, history durable readback을 재시작 뒤 확인한다. 삭제 문서 association의 별도 정책은 계약 근거 없이 바꾸지 않는다.

## 검증
- [x] BASELINE: `deleting_document_preserves_shared_asset_reference_and_history_after_runtime_reopen` 1/1 및 전체 `document_attachment_mutation_runtime_tests` 7/7 통과.
- [x] GREEN: 기존 delete adapter/usecase가 이 계약을 만족해 제품 코드 수정은 필요하지 않았다.
- [x] REFACTOR: Not required: production code와 directory responsibility는 바뀌지 않았다.
- [x] DOCS: PROJECT REQ-08과 ROADMAP evidence를 current-source 28 Rust/85 TypeScript로 갱신. Tauri test source index는 같은 파일/경계 내 추가라 변경 불필요.
- [x] REVIEW: delete guard, surviving doc association, history count, asset metadata/bytes, runtime reopen을 확인했다. 실제 process restart/package는 다음 task 범위다.

## 결과
- 변경: 공유 asset이 연결된 두 문서 중 하나를 삭제하는 durable regression 추가; production behavior는 변경 없음.
- 테스트: `document_attachment_mutation_runtime_tests` 7/7 PASS. 이전 current-source focused baseline: delete 3/3, mutation 9/9, projection 9/9 Rust; desktop deletion/controller/wiring 85/85 TypeScript.
- 문서: PROJECT.md, ROADMAP.md, `.tasks/plan.md` 증거를 갱신. source index 변경 불필요.
- 위험/다음: packaged process-restart delete→projection drain→history/shared asset readback은 미검증; task002에서 smoke pipeline에 연결한다.
