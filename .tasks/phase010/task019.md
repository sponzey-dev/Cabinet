# 작업 019: Status-bar and single capture-window lifecycle
Status: Completed

## 목표와 범위
- [x] app-running macOS status-bar entry와 shortcut이 동일한 one quick-capture window open/focus lifecycle을 요청한다.
- [x] repeated open, main close, shortcut unavailable fallback and explicit quit behavior를 native-focused tests로 증명한다.
- 제외: text entry/save UI and Inbox presentation.

## 방법 선택
- 현재 순간: shortcut registration and close/quit policy exist but no status-bar entry or quick-capture window lifecycle exists.
- 대상 언어·실행 단위: desktop Tauri Rust boundary and pure lifecycle tests.
- 지배적 위험: duplicate capture windows, shortcut collision causing no fallback, main close stopping app-running entry, platform types leaking into domain.
- 선택한 방법론·패턴: pure single-window request controller plus Tauri tray/window adapter; shortcut and tray both dispatch the same request.
- 검증 근거·종료 기준: duplicate/focus/fallback/quit lifecycle tests and desktop compilation.

## 검증
- [x] RED: single-window lifecycle contract/test fails without controller.
- [x] GREEN: controller and native tray/window adapter compile with focused tests.
- [x] REFACTOR: shortcut/tray callbacks use one request path.
- [x] DOCS: source index and native gate update.
- [x] REVIEW: no auto-start, Accessibility, background clipboard, or separate content authority.

## 결과
- 변경: Tauri tray-icon feature와 status-bar menu를 추가했다. status menu and shortcut handler call the same quick-window request; existing window is show/focus only.
- 테스트: `cargo test -p cabinet-desktop-shell quick_capture_host --locked` -> PASS (3 focused); `cargo check -p cabinet-desktop-shell --locked` -> PASS.
- 문서: desktop source.md and native dependency gate 동기화 완료.
- 위험/다음: quick-capture plain-text entry and CaptureNote IPC come next.
