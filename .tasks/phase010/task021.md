# 작업 021: Quick-capture plain-text WebView
Status: Completed

## 목표와 범위
- [x] `quick-capture` window에서 plain-text 입력과 명시 저장 action으로 IPC runtime을 호출한다.
- [x] 성공·입력 오류·재시도 가능 오류를 body/ID 노출 없이 표시하고 clipboard background read 없이 검증한다.
- 제외: rich editor, Inbox list UI, 자동 clipboard capture.

## 방법 선택
- 현재 순간: native window와 `execute_desktop_quick_capture` safe response IPC가 준비됐다.
- 대상 언어·실행 단위: React WebView presentation boundary and focused UI tests.
- 지배적 위험: main Document surface와 quick-capture 상태를 섞거나 implicit clipboard 접근을 추가하는 것.
- 선택한 방법론·패턴: TDD, isolated transient form state, explicit Tauri invoke mapper.
- 검증 근거·종료 기준: focused UI test proves explicit submit, cleared success state, and safe failure rendering.

## 검증
- [x] RED: quick-capture surface contract test failed before the surface/window mode existed.
- [x] GREEN: explicit form, safe IPC response mapping and separate window mode pass.
- [x] REFACTOR: transient surface stays outside the Document editor state.
- [x] DOCS: desktop source index updated.
- [x] REVIEW: no clipboard API, body/ID response field, or persisted draft.

## 결과
- 변경: `quick_capture_surface.ts`, URL-selected quick-capture WebView, focused contract test.
- 테스트: `node --test apps/desktop/tests/quick_capture_surface_contract_tests.ts` -> PASS (2); `node scripts/desktop_asset_builder.mjs` -> PASS; `cargo check -p cabinet-desktop-shell --locked` -> PASS.
- 문서: `apps/desktop/src/source.md`.
- 위험/다음: Inbox query presentation follows after capture submission is usable.
