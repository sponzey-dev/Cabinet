# 작업 040: MCP Read-only Tool Registry Contract
Status: Completed

## 목표와 범위
- [x] bundled MCP의 네 read/query tool name과 write exclusion을 transport-free registry로 고정한다.
- [x] unknown/write names가 fail-closed 함을 test한다.
- 제외: stdio JSON-RPC, tool execution, resource read, listener, endpoint policy.

## 방법 선택
- 현재 순간: Phase 4 inventory shows no tool registry; this contract is endpoint-independent.
- 대상 언어·실행 단위: server adapter pure registry.
- 지배적 위험: write tool name가 public capability로 새거나 MCP operation alias가 drift하는 것.
- 선택한 방법론·패턴: closed enum and exact public name lookup.
- 검증 근거·종료 기준: exactly four configured read/query names are discoverable, unknown/write names are absent.

## 검증
- [x] RED: no MCP registry module exists.
- [x] GREEN: focused registry tests pass (`cargo test -p cabinet-server --test mcp_tool_registry_tests --locked --offline`, 1 passed).
- [x] REFACTOR: no transport/storage/framework dependency.
- [x] DOCS: server source index updated.
- [x] REVIEW: no write variant or authority payload.
