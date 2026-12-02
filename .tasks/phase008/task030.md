# 작업 030: REST/MCP Trusted Audience Binding
Status: Completed

## 목표와 범위
- [x] REST v1 knowledge mappers는 `cabinet-server` audience가 아닌 trusted context를 거부한다.
- [x] MCP knowledge mapper는 `mcp` audience가 아닌 trusted context를 거부한다.
- 제외: authentication provider, workspace membership lookup, listener, OAuth and deployment.

## 방법 선택
- 현재 순간: payload authority is separated, but protocol-specific mappers accept a trusted context minted for another audience.
- 대상 언어·실행 단위: Rust adapter/server mapper guards and focused tests.
- 지배적 위험: an authenticated context for one protocol is replayed at another public boundary.
- 선택한 방법론·패턴: TDD, explicit audience guard before request mapping or usecase I/O.
- 검증 근거·종료 기준: wrong audience returns access-denied public meaning before port I/O or common input creation.

## 검증
- [x] RED: wrong trusted audience is accepted by REST/MCP mapper.
- [x] GREEN: focused mapper security tests pass.
- [x] REFACTOR: audience stays in TrustedAccessContext, never a public payload field.
- [x] DOCS: source indexes and task state synchronized.
- [x] REVIEW: no auth implementation, listener or credential logging added.

## 결과
- 변경: MCP mapper requires `mcp`; REST v1 search/current/related mappers require `cabinet-server`; mismatch maps to access denied.
- 테스트: `cargo test -p cabinet-adapters --test mcp_knowledge_mapper_tests --locked --offline`, `cargo test -p cabinet-server --test v1_knowledge_search_mapper_tests --test v1_current_knowledge_mapper_tests --test v1_related_knowledge_mapper_tests --locked --offline` -> PASS
- 문서: adapters와 server source index 동기화 완료.
- 위험/다음: authentication provider and workspace membership validation remain separate adapter/composition work; no listener exists.
