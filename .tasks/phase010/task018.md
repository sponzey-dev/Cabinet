# 작업 018: macOS global shortcut capability adapter
Status: Completed

## 목표와 범위
- [x] reviewed global-shortcut dependency를 macOS target에만 exact-pin하고 platform capability adapter를 추가한다.
- [x] registration success/collision failure/app-running unregistration behavior를 native-focused test로 증명한다.
- 제외: capture-window UI, draft UI, full status-bar menu composition.

## 방법 선택
- 현재 순간: license/least-privilege decision is approved; no global shortcut dependency or native lifecycle adapter exists.
- 대상 언어·실행 단위: desktop Tauri Rust macOS target boundary and unit/smoke tests.
- 지배적 위험: platform SDK type leakage, startup registration failure crashing main app, close/quit lifetime confusion, dependency version drift.
- 선택한 방법론·패턴: injected `QuickCaptureHostPort`/capability policy with Tauri implementation at composition root; exact Cargo version and no JS permission grant.
- 검증 근거·종료 기준: registration/collision/close-vs-quit lifecycle tests and target-specific Cargo resolution evidence.

## 검증
- [x] RED: lifecycle test added before a controller/registration seam existed.
- [x] GREEN: target dependency, lifecycle controller tests, Tauri registration and exit cleanup compile.
- [x] REFACTOR: Tauri types stay in `main.rs`; lifecycle controller has no Tauri dependency.
- [x] DOCS: README third-party notice/capability gate/source index update.
- [x] REVIEW: no Accessibility, background clipboard, login-item/helper, webview shortcut permission or runtime config addition.

## 결과
- 변경: macOS target `tauri-plugin-global-shortcut = "=2.3.2"`를 추가했다. registration failure는 capability unavailable로 유지하며 main close hide/exit unregister lifecycle을 bootstrap에 연결했다.
- 테스트: `cargo test -p cabinet-desktop-shell quick_capture_host --locked` -> PASS (2 focused)
- 문서: README, native gate, desktop source.md 동기화 완료.
- 위험/다음: status-bar and quick capture window composition follows after lifecycle boundary is verified.
