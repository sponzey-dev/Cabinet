# 작업 055: MCP Tool Call Request Decoder Contract
Status: Completed

## 목표와 범위
- [x] `tools/call` request에서 exact fixed tool name과 object arguments를 typed request로 해석한다.
- [x] unknown/write name, missing/non-string name, missing/non-object arguments와 다른 method는 fail-closed 한다.
- 제외: argument semantic validation, usecase execution, result/resource link mapping, lifecycle and stdio I/O.

## 방법 선택
- 현재 순간: process can advertise tools but lacks a safe inbound `tools/call` boundary.
- 대상 언어·실행 단위: server adapter typed tool-call decoder reusing the fixed registry.
- 지배적 위험: unapproved mutable name or arbitrary JSON value reaching future domain/usecase mappers.
- 선택한 방법론·패턴: closed registry lookup and crate-private argument object.
- 검증 근거·종료 기준: a valid read-only name is decoded; every unknown/write/malformed shape is rejected before execution.

## 검증
- [x] RED: tool-call decoder is absent.
- [x] GREEN: focused decoder tests pass (2).
- [x] REFACTOR: no usecase, storage, stdio or output dependency.
- [x] DOCS: server source index updated.
- [x] REVIEW: untrusted arguments cannot leave server crate raw.
