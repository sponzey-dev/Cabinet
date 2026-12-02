# 작업 041: MCP Stdio Line Boundary Contract
Status: Completed

## 목표와 범위
- [x] stdio MCP의 UTF-8, newline-delimited 단일 message 경계를 순수 value object로 고정한다.
- [x] embedded newline, 빈 line, malformed UTF-8, 256 KiB 초과 line을 fail-closed 한다.
- 제외: JSON-RPC parse/dispatch, stdin read loop, stdout write, tool execution, resource read와 인증.

## 방법 선택
- 현재 순간: Phase 4 actual process는 없지만 framing bound는 REST endpoint policy와 독립적이다.
- 대상 언어·실행 단위: server adapter pure transport value object.
- 지배적 위험: stdout framing 오염 또는 무제한 line이 JSON-RPC parser·로그 경계로 새는 것.
- 선택한 방법론·패턴: terminal CRLF/LF만 제거하고, 유효한 단일 UTF-8 message를 opaque value로 보존하는 bounded parser.
- 검증 근거·종료 기준: valid one-line JSON text is preserved; invalid/oversized bytes are rejected before JSON-RPC dispatch.

## 검증
- [x] RED: stdio line contract module is absent.
- [x] GREEN: focused line-boundary tests pass (`cargo test -p cabinet-server --test mcp_stdio_line_tests --locked --offline`, 2 passed).
- [x] REFACTOR: no stdio, JSON serializer, storage or tool dependency.
- [x] DOCS: server source index updated.
- [x] REVIEW: no payload logging or stdout side effect.
