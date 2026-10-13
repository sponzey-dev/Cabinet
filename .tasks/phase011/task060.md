# 작업 060: MCP Knowledge Tool Operation Dispatcher
Status: Completed

- [x] response-required `tools/call`을 typed arguments, shared usecase executor, v2 MCP result mapper로 조립한다.
- [x] malformed/unknown tool input은 executor 호출 전에 stable dispatcher error로 반환한다.
- 제외: storage composition, stdio session wiring, resources/read and audit/rate enforcement.

## 방법 선택
- 현재 순간: typed request/argument/executor/result seams exist, but the dispatcher module is absent and its focused test fails to import it.
- 대상 언어·실행 단위: Rust `cabinet-server` MCP adapter, injected current-knowledge port set.
- 지배적 위험: malformed or unknown JSON escaping to a port, or an execution failure leaking storage detail into the next transport layer.
- 선택한 방법론·패턴: RED compile/behavior test, then a narrow dispatcher that maps adjacent typed errors only; stdio/session/storage remain callers.
- 검증 근거·종료 기준: focused dispatcher test proves unknown calls do not invoke a port and valid search returns a correlated v2 structured result.

## 검증
- [x] RED: `cargo test -p cabinet-server --test mcp_knowledge_operation_dispatcher_tests --locked --offline` fails because `mcp_knowledge_operation_dispatcher` is not exported.
- [x] GREEN: dispatcher focused test passes (3).
- [x] REFACTOR: retains typed errors and no JSON/stdout/storage ownership.
- [x] DOCS: server source index records the dispatcher boundary.
- [x] REVIEW: error mappings preserve no untrusted input/detail.

## 결과
- 변경: `mcp_knowledge_operation_dispatcher`, executor borrowed-port seam, focused contract tests.
- 테스트: dispatcher PASS (3); executor PASS (1); result mapper PASS (1).
- 문서: `crates/cabinet-server/src/source.md` updated.
- 위험/다음: session wiring remains a separate task.
