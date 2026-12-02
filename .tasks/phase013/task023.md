# 작업 023: 로컬 packaged 앱 검증 및 viewport smoke 보강
Status: Completed

## 목표와 범위
- 최신 unsigned arm64 artifact를 현재 로컬 macOS packaged 앱에서 격리 profile로 검증하고, task022에서 발견한 packaged viewport height mismatch를 smoke fixture에 한해 보강한다.
- 화면 측정 실패를 느슨하게 만들지 않고, 재현된 native chrome clipping만 smoke fixture에 한해 제거한다.
- 동일 fresh receipt로 로컬 initial/restart UI gate를 확인한다. REST의 실제 macOS Keychain smoke는 사용자 credential을 바꾸거나 폐기할 수 있어 실행하지 않고, fake credential 경계 및 loopback 통합 테스트로 검증한다.
- 제외: MCP, DOC-09 Git-engine, Gatekeeper/quarantine 변경, 다른 컴퓨터 및 clean-machine 인증, 기존 app-data 삭제.

## 방법 선택
- 현재 순간: latest local same-receipt UI/restart, packaged REST loopback, topology smoke, Tauri/TypeScript 회귀가 통과했다. REST smoke의 HTTP 성공뿐 아니라 search/read 응답의 synthetic fixture 본문 readback도 검증한다.
- 대상 언어·실행 단위: Rust, `cabinet-desktop-shell` packaged macOS arm64 executable와 Tauri source-contract integration test.
- 지배적 위험: 명시적 REST smoke 실행이 사용자의 production Keychain credential을 교체/폐기하는 것. 일반 앱 composition은 계속 OS Keychain을 사용하고 smoke 전용 in-memory store만 주입한다.
- 선택한 방법론·패턴: TDD로 smoke command와 production composition의 credential store 분리를 먼저 고정하고, 최소한의 in-memory port adapter를 smoke fixture에 주입한다.
- 검증 근거·종료 기준: RED contract test, GREEN Tauri suite, fresh packaged REST smoke에서 real loopback search/read body fixture/disable 통과, source/app/DMG receipt identity 일치, UI/restart/topology 재검증. 다른 컴퓨터와 clean-machine gate는 이번 사용자 요청에서 제외한다.

## 진단과 변경
- RED/GREEN: `waitForPackagedViewportToSettle` bounded wait와 persistent mismatch fail-closed 테스트, packaged visual source-contract 테스트를 추가했다. asset/visual viewport 수집에서 최대 2초만 기다리고 geometry 기준과 실패 코드는 완화하지 않는다.
- 원인: 원격 packaged WebView가 요청 1440×900 대신 실제 1440×801로 측정됐다(`asset-preview-viewport-1440x900-actual-1440x801`). 이는 settle 지연이 아니라 native window chrome이 차지한 공간이었다.
- 수정: `configure_packaged_ui_smoke_viewport`는 smoke mode와 viewport validation 통과 뒤 macOS fixture window에만 `set_decorations(false)`를 적용한다. 760×640/1440×900 목표와 실제 geometry assertion은 유지한다.
- 캡처 경계: 시스템 전체 화면 캡처는 `could not create image from window`로 실패했다. 타 사용자 창/화면을 읽거나 screen-recording 권한을 요구하지 않도록 자체 WKWebView의 snapshot만 캡처한다.
- 진단성: 이전 remote/Keychain 기반 진단 receipt는 비밀값 없는 `REST_CREDENTIAL_PREPARATION_FAILED`를 반환했다. 이후 packaged REST smoke를 in-memory credential store로 격리해 이 경로를 로컬에서 성공 검증했다. bearer, Keychain item, raw OS error는 출력하지 않는다.

