# 작업 096: Opt-In macOS REST Composition and One-Time Reveal
Status: Completed

## 목표와 범위

- [x] macOS Keychain/OS bearer, durable audit/rate and shared ports를 Tauri root의 idle worker에 조립한다.
- [x] enable/rotate 결과만 one-time bearer reveal을 전달하고 status/disable에는 token을 포함하지 않는다.
- 제외: settings React UI/copy button, external configuration, MCP.

## 방법 선택

- 현재 순간: generic desktop worker는 actual socket을 안전히 소유하지만 production adapters와 Tauri opt-in command에 아직 조립되지 않았다.
- 대상 언어·실행 단위: server lifecycle composition, desktop worker result boundary, Tauri Rust composition/commands.
- 지배적 위험: status에 token을 보관·재표시하거나 listener를 opt-in 전 bind하는 것.
- 선택한 방법론·패턴: RED-GREEN-REFACTOR; explicit reveal value consumed once, managed idle worker, fixed command DTO.
- 검증 근거·종료 기준: reveal is consumed once in worker test; desktop build compiles production macOS composition without starting listener.

## 검증

- [x] RED: one-time reveal worker contract.
- [x] GREEN: lifecycle reveal handoff and Tauri managed opt-in composition.
- [x] REFACTOR: status DTO stays token-free.
- [x] DOCS: desktop/server source index and task state.
- [x] REVIEW: no token logging/re-display, external config, auto-bind, MCP.

## 결과

- 변경: macOS Tauri root owns an idle worker composed with OS randomness, Keychain bearer storage, durable content-free audit and bounded in-memory rate limit; explicit enable/rotate return a consumable reveal once.
- 테스트: `cargo test -p cabinet-server --test personal_local_rest_lifecycle_composition_tests --locked --offline --quiet` -> PASS (4); `cargo test -p cabinet-desktop-shell --test local_rest_request_worker_tests --test local_rest_lifecycle_runtime_tests --locked --offline --quiet` -> PASS (2, 3); `cargo check -p cabinet-desktop-shell --locked --offline --quiet` -> PASS.
- 문서: `apps/desktop/src-tauri/src/source.md`, `crates/cabinet-server/src/source.md`.
- 위험/다음: settings React UI and user-facing copy affordance remain separate.
