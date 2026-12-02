# 작업 054: Bundled MCP Stdio Process Bootstrap Contract
Status: Completed

## 목표와 범위
- [x] `cabinet-server --mcp-stdio`가 process bootstrap/config output 없이 bounded MCP stdio runtime을 실행한다.
- [x] subprocess client의 initialize/initialized/tools-list 흐름이 stdout JSON-RPC lines만 받고 stderr가 비어 있음을 test한다.
- 제외: tools/call/resource execution, storage/workspace composition, package placement, cancellation and desktop UI launch.

## 방법 선택
- 현재 순간: generic runtime exists but no shipped process entry selects it before legacy server bootstrap/logging.
- 대상 언어·실행 단위: existing cabinet-server binary explicit argument branch before environment/config access.
- 지배적 위험: legacy bootstrap banners/config reads contaminate stdout or make basic stdio client require setup.
- 선택한 방법론·패턴: early explicit process mode; failure uses fixed stderr code and nonzero exit with no input/result echo.
- 검증 근거·종료 기준: actual child process returns two parseable protocol lines, no banner/stderr/config setup dependency.

## 검증
- [x] RED: process ignores `--mcp-stdio` and follows legacy bootstrap.
- [x] GREEN: subprocess bootstrap test passes (`cargo test -p cabinet-server --test mcp_stdio_process_tests --locked --offline`, 1 passed).
- [x] REFACTOR: only process selection in binary; I/O stays in stdio runtime.
- [x] DOCS: server source index updated.
- [x] REVIEW: no normal stdout outside MCP response lines and no secret/path in error output.