## 검증 기록
- TDD: 새 REST failure-code contract는 구현 전 실패(exit 101), 구현 후 통과.
- `cargo test --test packaged_ui_smoke_contract --locked --offline`: 초기 강화 기준 33/33 통과; 최종 content-readback contract는 35/35 통과.
- `node --test apps/desktop/tests/*.ts packages/*/tests/*.ts`: 1,157/1,157 통과.
- `node scripts/build_unsigned_macos_release.mjs --receipt-file .tasks/task023-diagnostic-code-release-receipt.json`: unsigned arm64 release build/DMG 통과. Read-only verifier 통과; source fingerprint `4229d2e7ae282733d1743dfd4c543211c5898818989d47f1cd37c85dd708ff17`, 1,379 source files, app digest `d3ade7b222c456f47295d3f6236328fb70f6e8ff145e5997c78c1e891657b2dd`, DMG digest `3992486e42f6bb0d9420db92fbce4dcf0be6fa7852c626b145d4eec2ee8cbca2`.
- Safe packaged REST fixture: TDD contract RED exit 101 then GREEN; explicit smoke path uses an in-memory credential store, while the normal Tauri worker composition still constructs `MacosKeychainBearerCredentialStore`.
- Final current receipt: `node scripts/build_unsigned_macos_release.mjs --receipt-file .tasks/task023-local-rest-readback-receipt.json` passed with 1,379 inputs; source `67a53d5c1c1b60663ba4347715d1186b09fed5823bd3dc49dfeb1c42a1775c06`, app `9c4ca48d04b7097d0fb7428c74d4ad180b6cfb08c66568a812adc40ecc58b5f8`, DMG `037c2a241629fa8ca96d1403b54cecf80f04b44ef3607b72e5e12aee89070e4d`.
- Receipt freshness: `scripts/unsigned_macos_release_runner.mjs` fingerprints `apps/desktop`, `crates`, `packages`, `scripts` and four root Cargo/npm manifests. The later synchronization of root-level plan/product/release docs and `.tasks` is outside that build input set; no packaged source input changed after the final receipt.
- Same-receipt local `node scripts/probe_unsigned_macos_package.mjs --receipt <absolute receipt> --app <absolute app> --dmg <absolute dmg>`: `package_probe=passed`, stages `initial,restart,rest`; source/app/DMG identities remained unchanged. Smoke REST served real loopback search/read, verified the synthetic fixture marker in both response bodies, and disabled cleanly using only the in-memory credential store.
- Same receipt local `--packaged-ui-scale-smoke`: `topology_scale_budget=passed`, source/app fingerprints matched, 3 profiles (1k/5k/10k), 0 findings.
- Current macOS 27.0 arm64 release performance: selected desktop 10k search p95 15.391ms (10,000 docs/5,000 asset metadata/20 warm-up/200 samples; ≤150ms); loopback REST 10k search p95 12.329ms/read p95 6.225ms (10,000 docs/20 warm-up/200 samples; ≤300ms).
- After the final smoke content-readback change, the entire `apps/desktop/src-tauri` Cargo suite exited 0 (one separate release-only local-10k case is intentionally ignored in this suite and was run explicitly above); desktop TypeScript 1,157/1,157 passed. Packaged UI contract 35/35, main binary tests 9/9, and REST lifecycle/worker tests 8/8 passed.
- Historical remote probe (different diagnostic artifact): DMG SHA-256은 당시 receipt와 일치했고 `hdiutil verify`가 VALID였다. 설치 app bundle은 read-only mounted DMG와 완전히 일치하며 version 1.0.0이었다. 현재 task 범위에서는 원격 실행을 반복하지 않았다.
- Historical remote UI result (different diagnostic artifact): initial UI pass, 200 samples, p95 35ms, 0 errors, 124 actions, 58 durable readbacks; 30 route-viewports, 10 renderer viewports, 40 visual artifacts, 30 screenshots; 6 focus/keyboard journeys, 6 focus restorations, 204 visible/named controls, 200% zoom, keyboard/focus/internal-exposure errors 0.
- Historical remote same-profile restart: attachment and Canvas text durable readback true, error_count 0. Current final local receipt's probe stages are recorded separately above and below.
- 같은 receipt의 local packaged `initial`/`restart`/`rest` stages가 모두 통과했다. 초기·재시작은 격리 synthetic profile을 사용했고, REST smoke는 합성 문서 fixture와 프로세스 내 credential store를 사용했다.
- 전체 `apps/desktop/src-tauri` Cargo test suite (`--locked --offline -- --test-threads=1`): 종료 코드 0, 모든 실행 test target 통과. desktop-v2 local-10k P1 release latency acceptance 1개는 의도적 `ignored`이며 이 실행에서 수용 판정하지 않았다.
- 로컬 REST source/boundary 검증: `cabinet-server`의 10개 personal-local REST target 37/37, usecase bearer/lifecycle 10/10, adapter fake-Keychain 경계 3/3 통과. loopback은 ephemeral fixture, credential은 fake 사용.
- Final `.tasks/task023-local-rest-readback-receipt.json` packaged REST smoke는 in-memory credential store를 사용해 사용자 macOS Keychain을 읽거나 쓰지 않았다. 이전 remote SSH 기반 attempt의 `REST_CREDENTIAL_PREPARATION_FAILED`는 별도 historical diagnostic이며 final local receipt의 결과가 아니다.
- Worktree `git diff --check`: 통과.

