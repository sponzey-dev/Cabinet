# 작업 051: MCP Session Lifecycle State Contract
Status: Completed

## 목표와 범위
- [x] bundled stdio MCP의 `AwaitingInitialize → AwaitingInitialized → Operating → Closed` 전이를 pure state machine으로 고정한다.
- [x] initialize 전/initialized 전 request와 closed 이후 event를 fail-closed 하고 EOF는 어느 활성 상태에서도 Closed로 전이함을 test한다.
- 제외: JSON-RPC parse/dispatch, stdout/error mapping, cancellation and I/O loop.

## 방법 선택
- 현재 순간: individual initialize/tools-list dispatchers exist but there is no lifecycle gate enforcing MCP ordering.
- 대상 언어·실행 단위: server adapter pure state/event/transition result.
- 지배적 위험: initialize 전에 tool call을 허용하거나 EOF 이후 state가 재개되는 것.
- 선택한 방법론·패턴: explicit states/events, deterministic transition and stable error code.
- 검증 근거·종료 기준: required notification opens operation; invalid order preserves state; EOF reaches terminal Closed.

## 검증
- [x] RED: session lifecycle module is absent.
- [x] GREEN: focused lifecycle tests pass (`cargo test -p cabinet-server --test mcp_session_lifecycle_tests --locked --offline`, 2 passed).
- [x] REFACTOR: no JSON, stdio, storage, usecase or logging dependency.
- [x] DOCS: server source index updated.
- [x] REVIEW: every nonterminal state handles EOF and terminal state rejects activity.
