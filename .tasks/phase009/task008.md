# 작업 008: FTS5 document tag projection
Status: Completed

## 목표와 범위

- [x] FTS5 document projection이 bounded parser-derived tag metadata를 index하고 tag-only query를 indexed path에서 반환한다.
- [x] title/body/tag query가 workspace filter와 existing deterministic search-after order를 유지한다.
- 제외: asset metadata indexing, production composition, durable manifest/restart recovery.

## 방법 선택

- 현재 순간: task007의 `SearchDocumentRecord`는 tags를 갖지만 in-memory FTS5 schema는 title/path/body만 저장한다.
- 대상 언어·실행 단위: platform FTS5 schema/upsert/query adapter와 focused integration test.
- 지배적 위험: tag query 때문에 canonical Markdown이나 path를 query-time scan하거나 raw FTS syntax를 노출하는 것.
- 선택한 방법론·패턴: TDD, engine-side indexed field, existing phrase-safe query mapper.
- 검증 근거·종료 기준: tag-only record가 FTS5 query에서 나오며 title/body results와 cursor/workspace isolation은 그대로 통과한다.

## 검증

- [x] RED: tag-only search integration test.
- [x] GREEN: tag column schema and projection mapper.
- [x] REFACTOR: existing row/query helper를 유지해 title/body/tag가 같은 engine query path를 사용한다.
- [x] DOCS: source index·task/state 동기화.
- [x] REVIEW: no query-time parser/body scan, path/public leakage or production switch.

## 결과

- 변경: FTS5 virtual table에 `tags` field를 추가하고 bounded projection tag를 index-time text로 전달했다.
- 테스트: FTS5 adapter 8 PASS.
- 문서: platform source index 동기화.
- 위험/다음: asset metadata and durable lifecycle remain separate.
