# 작업 103: Unsigned macOS REST Package Smoke

Status: Completed

## 목표와 범위

- [x] unsigned macOS `.app`가 local workspace를 자동 초기화한 뒤 personal-local REST를 enable하고 실제 HTTP client read/search를 수행한 뒤 disable하는 smoke를 고정한다.
- [x] package/source fingerprint 및 client journey 조건을 content/token/path/internal-ID 없는 receipt로 남긴다.
- 제외: signing/notarization, remote/shared/MCP, write API, Windows/Linux 인증, 수동 설정과 외부 server/DB/Node.js/Git CLI 의존.

## 방법 선택

- 현재 순간: native worker와 10k actual REST gate는 통과했지만 packaged `.app` 경계의 enable/client/disable 증거는 없다.
- 대상 경계: macOS bundle launcher와 desktop-owned local REST worker; client는 loopback HTTP만 사용한다.
- 지배적 위험: test-only binary를 package smoke로 오인하거나 receipt에 endpoint/token/profile path를 노출하는 일.
- 선택한 방법론·패턴: RED-GREEN-REFACTOR; build identity contract와 existing packaged smoke boundary를 확장하고 process/result parser를 fail-closed 한다.
- 검증 근거·종료 기준: built unsigned `.app` process exits successfully after actual enable/request/disable, safe receipt ties source/app fingerprint, and default packaged app needs no external runtime.

## 검증

- [x] RED: REST package journey/receipt contract is absent.
- [x] GREEN: unsigned bundle client smoke passes actual loopback HTTP search/read.
- [x] REFACTOR: `Content-Length`-bounded one-second response reader is explicit and the runner rejects a stale package executable.
- [x] DOCS: source index and task/state reflect the evidence.
- [x] REVIEW: no signing, server, remote/MCP, write, secret or profile-path scope drift.

## 결과

- 변경: `--packaged-local-rest-smoke <fresh-profile>` initializes a local workspace, seeds a current fixture, enables the desktop-owned worker, performs actual loopback search/read, and disables it. `scripts/run_unsigned_macos_rest_package_smoke.sh` rejects missing/stale package executables, creates/removes its own temporary profile, and emits safe source/package fingerprints.
- 테스트: `cargo test -p cabinet-desktop-shell --bin cabinet-desktop-shell --locked --offline --quiet` -> PASS (8); `cargo build -p cabinet-desktop-shell --release --locked --offline` -> PASS; `scripts/run_unsigned_macos_rest_package_smoke.sh` -> PASS. Receipt: fixture `packaged-local-rest-current-v1`, operations `enable,search,read,disable`, external runtime `false`, target `macos_unsigned`.
- 문서: `apps/desktop/src-tauri/src/source.md` updated.
- 위험/다음: The runner deliberately requires the package executable to equal the release executable. A future full-bundle rebuild must use the project’s Tauri packaging CLI before this same smoke runner; signing/notarization remains excluded.
