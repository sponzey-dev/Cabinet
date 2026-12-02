# 작업 020: 첨부 이미지 WebView 계약 보강과 fresh packaged release gate
Status: Completed

## 목표와 범위
- [x] Packaged initial smoke가 synthetic portrait PNG를 실제 WebView에 표시하고 native window 760×640 및 1440×900에서 frame/image/heading/action geometry를 확인한다.
- [x] 순수 geometry oracle이 invalid/axis overflow/overlap/unloaded 또는 비-contain image/offscreen preview/action hit miss를 fail-closed 처리한다.
- [x] 변경된 source의 fresh unsigned package receipt로 same-receipt UI initial/restart/REST 및 1k/5k/10k topology를 통과시킨다.
- 제외: 사용자 문서, clean-machine/macOS 26 설치 인증, MCP, DOC-09 Git-engine 구현.

## 방법 선택
- baseline에서 task018 artifact는 initial/restart/REST와 topology 3 profile을 통과했지만 `.txt` preview만 검사해 이미지 geometry 증거가 없었다.
- 진행 순서: classifier/오류 계약 RED → 합성 PNG + viewport/scroll-aware WebView geometry 최소 구현 → 좁은 반응형 stacked inspector의 최소 높이 및 실제 Chromium 회귀 → 테스트/build/source-index 통과 → fresh receipt → 같은 artifact의 no-rebuild UI/restart/REST, integrated visual/accessibility 및 topology.
- 실제 패키지 실패를 UI 결함과 oracle 결함으로 분리했다: 일반/native viewport 높이 편차 허용, responsive scrollable inspector 전체가 viewport 안에 있어야 한다는 잘못된 조건 제거, frame overflow 축 진단 및 refresh button을 자체 scroll 상태에서 hit-test하도록 보강.

## 검증
- [x] BASELINE: task018의 package receipt/probe/topology 확인; portrait PNG가 실제 WebView preview를 거치지 않는 coverage gap 확인.
- [x] RED/GREEN: classifier export, native error variants, axis-specific frame overflow, scrollable action measurement의 test-first failures 관찰 후 구현.
- [x] Local regression: desktop asset build 통과; 전체 desktop TypeScript 1,023/1,023; Tauri packaged smoke contract 29/29; Tauri all-target `cargo check`; headless Chromium responsive inspector regression 1/1; `git diff --check` 통과.
- [x] Fresh release: `node scripts/build_unsigned_macos_release.mjs --receipt-file .tasks/task020-release-receipt.json` 성공. macOS 27.0 arm64 개발 호스트에서 unsigned macOS 26 arm64 RC `1.0.0-rc.1`, 1,379 input files. source `2775d5bee1819b1b778382a83e4be0d68813f090e52745c2aa5dd2e737fb88a4`, app `0e5919ee75262423cc1078c3055c18074091f4795907263959dcb069bbdcc606`, DMG `0362581a4304a7937ebe1fa239a09347677fb8f79755a6916626c23f9a55e082`; mode 0600, DMG-contained app identity verified.
- [x] Same-receipt no-rebuild probe: `initial,restart,rest` passed. Explicit initial output: 200 samples, p95 36ms, 0 errors, 124 actions, 58 durable readbacks. Integrated visual/accessibility evidence: 30 route×viewport, 10 renderer, 40 total artifacts, 30 screenshots; 6 route-focus and 6 keyboard journeys, 6 focus restorations, 204/204 visible/named controls, 200% zoom, zero keyboard/focus/internal-exposure errors. Successful geometry oracle implies synthetic portrait image passed at both configured window sizes.
- [x] Same-receipt topology: `topology_scale_budget=passed`, 3 profiles, 0 findings; receipt checked before and after.
- [x] Source indexes, `MVP_RELEASE.md`, `PROJECT.md` REQ-25/26, active plan/state/context synchronized; dirty worktree otherwise preserved.

## 결과와 남은 한계
- 좁은 창의 one-column assets grid가 상세 pane을 너무 짧게 만들 수 있어 second row/pane minimum height를 보장했다. 미리보기와 제목을 실제 viewport에 scroll해 보인 상태에서 재고, refresh action은 별도로 scroll한 뒤 실제 hit target을 확인한다. 상세 pane 자체는 scrollable이며 전체 콘텐츠가 동시에 보일 필요는 없다.
- Isolated `--packaged-ui-visual-smoke` diagnostic는 empty profile에서 문서 미발견으로 한 번 실패했고, seed된 profile에서는 `Canvas:1440x900@100:route` timeout으로 끝났다. 이 isolated command는 성공 evidence로 승격하지 않았다. 같은 fresh artifact의 regular initial stage가 동일 collector를 실행하고 전체 visual/accessibility summary를 검증해 통과했으므로 계획 gate evidence는 integrated pass에 한정한다.
- `cargo test --workspace --locked --offline`는 MCP suite 진입 직전까지 시작된 비-MCP suites에서 관찰 가능한 test failure가 없었지만, 사용자 MCP 제외 범위에 따라 MCP tests가 시작되는 단계에서 중단했다. 따라서 workspace aggregate 결과는 미실행/불완전이며 통과로 주장하지 않는다. 변경 관련 desktop/Tauri tests와 all-target compile은 독립적으로 통과했다.
- 실패 및 진단용 receipt는 `.tasks/task020-*-receipt.json` 이름으로 보존했다. source/artifact 입력이 바뀌지 않는 동안만 위 successful receipt를 current evidence로 사용한다.
- Phase 6은 여전히 별도 clean macOS 26 arm64 환경과 사용자 설치/GUI 확인을 요구한다. DOC-09 Git-engine의 RC 범위도 사용자 결정 전까지 미확정이다.