## 남은 일 / 완료 기준
- [x] 최신 receipt로 현재 로컬 packaged 앱의 initial 및 same-profile restart UI smoke를 검증한다.
- [x] 데스크톱 Cargo suite와 REST fake-boundary/source integration test를 실행한다. 실제 사용자 Keychain을 읽거나 변경하지 않는다.
- [x] latest-artifact REST packaged smoke는 smoke 전용 in-memory credential store를 사용해 실제 사용자 Keychain을 건드리지 않고 loopback search/read/disable까지 검증한다.
- [x] actual viewport root cause와 fixture-only correction을 fresh artifact로 initial/restart 확인.
- [x] latest artifact topology, desktop 10k search and actual loopback REST 10k performance gates are recorded.
- [x] Local evidence is synchronized across source indexes, plan/state/context, MVP_RELEASE, PROJECT, README and SCHEDULE.

## 별도 release gate (현재 요청 범위 밖)
- 사용자는 현재 로컬 앱 검증만 요청했으며 다른 컴퓨터는 아직 필요 없다고 했다. 따라서 이번 task에서는 clean macOS 설치·사용자 실입력 acceptance를 실행하지 않는다. 향후 최종 RC sign-off 범위를 재개할 때 별도 승인을 받아 검증한다. 과거 remote Mac은 개발 도구/Git 설치로 clean-machine이 아니었다.
- 실제 사용자 macOS Keychain persistent adapter의 account-level behavior는 이 smoke로 인증하지 않는다. Smoke의 same-receipt REST 검증은 in-memory credential store를 의도적으로 사용하며, 별도 fake-boundary adapter tests만 통과했다.

## 결과
- 변경: packaged REST smoke가 production Keychain 대신 task 전용 in-memory credential store를 주입해 사용자 credential을 바꾸지 않으면서 실제 loopback search/read 응답 본문과 disable을 검증한다. 일반 앱 composition은 Keychain을 계속 사용한다.
- 테스트: final receipt `67a53d5c…`에서 initial/restart/REST + topology 통과; 전체 Tauri suite exit 0(일반 suite에서 intentionally ignored된 P1 test도 별도 실행); TypeScript 1,157/1,157; selected desktop/REST 10k p95 모두 목표 이내; `git diff --check` 통과.
- 문서: source indexes, task/state/context, plan, MVP_RELEASE, PROJECT, README, SCHEDULE 동기화 완료.
- 잔여: 이번 로컬 범위는 완료. workspace aggregate는 MCP 제외로 미실행하며 pass로 주장하지 않는다. 다른 컴퓨터 clean-machine/user GUI는 사용자 요청 전까지 유예하고, DOC-09 Git-engine scope는 final sign-off 전 사용자 결정이 필요하다.
