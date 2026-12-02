# 작업 023: FTS5 v2 asset knowledge search
Status: Completed

## 목표와 범위
- [x] selected FTS5 `KnowledgeSearchPort`가 요청된 document/asset source kind를 engine-side로 검색하고 safe typed 결과를 반환한다.
- [x] asset-only, mixed source-kind, workspace isolation과 opaque asset handle을 focused test로 고정한다.
- 제외: asset Markdown current-read, network listener, permission UI.

## 방법 선택
- 현재 순간: FTS5는 legacy asset search와 document-only `KnowledgeSearchPort`를 구현하지만 v2 asset source kind는 empty result로 끝난다.
- 대상 언어·실행 단위: Rust platform selected adapter and knowledge-search integration tests.
- 지배적 위험: asset metadata query가 document catalog scan 또는 raw asset/path/internal identifier leak를 만들거나 source kind를 무시하는 것.
- 선택한 방법론·패턴: TDD, typed FTS5 asset rows, opaque resource/citation construction and source-kind filter.
- 검증 근거·종료 기준: asset-only/mixed queries use indexed metadata, preserve workspace isolation, and expose only safe opaque asset references.

## 검증
- [x] RED: asset-only v2 query returned an empty page against the document-only adapter.
- [x] GREEN: FTS5 v2 query uses a source-kind constrained SQL union for document and asset metadata and returns typed safe results.
- [x] REFACTOR: shared revision-bound cursor now records source kind plus identifier; unused document-only error mapper removed.
- [x] DOCS: `crates/cabinet-platform/src/source.md` records v2 document/asset SQL-union ownership.
- [x] REVIEW: asset-only/mixed workspace tests, focused FTS5/document worker/MVP/startup repair regressions and diff check pass.

## 결과
- 변경: v2 `KnowledgeSearchPort` searches requested document and `AssetMetadata` FTS tables in one bounded engine-side union and creates kind-aware opaque resource handles.
- 테스트: `cargo test --locked --offline -p cabinet-platform --test fts5_search_index_tests` -> PASS (13); FTS5 document worker/MVP/startup-repair -> PASS (4).
- 문서: `crates/cabinet-platform/src/source.md` updated.
- 위험/다음: asset source result must remain non-Markdown-readable; next composition work should ensure external/desktop consumers retain that boundary.
