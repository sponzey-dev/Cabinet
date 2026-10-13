# 작업 046: P1 MCP safe bounded-snippet boundary
Status: Completed

## 목표와 범위
- [x] selected FTS5 document context snippet이 in-process MCP search mapper를 거쳐도 bounded/plain safe output으로 유지되는지 검증한다.
- [x] Markdown link target, document path 및 internal identity가 MCP response에 노출되지 않음을 검증한다.
- 제외: MCP listener deployment, authentication/RBAC product scope, public schema expansion.

## 방법 선택
- 현재 순간: task042/045 changed selected document snippet presentation; external MCP mapper is a distinct public-safe boundary and must not reintroduce raw fields.
- 대상 언어·실행 단위: cabinet-server MCP knowledge-search tool test using selected FTS5 adapter.
- 지배적 위험: adapter-private indexed body context or Markdown link target crosses a mapper designed before contextual snippets existed.
- 선택한 방법론·패턴: RED selected FTS5 Korean/link fixture through MCP tool; GREEN preserves existing safe DTO mapping without listener/network I/O.
- 검증 근거·종료 기준: MCP output contains matching label/context but no target/path/ID/Markdown delimiters and has bounded snippet.

## 검증
- [x] RED: public safe response item lacked a snippet accessor, so an actual MCP selected-FTS context assertion could not compile.
- [x] GREEN: existing schema field now has a read-only accessor; selected FTS5 MCP fixture proves Korean link-label context, opaque resource and 240-scalar bound without target/path leakage.
- [x] REFACTOR: no schema, listener or engine type change; only the already-present safe field is observable through the response item.
- [x] DOCS: Not required: schema and user-visible output contract are unchanged; source index already states the mapper boundary.
- [x] REVIEW: test is in-process `mcp` trusted context only and makes no listener/deployment claim.

## 결과
- 변경: exposes the existing v1 safe snippet field through its response-item accessor and adds selected FTS5 MCP boundary evidence.
- 테스트: RED compile failure; `cargo test --locked --offline -p cabinet-server --test v1_knowledge_search_mapper_tests` -> PASS (6, 1 ignored); target `git diff --check` -> PASS.
- 문서: document-sync reviewed; no documentation update required because public schema is unchanged.
- 위험/다음: MCP remains in-process evidence only. Candidate decision and package/full-workspace gates remain unproven/blocked as recorded.
