# 작업 052: In-memory MCP Bootstrap Session Contract
Status: Completed

## 목표와 범위
- [x] bounded transport bytes를 initialize/initialized/tools-list lifecycle과 success/error JSON-RPC output으로 조립한다.
- [x] malformed input, operation-before-initialize, unsupported protocol and unknown operation은 safe error output이며 EOF가 terminal state가 됨을 test한다.
- 제외: actual stdio reader/writer, tools/call/resource execution, cancellation, storage/usecase and user-facing package binary.

## 방법 선택
- 현재 순간: independently verified protocol pieces can now form a real deterministic MCP session without I/O.
- 대상 언어·실행 단위: server adapter session orchestrator; JSON payload is output only, not logged.
- 지배적 위험: components drift, protocol ordering bypass, error output ID leakage or closed session reuse.
- 선택한 방법론·패턴: state machine guarded orchestrator which maps decoder/dispatcher failures to fixed error catalog.
- 검증 근거·종료 기준: valid initialize→notification→tools/list gives correct outputs; adversarial sequence gives only safe errors and EOF closes the session.

## 검증
- [x] RED: in-memory session module is absent.
- [x] GREEN: focused session tests pass (`cargo test -p cabinet-server --test mcp_bootstrap_session_tests --locked --offline`, 2 passed).
- [x] REFACTOR: no stdio I/O, storage, usecase, logger or environment dependency.
- [x] DOCS: server source index updated.
- [x] REVIEW: no payload values are in internal errors or outputs beyond protocol-defined result/error fields.
