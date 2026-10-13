# 작업 027: MCP Search Pagination Envelope
Status: Completed

## 목표와 범위
- [x] MCP search output이 current source revision과 opaque next cursor를 safe page envelope로 제공한다.
- [x] page envelope는 item schema와 구분되며 raw path, storage locator 또는 decoded cursor state를 노출하지 않는다.
- 제외: listener, JSON-RPC framing, cursor persistence와 search engine replacement.

## 방법 선택
- 현재 순간: REST v1 search response has revision/cursor, but MCP output exposes only items and cannot preserve pagination parity.
- 대상 언어·실행 단위: Rust public schema catalog, MCP output mapper and snapshot test.
- 지배적 위험: MCP consumer가 page cursor/revision을 잃거나 implementation locator를 cursor 대신 노출하는 문제.
- 선택한 방법론·패턴: TDD, immutable page-envelope field catalog plus opaque passthrough from common page DTO.
- 검증 근거·종료 기준: MCP response includes source revision and next cursor exactly as opaque safe values; no item-field drift.

## 검증
- [x] RED: MCP output lacks page schema/current revision/cursor accessors.
- [x] GREEN: focused MCP output and catalog tests pass.
- [x] REFACTOR: item and page schemas remain separate and transport-neutral catalog stays pure.
- [x] DOCS: source index and task state synchronized.
- [x] REVIEW: no listener, JSON-RPC framing or raw locator is added.

## 결과
- 변경: MCP search output이 item field와 별도 page field catalog를 사용하며 source revision과 opaque next cursor를 전달한다.
- 테스트: `cargo test -p cabinet-core --test public_knowledge_schema_tests --locked --offline`, `cargo test -p cabinet-adapters --test mcp_knowledge_output_mapper_tests --locked --offline` -> PASS
- 문서: core와 adapters source index 동기화 완료.
- 위험/다음: related query is bounded but unpaged; whether it needs cursor pagination must be explicit in the next contract task.
