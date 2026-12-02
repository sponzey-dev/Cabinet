# 작업 043: MCP Initialize Capability Profile Contract
Status: Completed

## 목표와 범위
- [x] bundled MCP가 2025-11-25 protocol version에서 tools와 resources만 capability로 선언하도록 고정한다.
- [x] list-change, resource subscription, prompts, logging, sampling, task 또는 experimental capability가 기본으로 선언되지 않음을 test한다.
- 제외: initialize request parse/response JSON rendering, lifecycle state, resource/template implementation, tool dispatch와 stdio I/O.

## 방법 선택
- 현재 순간: official MCP lifecycle requires initialize capability negotiation; P3 endpoint decision과 독립적이다.
- 대상 언어·실행 단위: server adapter pure immutable capability profile.
- 지배적 위험: 구현하지 않은 subscription/logging/task/prompts capability가 advertised surface에 새는 것.
- 선택한 방법론·패턴: closed booleans with no generic extension bag and immutable current protocol revision constant.
- 검증 근거·종료 기준: tools/resources are enabled; all mutation/notification/auxiliary capability flags are false.

## 검증
- [x] RED: capability profile module is absent.
- [x] GREEN: focused profile tests pass (`cargo test -p cabinet-server --test mcp_capability_profile_tests --locked --offline`, 2 passed).
- [x] REFACTOR: no JSON, stdio, storage or usecase dependency.
- [x] DOCS: server source index updated.
- [x] REVIEW: no unsupported feature is advertised.
