# 작업 092: Desktop Local-REST Lifecycle Command Core
Status: Completed

## 목표와 범위

- [x] 데스크톱 프로세스에서 personal-local listener enable/rotate/disable 상태와 효과 실행을 조립한다.
- [x] endpoint는 `Running`에서만 공개하고 failure/disable 시 즉시 제거한다.
- 제외: Tauri settings UI, token reveal/copy, persistent request-serving worker, MCP.

## 방법 선택

- 현재 순간: server REST composition은 실제 socket lifecycle effect를 소유하지만 desktop root에는 상태 전이 command boundary가 없다.
- 대상 언어·실행 단위: desktop Rust runtime with injected `LocalListenerLifecycleEffectExecutor`.
- 지배적 위험: UI/command가 상태를 추측하거나 effect 실패 후 stale endpoint를 유지하는 것.
- 선택한 방법론·패턴: RED-GREEN-REFACTOR; pure lifecycle state machine plus injected effect executor, mutex-owned explicit state.
- 검증 근거·종료 기준: fake effect executor로 enable/rotate/disable, bind failure rollback, stale endpoint removal을 focused test로 증명한다.

## 검증

- [x] RED: desktop lifecycle command runtime contract test.
- [x] GREEN: minimal injected lifecycle orchestration.
- [x] REFACTOR: stable content-free status/error DTO only.
- [x] DOCS: desktop source index and task state.
- [x] REVIEW: no HTTP worker lock, raw token, storage path, MCP or UI.

## 결과

- 변경: generic `DesktopLocalRestLifecycleRuntime` executes the shared state-machine effects with mutex-owned state and never exposes an endpoint outside `Running`.
- 테스트: `cargo test -p cabinet-desktop-shell --test local_rest_lifecycle_runtime_tests --locked --offline --quiet` -> PASS (3); v2 knowledge focused suites remain PASS.
- 문서: `apps/desktop/src-tauri/src/source.md`.
- 위험/다음: Persistent actual request worker remains a separate follow-up; lifecycle core deliberately has no token reveal, HTTP serving, UI or MCP dependency.
