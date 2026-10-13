# 작업 020: Durable document work to FTS5 projection
Status: Completed

## 목표와 범위
- [x] 기존 durable document projection work를 읽어 current document를 FTS5에 upsert/delete하는 worker 조립 경로를 만든다.
- [x] 수정·삭제와 재시작 뒤 current-only search readback을 focused test로 고정한다.
- 제외: public DTO, shared service, generation activation state machine.

## 방법 선택
- 현재 순간: FTS5는 default-selected durable adapter이고 asset work worker는 있으나 document work의 selected-engine consumer는 확인되지 않았다.
- 대상 언어·실행 단위: Rust usecase/port composition 및 platform FTS5 integration tests.
- 지배적 위험: canonical commit 이후 pending document work가 FTS5에 반영되지 않거나 삭제 문서가 재시작 뒤 노출되는 것.
- 선택한 방법론·패턴: TDD, existing projection-work port 재사용, current-only worker/readback.
- 검증 근거·종료 기준: duplicate/upsert/delete work가 canonical current state만 FTS5에 반영하고 reopen 뒤에도 stale result가 없다.

## 검증
- [x] RED: no selected-engine document-work consumer existed at the platform composition boundary.
- [x] GREEN: `run_fts5_document_projection_worker` composes the existing worker/guard/parser/writer with FTS5; durable integration covers create, update, delete and reopen readback.
- [x] REFACTOR: reuses generic projection worker, version processor and current-version guarded writer without duplicating domain rules.
- [x] DOCS: `crates/cabinet-platform/src/source.md` records the new composition boundary.
- [x] REVIEW: targeted diff/check and FTS5/MVP/startup-repair regression pass; query path remains the index adapter.

## 결과
- 변경: platform FTS5 document projection composition helper plus durable create/update/delete/reopen integration test.
- 테스트: `cargo test --locked --offline -p cabinet-platform --test fts5_document_projection_runtime_tests --test fts5_search_index_tests --test mvp_end_to_end_smoke --test startup_repair_smoke` -> PASS (15).
- 문서: `crates/cabinet-platform/src/source.md` updated.
- 위험/다음: desktop and external read/search composition must consume the same selected FTS5 projection rather than legacy adapters.
