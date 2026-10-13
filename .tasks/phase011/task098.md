# 작업 098: Local REST Settings Panel Contract
Status: Completed

## 목표와 범위

- [x] token을 장기 저장하지 않는 local REST Settings panel/controller 계약을 만든다.
- [x] enable/rotate 즉시 결과만 표시하고 status refresh/disable/route teardown에서 token을 제거한다.
- 제외: Settings route 노출, clipboard write, MCP.

## 방법 선택

- 현재 순간: native command와 typed transport는 있으나 Settings route는 아직 hidden이며 UI state contract가 없다.
- 대상 언어·실행 단위: desktop TypeScript/React presentation-controller boundary.
- 지배적 위험: token 재표시 또는 persistent browser storage.
- 선택한 방법론·패턴: RED-GREEN-REFACTOR; pure state transition first, no storage/clipboard.
- 검증 근거·종료 기준: status refresh/disable/teardown removes token while enable/rotate can show it once.

## 검증

- [x] RED: panel controller token-lifetime contract.
- [x] GREEN: minimal pure controller and presentation.
- [x] REFACTOR: no Tauri/storage dependency in controller.
- [x] DOCS: desktop source index and task state.
- [x] REVIEW: no token persistence/logging/MCP.

## 결과

- 변경: pure controller removes token on non-reveal results; panel renders only transient token and contains no copy/persistence action.
- 테스트: `node --experimental-strip-types --test apps/desktop/tests/local_rest_settings_controller_tests.ts apps/desktop/tests/react_local_rest_settings_panel_tests.ts` -> PASS (2).
- 문서: `apps/desktop/src/source.md`.
- 위험/다음: route activation and transport controller wiring remain separate.
