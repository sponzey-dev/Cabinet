# 작업 097: Local REST Settings Transport
Status: Completed

## 목표와 범위

- [x] React Settings가 native local-REST status/enable/rotate/disable 명령을 typed safe transport로 호출한다.
- [x] token은 enable/rotate response에서만 전달되고 status/disable response는 fail-closed 한다.
- 제외: clipboard write, final route visual integration, MCP.

## 방법 선택

- 현재 순간: native commands exist but no TypeScript boundary validates their safe response contract.
- 대상 언어·실행 단위: desktop TypeScript Tauri transport.
- 지배적 위험: token/endpoint/error response에 raw locator 또는 unexpected fields가 UI state로 들어가는 것.
- 선택한 방법론·패턴: RED-GREEN-REFACTOR; explicit command allowlist and fail-closed response validator.
- 검증 근거·종료 기준: transport invokes only four native commands and rejects token outside enable/rotate.

## 검증

- [x] RED: local REST transport contract test.
- [x] GREEN: typed response mapper.
- [x] REFACTOR: no authority/payload or clipboard dependency.
- [x] DOCS: desktop source index and task state.
- [x] REVIEW: no token logging/storage/MCP.

## 결과

- 변경: allowlisted typed transport validates loopback endpoint/error state and permits bearer only in immediate enable/rotate results.
- 테스트: `node --experimental-strip-types --test apps/desktop/tests/tauri_local_rest_transport_tests.ts` -> PASS (2).
- 문서: `apps/desktop/src/source.md`.
- 위험/다음: React settings panel integration remains separate.
