# 작업 022: Release smoke selected projection handoff
Status: Completed

## 목표와 범위
- [x] release smoke의 manual document search upsert를 durable projection worker 기반 FTS5 handoff로 교체한다.
- [x] clean initialization과 corruption repair가 selected projection worker 경로에서 search readback을 유지하도록 고정한다.
- 제외: desktop UI command redesign, remote listener, generation activation state machine.

## 방법 선택
- 현재 순간: FTS5 document/asset worker composition은 존재하지만 release smoke는 current document를 직접 index upsert한다.
- 대상 언어·실행 단위: Rust platform release smoke composition/tests.
- 지배적 위험: smoke만 worker를 우회해 실제 selected projection recovery를 증명하지 못하는 것.
- 선택한 방법론·패턴: TDD, existing durable work repository and FTS5 worker composition reuse.
- 검증 근거·종료 기준: clean and repaired local roots enqueue current work, process it through FTS5, and return only current search results.

## 검증
- [x] RED: release smoke characterization showed direct current-document search upserts bypassing durable work.
- [x] GREEN: clean MVP and startup-repair flows enqueue current versioned search work, set current-version pointers, and process it with selected FTS5.
- [x] REFACTOR: removed the manual record/upsert helper; reuse existing worker policy and stable smoke error mapping.
- [x] DOCS: `crates/cabinet-platform/src/source.md` records the durable selected-worker release boundary.
- [x] REVIEW: targeted diff/check and FTS5/document-worker/MVP/startup-repair regression pass; no legacy index remains on the release-smoke path.

## 결과
- 변경: release smoke now creates durable projection work and invokes the current-version guarded FTS5 document worker for both MVP and rebuild paths.
- 테스트: `cargo test --locked --offline -p cabinet-platform --test fts5_document_projection_runtime_tests --test fts5_search_index_tests --test mvp_end_to_end_smoke --test startup_repair_smoke` -> PASS (15).
- 문서: `crates/cabinet-platform/src/source.md` updated.
- 위험/다음: actual desktop/external controllers must share this selected projection composition rather than legacy adapter instances.
