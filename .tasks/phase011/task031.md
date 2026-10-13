# 작업 031: V2 Asset/Recent Typed URI Semantic Fixture
Status: Completed

## 목표와 범위
- [x] v2 asset metadata output이 asset typed URI를 사용한다.
- [x] v2 recent document/asset output이 explicit source kind에 맞는 typed URI를 사용한다.
- [x] common mapper fixture가 schema fields, opaque cursor 및 unsafe locator/write field exclusion을 함께 고정한다.
- 제외: REST route/serializer, MCP stdio framing, URI input parsing, listener.

## 방법 선택
- 현재 순간: strict v2 URI codec과 recent source kind는 준비됐지만 MCP-neutral v2 output mapper는 still trusted `resource:v1:` handles를 public output에 복사한다.
- 대상 언어·실행 단위: adapters pure output mapper and fixture tests.
- 지배적 위험: asset kind hardcode가 recent document를 asset endpoint로 향하게 하거나 source-kind-free change name inference가 되살아나는 것.
- 선택한 방법론·패턴: mapper is the public presentation boundary; it maps only explicit common source kinds through the pure codec while keeping the underlying port handles trusted and v1 outputs unchanged.
- 검증 근거·종료 기준: asset/document fixtures produce exact `cabinet://knowledge/v2/{asset|document}/…` URIs, v1 output fixture remains unchanged, and cursor/revision values remain opaque.

## 검증
- [x] RED: v2 mapper fixture expects typed URI but current output exposes `resource:v1:` handles.
- [x] GREEN: asset/recent mapper applies the codec with explicit kinds.
- [x] REFACTOR: one local pure kind mapping; no transport or storage concerns.
- [x] DOCS: adapter source index updates the public presentation boundary.
- [x] REVIEW: no kind guessing, no URI decode, no v1 mutation or listener.

## 결과
- 변경: v2 asset metadata와 recent item mapper outputs가 strict codec으로 typed public URI를 만들고, recent URI kind는 only `KnowledgeRecentChangeSourceKind`에서 결정된다.
- 테스트: `cargo test -p cabinet-adapters --test mcp_knowledge_output_mapper_tests --locked --offline` -> PASS (5); `cargo test -p cabinet-adapters --test v2_public_resource_uri_tests --locked --offline` -> PASS (2); `cargo test -p cabinet-platform --features p1-fts5 --test fts5_knowledge_recent_changes_tests --locked --offline` -> PASS (3).
- 문서: adapters source index updated.
- 위험/다음: actual REST route와 stdio MCP process는 아직 없으며, Phase 2 runtime/audit composition을 transport 전에 고정한다.
