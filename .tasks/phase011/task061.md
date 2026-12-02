# 작업 061: MCP Session Tool-Call Injection
Status: Completed

## 목표와 범위
- [x] Operating lifecycle state가 injected operation dispatcher로 response-required `tools/call`을 실행한다.
- [x] pre-initialize/unknown tool-call 및 dispatcher error가 기존 safe JSON-RPC error envelope로 렌더링된다.
- 제외: personal-local storage composition, resource methods, cancellation, audit/rate enforcement와 stdio runtime 변경.

## 방법 선택
- 현재 순간: bootstrap session owns initialize/tools-list only; task060 provides an I/O-free dispatcher with injected ports.
- 대상 언어·실행 단위: Rust `cabinet-server` in-memory MCP session boundary.
- 지배적 위험: session becoming storage-aware or allowing calls before `notifications/initialized`.
- 선택한 방법론·패턴: constructor injection with a separate operation-capable session type; lifecycle remains the sole operation guard.
- 검증 근거·종료 기준: focused session test proves valid post-initialize search reaches injected ports and pre-lifecycle/dispatcher failures return fixed error JSON only.

## 검증
- [x] RED: session test failed because `mcp_knowledge_session` was absent.
- [x] GREEN: focused operation session test passes (1).
- [x] REFACTOR: bootstrap-only default remains storage-free and runtime/process regressions pass.
- [x] DOCS: server source index records the operation-capable session boundary.
- [x] REVIEW: lifecycle remains the operation guard; only payload-free JSON-RPC errors leave the session.

## 결과
- 변경: generic bootstrap operation hook and injected `McpKnowledgeSession`.
- 테스트: knowledge session PASS (1); bootstrap PASS (2); stdio runtime PASS (2); process PASS (1).
- 문서: `crates/cabinet-server/src/source.md` updated.
- 위험/다음: personal-local composition is a separate task.
