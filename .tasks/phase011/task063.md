# 작업 063: Generic MCP Stdio Session Runtime
Status: Completed

## 목표와 범위
- [x] bounded stdio runtime이 bootstrap-only session과 injected knowledge session을 같은 framed I/O loop로 실행할 수 있게 한다.
- [x] default process smoke의 stdout-only/bootstrap behavior를 보존하면서 knowledge-session runtime test가 valid `tools/call` 응답을 확인한다.
- 제외: process app-data-root argument, desktop spawn, resources/read, cancellation, audit/rate enforcement.

## 방법 선택
- 현재 순간: `run_mcp_bootstrap_stdio` constructs a concrete bootstrap session, so completed `McpKnowledgeSession` and personal-local ports cannot reach stdin/stdout.
- 대상 언어·실행 단위: Rust `cabinet-server` stdio transport adapter.
- 지배적 위험: generic runtime accidentally broadens framing/output behavior or lets a caller skip EOF closure.
- 선택한 방법론·패턴: a narrow session trait with `handle_transport_bytes` and `end_of_input`, preserving the existing bootstrap convenience function.
- 검증 근거·종료 기준: focused in-memory knowledge-session stdio test emits initialize and `tools/call` JSON-RPC responses only; existing bootstrap/runtime/process tests stay green.

## 검증
- [x] RED: knowledge-session test could not import a generic runner.
- [x] GREEN: generic runner and focused knowledge-session stdio test pass (2 session tests).
- [x] REFACTOR: retains the 256 KiB byte bound, EOF closure and one-line stdout rule.
- [x] DOCS: server source index records the generic session loop.
- [x] REVIEW: runtime owns bytes/output only; sessions own lifecycle and operations.

## 결과
- 변경: `McpStdioSession` contract and generic stdio runner; bootstrap convenience preserved.
- 테스트: knowledge session PASS (2); stdio runtime PASS (2); process bootstrap PASS (1).
- 문서: `crates/cabinet-server/src/source.md` updated.
- 위험/다음: process composition and root handoff remain separate.
