# 작업 046: MCP JSON-RPC Request Decoder Contract
Status: Completed

## 목표와 범위
- [x] validated JSON-RPC envelope에서 response-required MCP request를 method, scalar/null ID와 optional object params로 분리한다.
- [x] notification/no ID, empty/non-string method, invalid ID와 non-object params는 dispatcher 전에 거부한다.
- 제외: JSON-RPC notification handling, specific MCP method/params validation, response rendering과 stdio I/O.

## 방법 선택
- 현재 순간: envelope과 response ID type은 있으나 actual dispatcher가 사용할 typed inbound request가 없다.
- 대상 언어·실행 단위: server adapter decoder; params remain crate-private to later MCP method mappers.
- 지배적 위험: malformed ID/params가 response correlation이나 method handler로 침투하는 것.
- 선택한 방법론·패턴: closed decoded request with crate-private raw params accessor.
- 검증 근거·종료 기준: valid request preserves name/ID; notification and invalid method/ID/params fail before dispatch.

## 검증
- [x] RED: request decoder is absent.
- [x] GREEN: focused decoder tests pass (`cargo test -p cabinet-server --test mcp_json_rpc_request_tests --locked --offline`, 2 passed).
- [x] REFACTOR: no stdio, storage, usecase or response side effect.
- [x] DOCS: server source index updated.
- [x] REVIEW: raw params cannot escape the server crate boundary.
