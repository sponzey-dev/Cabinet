# 작업 049: MCP JSON-RPC Error Response Contract
Status: Completed

## 목표와 범위
- [x] malformed request, method not found, invalid params와 unsupported protocol version을 stable JSON-RPC error envelope로 렌더링한다.
- [x] error response는 result/raw input/error detail을 포함하지 않으며 optional valid request ID 또는 null만 출력함을 test한다.
- 제외: dispatcher error mapping, stdio write, logs, retry policy와 storage/usecase errors.

## 방법 선택
- 현재 순간: successful initialization/tools-list response will need a complementary no-leak failure wire contract.
- 대상 언어·실행 단위: server adapter closed safe error catalog and JSON-RPC error mapper.
- 지배적 위험: malformed input/payload or private system failure text가 stdout protocol error에 반사되는 것.
- 선택한 방법론·패턴: fixed integer code + fixed public message; no arbitrary `data` field.
- 검증 근거·종료 기준: each known safe category renders only jsonrpc/id/error.code/error.message and never result/data/raw payload.

## 검증
- [x] RED: error response mapper is absent.
- [x] GREEN: focused error response tests pass (`cargo test -p cabinet-server --test mcp_json_rpc_error_response_tests --locked --offline`, 2 passed).
- [x] REFACTOR: no dispatcher, stdio, logger, storage or usecase dependency.
- [x] DOCS: server source index updated.
- [x] REVIEW: error messages contain no user/request/runtime values.
