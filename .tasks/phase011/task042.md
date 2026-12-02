# 작업 042: MCP JSON-RPC Envelope Boundary Contract
Status: Completed

## 목표와 범위
- [x] bounded stdio line을 JSON-RPC 2.0 object envelope으로 파싱하는 server adapter 경계를 고정한다.
- [x] malformed JSON, top-level array, missing/wrong protocol version은 fail-closed 한다.
- 제외: method dispatch, batch policy, capability negotiation, stdin/stdout I/O, tool/resource execution과 payload logging.

## 방법 선택
- 현재 순간: MCP stdio line boundary와 tool registry는 완료됐고, envelope validation은 endpoint policy와 독립적이다.
- 대상 언어·실행 단위: `serde_json`을 server adapter 경계에서만 사용하는 opaque parsed-message value object.
- 지배적 위험: malformed payload 또는 non-JSON-RPC JSON이 dispatcher로 전달되는 것.
- 선택한 방법론·패턴: strict `jsonrpc: "2.0"` object gate; raw JSON/value는 public accessor로 노출하지 않는다.
- 검증 근거·종료 기준: valid request method is discoverable; malformed/object/version violations return stable non-content errors.

## 검증
- [x] RED: envelope module is absent.
- [x] GREEN: focused envelope tests pass (`cargo test -p cabinet-server --test mcp_json_rpc_envelope_tests --locked --offline`, 2 passed).
- [x] REFACTOR: parsing boundary has no stdio, storage, usecase or logging side effect.
- [x] DOCS: server source index updated.
- [x] REVIEW: no raw payload/error echo and no method allow-list decision here.
