# 작업 029: macOS package release evidence
Status: Completed

## 목표와 범위
- [x] release desktop binary가 bundled asset을 Node 없이 읽는 packaged smoke를 검증한다.
- [x] unsigned macOS `.app` package에서 shortcut/status-bar/close/quit과 accessibility evidence를 검증한다.
- 제외: signing/notarization, 타 플랫폼 package.

## 방법 선택
- 현재 순간: local npm Tauri CLI로 unsigned `.app` bundle을 생성할 수 있다.
- 대상 언어·실행 단위: release Rust binary, future macOS Tauri package smoke.
- 지배적 위험: binary-level startup evidence를 OS-wide shortcut/status-bar package evidence로 과장하는 것.
- 선택한 방법론·패턴: release build smoke followed by capability-scoped manual macOS evidence.
- 검증 근거·종료 기준: package fingerprint와 shortcut/status-bar/accessibility observation이 같은 unsigned `.app`에서 통과한다.

## 검증
- [x] RED: absent local Tauri CLI prevents `.app` bundle command.
- [x] GREEN: release binary and unsigned arm64 `.app` packaged smoke pass with Node runtime not required.
- [x] OBSERVE: built `.app`을 실제 실행해 Home·Inbox와 semantic controls가 macOS accessibility tree에 노출됨을 확인했고, main-window close 뒤에도 process가 계속 실행됨을 확인했다. 사용자가 같은 package에서 `⌥⌘N`, status-bar 빠른 입력, status-bar 종료를 직접 확인했다.
- [x] REFACTOR: binary smoke and OS package evidence are kept distinct.
- [x] DOCS: task/state synchronization.
- [x] REVIEW: no signing/notarization or OS observation is claimed from binary smoke.

## 결과
- 변경: local npm Tauri CLI로 unsigned arm64 `.app`를 생성했고 bundle binary smoke와 ad-hoc signature를 확인했다. 실제 실행한 package의 accessibility tree에서 Home·Inbox·검색·문서 탐색 control을 확인했고, close 뒤 process가 실행 중임을 확인했다. 사용자가 OS-wide shortcut, status-bar entry와 explicit quit을 확인했다.
- 테스트: `node scripts/build_desktop_assets.mjs` -> PASS; `cargo build -p cabinet-desktop-shell --release --locked` -> PASS; `target/release/cabinet-desktop-shell --packaged-smoke` -> PASS; `../../node_modules/.bin/tauri build --bundles app` -> PASS; bundle binary `--packaged-smoke` -> PASS; `cargo test -p cabinet-desktop-shell quick_capture_host::tests --locked` -> PASS (3); `node --test apps/desktop/tests/quick_capture_surface_contract_tests.ts` -> PASS (2).
- 문서: task/state synchronization completed.
- 위험/다음: package release evidence is complete; signing/notarization and non-macOS packages remain intentionally excluded.
