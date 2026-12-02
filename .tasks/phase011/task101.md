# 작업 101: Local REST Desktop Lifecycle Evidence
Status: Completed

## 목표와 범위

- [x] hide는 listener를 유지하고 quit/disable은 listener를 종료하며 restart는 기본 비활성임을 desktop evidence로 고정한다.
- [x] bind failure와 revoked token이 Settings에 안전하게 반영되는 경로를 보강한다.
- 제외: listener 정책 재설계, remote/shared/MCP, package smoke.

## 방법 선택

- 현재 순간: worker와 lifecycle transition은 있으나 plan의 window/app lifecycle 및 UI failure evidence가 분산돼 있다.
- 대상 언어·실행 단위: desktop Rust lifecycle adapter, TypeScript Settings controller tests.
- 지배적 위험: 숨김 또는 재시작에서 stale endpoint/token이 남거나, failure를 running으로 표시하는 일.
- 선택한 방법론·패턴: RED-GREEN-REFACTOR; explicit lifecycle event/effect and fail-closed presentation test.
- 검증 근거·종료 기준: hide/quit/restart/disable and bind/revoke cases have focused desktop tests with no stale endpoint/token.

## 검증

- [x] RED: successful rotate가 transient state에서 endpoint를 지워 버리는 failure를 재현했다.
- [x] GREEN: private endpoint를 successful rotation 동안 보존하고 worker drop/restart/revoke socket evidence를 추가했다.
- [x] REFACTOR: bounded client read로 regression test의 무제한 I/O wait를 제거했다.
- [x] DOCS: desktop Tauri source index와 task/state.
- [x] REVIEW: current scope only, no secrets/logging/MCP.

## 결과

- 변경: rotate 중 private endpoint retention, app-quit worker shutdown/restart and revoked bearer HTTP tests를 추가했다.
- 테스트: `cargo test -p cabinet-desktop-shell --test local_rest_request_worker_tests --test local_rest_lifecycle_runtime_tests --locked --offline --quiet` -> PASS (4, 4); `cargo check -p cabinet-desktop-shell --locked --offline --quiet` -> PASS.
- 문서: `apps/desktop/src-tauri/src/source.md`.
- 위험/다음: Phase 4 local-10k REST performance and unsigned package evidence remain.
