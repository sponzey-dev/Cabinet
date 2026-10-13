# 작업 021: Public Knowledge Schema Version Catalog
Status: Completed

## 목표와 범위
- [x] REST v1와 MCP read/search가 공유하는 public field set, opaque reference convention과 stable error vocabulary를 versioned catalog로 고정한다.
- [x] mapper output schema와 catalog mismatch를 fail-closed로 검증한다.
- 제외: listener, OpenAPI generation, JSON-RPC framing, transport deployment and write API.

## 방법 선택
- 현재 순간: REST and MCP mappers are individually tested but no shared version catalog prevents schema drift.
- 대상 언어·실행 단위: Rust, protocol-neutral public catalog and focused compatibility tests.
- 지배적 위험: independently evolved REST/MCP mappers silently change safe fields or error meanings.
- 선택한 방법론·패턴: TDD, immutable versioned catalog + mapper field snapshot comparison.
- 검증 근거·종료 기준: v1 allowed fields/error codes and drift rejection are explicit tests.

## 검증
- [x] RED: shared public catalog API is absent.
- [x] GREEN: minimal catalog and compatibility tests pass.
- [x] REFACTOR: adapters retain ownership of serialization; catalog has no transport implementation.
- [x] DOCS: relevant source index and declaration docs synchronized.
- [x] REVIEW: no raw locator/log leakage and no listener scope checked.

## 결과
- 변경: `cabinet-core`에 protocol-neutral v1 schema/error catalog를 추가하고 REST/MCP response schema accessor가 이를 직접 사용하게 했다.
- 테스트: `cargo test -p cabinet-core --test public_knowledge_schema_tests --locked --offline`, `cargo test -p cabinet-adapters --test mcp_knowledge_output_mapper_tests --locked --offline`, `cargo test -p cabinet-server --test v1_knowledge_search_mapper_tests --test v1_current_knowledge_mapper_tests --locked --offline` -> PASS
- 문서: core, adapters, server source index 동기화 완료.
- 위험/다음: public error 의미 catalog는 추가됐지만 listener, OpenAPI/JSON-RPC framing 및 deployment는 여전히 범위 밖이다.
