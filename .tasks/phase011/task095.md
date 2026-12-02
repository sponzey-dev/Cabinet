# 작업 095: Desktop-Owned REST Request Worker
Status: Completed

## 목표와 범위

- [x] desktop-owned worker가 lifecycle command와 no-client REST step을 bounded idle backoff로 처리한다.
- [x] enable 후 actual client 처리, disable 후 connection refusal을 worker 경계에서 증명한다.
- 제외: Tauri command/UI, production Keychain composition, token reveal/copy, MCP.

## 방법 선택

- 현재 순간: lifecycle composition은 private socket/credential로 nonblocking step을 제공하지만 이를 반복·shutdown시키는 desktop owner가 없다.
- 대상 언어·실행 단위: desktop Rust worker thread plus command/reply channel, injected server composition/adapters.
- 지배적 위험: worker가 socket/credential을 외부에 노출하거나 idle busy loop/stop deadlock을 만드는 것.
- 선택한 방법론·패턴: RED-GREEN-REFACTOR; worker owns all mutable REST resources, bounded `recv_timeout`, explicit shutdown command.
- 검증 근거·종료 기준: actual local client response and disable connection refusal through worker, without direct listener access.

## 검증

- [x] RED: desktop worker lifecycle/actual-client contract test.
- [x] GREEN: minimal owned-thread command and request loop.
- [x] REFACTOR: stable command/status API and shutdown join.
- [x] DOCS: desktop/server source indexes and task state.
- [x] REVIEW: no token/socket exposure, storage reopening, busy loop, MCP or UI.

## 결과

- 변경: `DesktopPersonalLocalRestWorker` owns the lifecycle effects, audit/rate dependencies and shared current-knowledge bundle on one thread; it serves only through lifecycle composition and uses a 5ms idle command wait.
- 테스트: `cargo test -p cabinet-desktop-shell --test local_rest_request_worker_tests --locked --offline --quiet` -> PASS (1); `cargo test -p cabinet-desktop-shell --test local_rest_lifecycle_runtime_tests --test v2_knowledge_search_runtime_tests --test v2_knowledge_access_runtime_tests --locked --offline --quiet` -> PASS (3, 1, 2 plus 1 ignored); `cargo check -p cabinet-desktop-shell --locked --offline --quiet` -> PASS.
- 문서: `apps/desktop/src-tauri/src/source.md`.
- 위험/다음: production Tauri command and Keychain composition remain separate.
