# 작업 017: Phase 5B 비GUI 보안 계약 gate
Status: Completed

## 목표와 범위
- [ ] 현재 source의 CSP/최소 capability, Keychain bearer credential fail-closed, loopback REST request·response privacy, log redaction/level 정책을 집중 검증한다.
- [ ] 결과를 `MVP_RELEASE.md` Current Release Evidence와 `PROJECT.md` REQ-25에 source/test gate와 최종 package gate가 구분되게 반영한다.
- 제외: 최종 receipt/build/package-content 검증(task018), UI/restart/REST bundled package probe와 topology(WebView/GUI subgate), clean-machine macOS 26 설치(Phase 6), MCP-specific tests.

## 방법 선택
- 현재 순간: task015 workspace aggregate는 1,879 pass/0 fail/4 ignored, task016 performance gate는 완료됐다. 보안 target의 별도 current-source evidence는 release 기록에서 구분되지 않는다.
- 대상 언어·실행 단위: `cabinet-desktop-shell`, `cabinet-adapters`, `cabinet-usecases`, `cabinet-server`, `cabinet-core` Rust test targets.
- 지배적 위험: REST credential·raw input·filesystem/path가 로그/response에 노출되거나, 실패 시 listener/credential이 partial state로 남는 것을 성공으로 오인할 수 있다.
- 선택한 방법론·패턴: 동작 변경 없이 focused verification. 먼저 기존 workspace aggregate 포함 관계와 대상 suite를 확인하고, 아직 직접 기록되지 않은 suite만 `--locked --offline`로 실행한다. 실패하면 원인을 분류하고 필요한 수정은 먼저 재현 test를 추가하는 별도 최소 수정으로 수행한다.
- 검증 근거·종료 기준: 아래 다섯 focused command가 exit 0이거나 각 suite의 기존 GREEN aggregate evidence가 current source에 포함됨을 추적 가능해야 한다. 결과를 source test evidence로만 기록하고 receipt/package/GUI 통과로 승격하지 않는다.

## 검증
- [x] BASELINE: task015 workspace aggregate 및 task016 성능 gate는 Completed, task017은 non-GUI focused security evidence 누락만 보완한다. 대상 test/source가 존재하고 MCP target은 제외됨을 확인했다; fixtures는 합성 값이며 사용자 data/credential을 사용하지 않는다.
- [x] GREEN: `cargo test --quiet --locked --offline -p cabinet-desktop-shell --test release_security_config_contract_tests --test local_rest_lifecycle_runtime_tests` 5; `cargo test --quiet --locked --offline -p cabinet-adapters --lib macos_keychain_bearer_credential_store` 3; `cargo test --quiet --locked --offline -p cabinet-usecases --test local_bearer_credential_tests` 2; `cargo test --quiet --locked --offline -p cabinet-server --test personal_local_rest_request_gate_tests --test personal_local_rest_access_guard_tests --test personal_local_rest_loopback_listener_tests --test personal_local_rest_http_runtime_tests --test personal_local_rest_response_tests --test personal_local_rest_lifecycle_composition_tests` 22; `cargo test --quiet --locked --offline -p cabinet-core --test logging_tests` 4. All five exited 0; total 36 passed/0 failed/0 ignored.
- [x] REFACTOR: Not required — 보안 계약 verification과 evidence 동기화만 수행하며 제품 코드·경계는 변경하지 않는다. 제품 코드 변경 없음.
- [x] DOCS: `MVP_RELEASE.md`에 suite 범위/결과와 final package security 미완료를 기록하고 `PROJECT.md` REQ-25에서 workspace aggregate와 focused security gate를 구분했다. `source.md` Not required — ownership/경계와 파일 집합 변경 없음.
- [x] REVIEW: tests use synthetic fixtures; Keychain adapter tests use injected fake boundary (no actual user Keychain item). MCP suite was excluded. Evidence is source-only and does not claim receipt/package/GUI approval.

## 결과
- 변경: source code unchanged; focused security verification completed.
- 테스트: desktop config/lifecycle 5; Keychain adapter 3; bearer usecase 2; REST request/access/listener/http/response/lifecycle 22; logging 4 — total 36 passed, 0 failed, 0 ignored. macOS 27.0 arm64.
- 문서: `PROJECT.md` REQ-25 and `MVP_RELEASE.md` Current Release Evidence updated. Source indexes unchanged.
- 위험/다음: An initial adapter package-wide filtered call (exit 130) traversed unrelated test executables; after confirming the active child, it was interrupted and the exact `--lib` Keychain unit target passed (3 tests). No child remains. Proceed to task018 fresh receipt and static app/DMG/bundle notice verification; packaged full probe remains GUI-required.
