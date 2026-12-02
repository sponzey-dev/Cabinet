# 작업 025: V2 MCP-neutral Asset and Recent Output Contract
Status: Completed

## 목표와 범위
- [x] v2 current asset metadata와 recent-change page를 MCP-neutral safe output으로 매핑한다.
- [x] mapper outputs가 `PublicKnowledgeSchema::v2()` asset/recent field catalogs와 일치함을 fixture로 고정한다.
- [x] v1 search/current/related output 계약을 변경하지 않는다.
- 제외: MCP stdio/listener, REST route/controller, token/auth lifecycle, write scope/operation

## 방법 선택
- 현재 순간: v2 core schema and desktop runtime expose asset/recent contracts, but existing MCP output mapper only exposes v1 search/current/related.
- 대상 언어·실행 단위: adapters MCP-neutral output mapper and unit contract fixture
- 지배적 위험: transport output이 asset ID/path/bytes, document version, decoded cursor state를 노출하거나 v1 shape를 mutate하는 것
- 선택한 방법론·패턴: ports safe values → mapper-owned immutable output DTO; schema-derived fields and opaque string handles; additive v2 methods/types
- 검증 근거·종료 기준: asset and recent fixtures assert exact v2 field catalogs, opaque resources/cursors, public change kind values and absence of unsafe values; current v1 mapper tests remain green.

## 검증
- [x] RED: absent v2 asset/recent mapper methods caused focused test compile failure
- [x] GREEN: minimal additive asset/recent output mapping and five mapper tests pass
- [x] REFACTOR: explicit public change-kind mapping; port validation owns bounded values
- [x] DOCS: `crates/cabinet-adapters/src/source.md` mapper boundary updated
- [x] REVIEW: v1 output remains unchanged; no transport framing, write surface, locator or internal ID

## 결과
- 변경: `McpKnowledgeOutputMapper`에 safe v2 asset metadata와 recent-change page outputs 추가
- 테스트: `cargo test -p cabinet-adapters --test mcp_knowledge_output_mapper_tests --locked --offline` -> PASS (5); input mapper regression -> PASS (5)
- 문서: `crates/cabinet-adapters/src/source.md` updated
- 위험/다음: common port handle grammar is `resource:v1:` while v2 core/OpenAPI declares `cabinet://knowledge/v2/`; task026 must introduce an explicit safe URI boundary before REST/MCP requests can round-trip v2 outputs.
