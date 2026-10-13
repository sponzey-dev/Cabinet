# 작업 071: Listener-Free Remote MCP Conformance Contract
Status: Completed

## 목표와 범위
- [x] remote `/mcp` future adapter가 현재 read-only MCP protocol contract를 reuse할 수 있는 listener-free conformance boundary를 가진다.
- [x] contract는 network bind, OAuth/shared identity, remote listener, MCP write·task capability를 만들지 않는다.
- 제외: HTTP route/runtime, credential transport, sidecar delivery, desktop UI, package smoke.

## 방법 선택
- 현재 순간: bundled stdio MCP session exists, but no explicit remote-adapter contract proves future transport cannot expand capabilities or bypass lifecycle/operation guards.
- 대상 언어·실행 단위: Rust server protocol adapter contract and focused conformance tests.
- 지배적 위험: a remote placeholder becoming an implicit listener or exposing a second executor path with broader capabilities.
- 선택한 방법론·패턴: immutable capability/conformance value derived from existing session and fixed rejection of listener/runtime construction.
- 검증 근거·종료 기준: focused tests prove only current protocol version/read-only capabilities and no endpoint/bind/credential fields exist.

## 검증
- [x] RED: focused conformance test failed because `mcp_remote_conformance` did not exist.
- [x] GREEN: conformance, capability profile and closed registry tests pass (2 + 2 + 1).
- [x] REFACTOR: the contract holds the existing capability profile and returns the existing closed registry directly.
- [x] DOCS: server source index updated.
- [x] REVIEW: module has no network/socket/credential imports or construction path and returns fixed no-listener/no-authority/no-write flags.

## 결과
- 변경: `ListenerFreeRemoteMcpConformance` shared capability/closed registry view.
- 테스트: `cargo test -p cabinet-server --test mcp_remote_conformance_tests --test mcp_capability_profile_tests --test mcp_tool_registry_tests --locked --offline` -> PASS (2 + 2 + 1); `git diff --check` -> PASS.
- 문서: `crates/cabinet-server/src/source.md` updated.
- 위험/다음: task070 delivery decision remains blocked; this contract is not a remote transport implementation.
