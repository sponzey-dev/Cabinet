# 작업 018: Phase 5B fresh receipt와 정적 package integrity
Status: Completed

## 목표와 범위
- [ ] notice-builder, release-runner, package-probe fail-closed contract suites를 현재 source에서 통과시킨다.
- [ ] 최신 unsigned macOS 26 arm64 `.app`+`.dmg`를 빌드하고 private receipt를 발급한 뒤 source/app/DMG identity와 bundle notice/content를 정적으로 검증한다.
- 제외: `probe_unsigned_macos_package.mjs`의 UI initial/restart/REST bundled run 및 packaged WebView topology(GUI subgate), clean-machine macOS 26 설치(Phase 6), MCP-specific tests.

## 방법 선택
- 현재 순간: task015 aggregate, task016 성능, task017 비GUI security 36 tests가 통과했다. 기존 `target/aarch64-apple-darwin/release/bundle/macos`의 22MB app과 `.../dmg`의 11MB DMG 및 Tauri-generated helper/icon은 2026-09-24 산출물이다.
- 대상 언어·실행 단위: Node release/notice tooling tests와 project-local Tauri unsigned arm64 build; `unsigned_macos_release_runner.mjs` receipt-verification boundary.
- 지배적 위험: 오래된 package artifact를 fresh로 오인하거나 build가 전/후 source, unsigned metadata, arm64 Mach-O, approved icon, exact notice bytes, DMG-contained app identity를 잘못 수용할 수 있다.
- 선택한 방법론·패턴: source/tooling contracts를 먼저 실행한다. runner가 정리하는 정확한 대상은 `target/aarch64-apple-darwin/release/bundle/{macos,dmg}`이며 기존 파일은 release output으로 확인했다. fresh build 후 동일 receipt를 read-only verifier에 전달한다. bundle 밖이나 전체 `target`을 삭제하지 않는다.
- 검증 근거·종료 기준: three Node test files pass; fresh build emits rc.1/version1.0.0/build1, macOS26/arm64/unsigned receipt; runner verifies DMG-mounted app identity; read-only receipt verifier confirms current source, app and DMG digests. UI/restart/REST launch and topology remain explicitly unverified here.

## 검증
- [x] BASELINE: CLI exists; receipt path `.tasks/task018-release-receipt.json` is absent; old build outputs are limited to `target/aarch64-apple-darwin/release/bundle/macos` (22MB) and `.../dmg` (13MB total), dated 2026-09-24. Runner source removes only those two output dirs. These are generated package artifacts; no user data or other target contents are in scope.
- [x] GREEN: `node --experimental-strip-types --test --test-concurrency=1 apps/desktop/tests/third_party_notice_builder_tests.ts apps/desktop/tests/unsigned_macos_release_runner_tests.ts apps/desktop/tests/unsigned_macos_package_probe_tests.ts` PASS 60/60; `node scripts/build_unsigned_macos_release.mjs --receipt-file /Users/dongwooshin/WorkPlaces/AtomSoft/Sponzey Family/Sponzey Cabinet/.tasks/task018-release-receipt.json` exit 0; exported `verifyUnsignedMacosArtifactReceipt` read-only verification exit 0 with explicit absolute app/DMG paths. Receipt records source `7ef8aaa7520e58334175eef94e8ba1f5ef16a7e0e34d381fb4069f5d0e94cac8`/1,379 files, app `b83c17d084f05c48513bfb553c2a812a2fe8e8e59054f42c62e08eea331aa237`, DMG `c4bb3dcd552f71f3cb67b6aa787f8f407d2e85a92fd1c143015056d1372abe98`.
- [ ] REFACTOR: Not required — release-tooling contract and fresh artifact verification only; no product source edits.
- [x] DOCS: `MVP_RELEASE.md` Current Release Evidence and `PROJECT.md` REQ-25 record the current receipt/digests, host, exit, bundle/notice/DMG identity and GUI/clean-machine limitations. `scripts/source.md` Not required — tooling boundary/file set did not change.
- [x] REVIEW: receipt is path-free, mode 0600, and read-only verifier confirms exact current source/app/DMG; package runner validated unsigned arm64, notice/icon/content and DMG app identity. Bundled GUI probe was not run; no user data or secret entered evidence.

## 결과
- 변경: generated package outputs replaced with fresh unsigned RC app/DMG; product source unchanged. Private receipt: `.tasks/task018-release-receipt.json`.
- 테스트: Node release/notice/probe contracts 60 passed; fresh build exit 0; independent read-only receipt verifier exit 0; receipt mode 0600/path-free.
- 문서: `MVP_RELEASE.md` Current Release Evidence and `PROJECT.md` REQ-25 updated. Source indexes unchanged.
- 위험/다음: 2026-09-24 generated app/DMG/helper/icon under the runner's exact bundle output directories were replaced; no bit-for-bit backup was retained, though prior historical task/digest evidence remains. Current receipt is GUI gate input; same-receipt UI/restart/REST/WebView tests remain.
