# 작업 041: P1 asset-only relevance cutover
Status: Completed

## 목표와 범위
- [x] asset-only selected v2 search를 rowid order에서 primary-label/safe-media-type relevance tier search-after로 전환한다.
- [x] asset exact filename이 safe media-type-only match보다 먼저 나오는 deterministic page를 검증한다.
- 제외: asset metadata schema, document behavior, UI changes.

## 방법 선택
- 현재 순간: task040 aligns document-only and mixed v2 ranking, but asset-only remains the last rowid-ranked selected query path.
- 대상 언어·실행 단위: `Fts5SearchIndex` asset-only v2 query and cursor tests.
- 지배적 위험: source-kind-filtered asset results have different relevance/pagination semantics from mixed results.
- 선택한 방법론·패턴: RED reverse-insertion filename/media-type fixture; GREEN tiered adapter-private SQL search-after with opaque existing cursor.
- 검증 근거·종료 기준: asset exact primary label precedes media-type-only result and focused FTS suite passes.

## 검증
- [x] RED: asset-only rowid order returned media-type match before exact filename.
- [x] GREEN: asset-only selected v2 query now applies filename exact/partial then remaining safe media-type tier with revision-bound search-after.
- [x] REFACTOR: removed all superseded rowid cursor fields after document, asset and mixed v2 paths use tiered ordering.
- [x] DOCS: platform source index, task/state updated.
- [x] REVIEW: only safe presentation title and opaque resource/cursor cross the boundary; raw asset identity and engine details remain private.

## 결과
- 변경: asset-only v2 selected search shares the deterministic relevance/search-after model used by document and mixed queries.
- 테스트: RED failed; `cargo test --locked --offline -p cabinet-platform --test fts5_search_index_tests` -> PASS (21); target `git diff --check` -> PASS.
- 문서: `crates/cabinet-platform/src/source.md`, task/state updated.
- 위험/다음: v2 document snippet is still the visible title rather than a bounded matching Markdown context; release gates remain.
