# 작업 048: MCP Tools List Schema Contract
Status: Completed

## 목표와 범위
- [x] fixed registry의 네 read/query tool을 v2 public URI와 existing page limits에 맞는 MCP `tools/list` result로 렌더링한다.
- [x] document URI-only read/related, bounded search/recent arguments와 write/path/internal-ID exclusion을 test한다.
- 제외: `tools/list` dispatcher, argument parse/execution, actual resource read와 stdio I/O.

## 방법 선택
- 현재 순간: fixed tool names are known but MCP clients cannot discover their usable safe inputs.
- 대상 언어·실행 단위: server adapter deterministic tool-definition mapper.
- 지배적 위험: v1 opaque handle, write operation, raw path/internal ID 또는 unbounded input schema가 public surface에 다시 드러나는 것.
- 선택한 방법론·패턴: closed registry → deterministic JSON Schema definitions, v2 document URI pattern and port limit constants.
- 검증 근거·종료 기준: exactly four tools have object schemas; public contract includes v2 URI and excludes write/private locator vocabulary.

## 검증
- [x] RED: tools-list result mapper is absent.
- [x] GREEN: focused tools-list schema tests pass (`cargo test -p cabinet-server --test mcp_tools_list_result_tests --locked --offline`, 2 passed).
- [x] REFACTOR: no request parsing, storage, usecase or stdio dependency.
- [x] DOCS: server source index updated.
- [x] REVIEW: no mutable capability or unapproved tool is rendered.
