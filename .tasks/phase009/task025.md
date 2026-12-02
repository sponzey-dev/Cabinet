# 작업 025: Durable opaque resource-map recovery
Status: Completed

## 목표와 범위
- [x] FTS5 opaque asset resource map이 reopen 뒤에도 local resolution을 유지하고 asset tombstone 뒤에는 제거되는 것을 고정한다.
- [x] stale/missing resource가 Markdown read 또는 asset action으로 오해되지 않도록 focused regression을 추가한다.
- 제외: desktop UI action execution, remote read endpoint, asset content exposure.

## 방법 선택
- 현재 순간: resource map은 selected FTS5 projection에 영속되지만 resolver test는 in-memory upsert만 검증한다.
- 대상 언어·실행 단위: Rust platform durable FTS5 integration tests.
- 지배적 위험: restart 후 opaque handle map이 사라지거나 deleted asset handle이 재사용되는 것.
- 선택한 방법론·패턴: TDD, file-backed FTS5 reopen and typed tombstone worker reuse.
- 검증 근거·종료 기준: reopened map resolves an active asset handle; archive/delete removes it and returns no action target.

## 검증
- [x] RED: durable map reopen and tombstone behavior had no focused regression.
- [x] GREEN: file-backed asset worker test captures an opaque resource, resolves it after reopen, then proves archive tombstone removes it before and after a second reopen.
- [x] REFACTOR: reuse existing typed asset work/tombstone path and resolver; no alternate deletion path added.
- [x] DOCS: Not required: source ownership did not change; only durable test coverage was strengthened.
- [x] REVIEW: opaque resource is never decoded outside FTS5; focused regression and diff check pass.

## 결과
- 변경: file-backed FTS5 asset lifecycle test now verifies opaque resource-map reopen and tombstone removal.
- 테스트: `cargo test --locked --offline -p cabinet-platform --test fts5_search_index_tests --test knowledge_result_action_tests --test fts5_document_projection_runtime_tests --test mvp_end_to_end_smoke --test startup_repair_smoke` -> PASS (19).
- 문서: Not required: no source contract/path/responsibility change.
- 위험/다음: production desktop command composition remains the next consumer integration gap.
