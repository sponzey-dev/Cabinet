# 작업 047: MCP Initialize Dispatcher Contract
Status: Completed

## 목표와 범위
- [x] response-required `initialize` request의 object params에서 protocolVersion을 검증하고 fixed initialize result를 JSON-RPC success response로 조립한다.
- [x] missing/non-string/different protocol version과 unknown method를 fail-closed 한다.
- 제외: `initialized` notification state, tools/resources methods, error response rendering, stdio I/O와 storage access.

## 방법 선택
- 현재 순간: request decoder, profile, result renderer, success response are complete but do not form a protocol action.
- 대상 언어·실행 단위: server adapter pure bootstrap dispatcher.
- 지배적 위험: protocol version mismatch를 성공으로 수락하거나 before-initialize methods를 실행하는 것.
- 선택한 방법론·패턴: exact supported revision guard then one-way result/response composition.
- 검증 근거·종료 기준: only exact `initialize` with required version returns a correlated response; malformed/unknown input returns a stable dispatcher error.

## 검증
- [x] RED: initialize dispatcher is absent.
- [x] GREEN: focused dispatch tests pass (`cargo test -p cabinet-server --test mcp_initialize_dispatcher_tests --locked --offline`, 2 passed).
- [x] REFACTOR: no stdio, storage, environment or usecase dependency.
- [x] DOCS: server source index updated.
- [x] REVIEW: request params remain internal and no payload is logged or reflected.
