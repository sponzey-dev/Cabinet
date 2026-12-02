# 작업 030: MCP knowledge-search adapter evidence
Status: Completed

## 목표와 범위
- [x] existing public knowledge search contract를 MCP trusted-context tool adapter로 노출할 구현 상태를 확인·보완한다.
- [x] REST와 MCP mapper가 같은 safe output·오류 계약을 지키는 focused test를 고정한다.
- 제외: network listener, shared deployment, 조직/RBAC UI.

## 방법 선택
- 현재 순간: REST v1 mapper/route exists; MCP listener is intentionally deferred, so only in-process trusted MCP adapter is in scope.
- 대상 언어·실행 단위: Rust server adapter contract and focused mapper tests.
- 지배적 위험: MCP payload가 audience/scope를 위조하거나 REST와 다른 raw identity를 노출하는 것.
- 선택한 방법론·패턴: TDD, trusted access context, existing v1 public schema/usecase mapper.
- 검증 근거·종료 기준: MCP adapter receives trusted context outside payload and serializes only public-safe search fields/errors.

## 검증
- [x] RED: no MCP tool adapter directly bound trusted `mcp` audience to the public search mapper.
- [x] GREEN: MCP tool accepts `mcp` context, rejects other audiences, and returns v1-safe response fields.
- [x] REFACTOR: v1 request/query and response/page mapping are reusable transport-neutral primitives.
- [x] DOCS: server source index updated in the implementation task scope.
- [x] REVIEW: no listener, raw identity/path/body, or payload authority escalation.

## 결과
- 변경: in-process MCP knowledge-search tool adapter sharing public v1 schema.
- 테스트: `cargo test --locked --offline -p cabinet-server --test v1_knowledge_search_mapper_tests` -> PASS (5)
- 문서: `crates/cabinet-server/src/source.md` requires MCP adapter row synchronization.
- 위험/다음: selected FTS5 performance evidence remains the highest P1 acceptance gap.
