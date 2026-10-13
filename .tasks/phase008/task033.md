# 작업 033: REST Search Page Schema Parity
Status: Completed

## 목표와 범위
- [x] REST v1 search response가 MCP와 동일하게 search item schema와 page-envelope schema를 분리해 노출한다.
- [x] page schema가 OpenAPI `SearchPage`의 items/source revision/opaque next cursor 계약과 동일함을 테스트한다.
- 제외: HTTP serialization, listener, cursor persistence와 search engine replacement.

## 방법 선택
- 현재 순간: MCP output exposes separate page schema fields but REST v1 response exposes only item schema despite containing page values.
- 대상 언어·실행 단위: Rust server mapper and focused contract test.
- 지배적 위험: REST/OpenAPI pagination envelope drifts from MCP and consumers cannot verify response layout.
- 선택한 방법론·패턴: TDD, server response accessor references the transport-neutral schema catalog.
- 검증 근거·종료 기준: REST item and page field accessors equal v1 catalog arrays.

## 검증
- [x] RED: REST response has no page-schema accessor.
- [x] GREEN: focused server mapper test passes.
- [x] REFACTOR: no HTTP serialization/listener is added.
- [x] DOCS: source index and task state synchronized.
- [x] REVIEW: no raw cursor state or storage locator exposed.

## 결과
- 변경: REST v1 search response now exposes a catalog-backed page schema accessor matching MCP/OpenAPI pagination layout.
- 테스트: `cargo test -p cabinet-server --test v1_knowledge_search_mapper_tests --locked --offline` -> PASS
- 문서: server source index 동기화 완료.
- 위험/다음: listener and serialization remain intentionally outside P0 contract implementation.
