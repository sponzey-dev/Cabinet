# 작업 053: Bounded MCP Stdio Runtime Contract
Status: Completed

## 목표와 범위
- [x] `Read`/`Write` boundary에서 MCP bootstrap session을 newline-delimited bytes로 실행하고 stdout에 response JSON lines만 기록한다.
- [x] EOF closes session, oversized line stops before unbounded buffering, and valid initialize/initialized/tools-list input emits exactly two JSON-RPC lines를 test한다.
- 제외: public process binary, tool/resource execution, cancellation, stderr logging, storage/usecase and desktop composition.

## 방법 선택
- 현재 순간: session is fully I/O-free; stdio transport remains the only missing boundary for an actual framed protocol loop.
- 대상 언어·실행 단위: generic `Read`/`Write` server adapter runtime.
- 지배적 위험: stdout contamination, unbounded line allocation, EOF without lifecycle closure, or JSON serialization newline injection.
- 선택한 방법론·패턴: byte-by-byte bounded reader, compact JSON serialization, one response + one terminal newline per session output.
- 검증 근거·종료 기준: output lines are parseable JSON-RPC only and no bytes are written for notifications/EOF/oversize failure.

## 검증
- [x] RED: stdio runtime is absent.
- [x] GREEN: focused runtime tests pass (`cargo test -p cabinet-server --test mcp_stdio_runtime_tests --locked --offline`, 2 passed).
- [x] REFACTOR: I/O stays in runtime; session/dispatch/usecase remain separate.
- [x] DOCS: server source index updated.
- [x] REVIEW: output has no logging/banner and input buffer is capped before allocation growth.
