# 작업 069: MCP Access Guard Composition
Status: Completed

## 목표와 범위
- [x] configured personal-local MCP process가 rate-limit and content-free audit usecases를 each read/query before result disclosure에 fail-closed로 조립한다.
- [x] audit/rate failure는 document/asset content를 출력하지 않고 stable response category로 끝난다.
- 제외: Keychain token transport, REST listener, Field Debug activation UI, audit record reader, desktop launcher.

## 방법 선택
- 현재 순간: local rate-limit/audit ports and usecases exist, but MCP session executes shared knowledge usecases directly without guard composition.
- 대상 언어·실행 단위: server process/session composition boundary, injected guard ports and existing access usecases.
- 지배적 위험: audit occurring after payload reveal, rate limit using untrusted request fields, or sensitive query/title/URI entering audit data.
- 선택한 방법론·패턴: trusted context-derived operation key, guard-before-executor wrapper and success/failure content-free audit request.
- 검증 근거·종료 기준: focused configured-session test proves denied/audit failure produces no resource content and successful call writes bounded audit metadata only.

## 검증
- [x] RED: unguarded session had no `McpKnowledgeAccessGuard` module or guarded constructor; focused session test failed to compile before the boundary was added.
- [x] GREEN: configured guard test proves rate-limited and unavailable-audit document reads return only safe JSON-RPC error frames; configured child-process smoke proves a successful search writes one content-free audit fact.
- [x] REFACTOR: guard is an outer server adapter that invokes existing rate/audit usecases; protocol mapper and domain stay unaware of audit ports.
- [x] DOCS: server and usecase source indexes describe the guard and trait-object port seam.
- [x] REVIEW: fixed `rate:v1:mcp_stdio` key and generated correlation exclude request ID/query/URI/title/body; rate decision occurs before executor and audit append before result mapper.

## 결과
- 변경: `McpKnowledgeAccessGuard`, guarded session/dispatcher construction, configured process composition with bounded in-memory rate limit and durable local access audit.
- 테스트: `cargo test -p cabinet-usecases --test check_knowledge_access_rate_limit_tests --test record_knowledge_access_tests --locked --offline` -> PASS (3 + 3); `cargo test -p cabinet-server --test mcp_knowledge_session_tests --test mcp_stdio_process_tests --locked --offline` -> PASS (6 + 3); `git diff --check` -> PASS.
- 문서: `crates/cabinet-server/src/source.md`, `crates/cabinet-usecases/src/source.md` updated.
- 위험/다음: desktop automatic child launch, lock-safe app write/read boundary and package-client evidence remain.
