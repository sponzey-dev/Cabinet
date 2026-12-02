# 작업 093: Nonblocking REST Connection Step
Status: Completed

## 목표와 범위

- [x] bound loopback socket에 연결이 없으면 즉시 반환하는 REST one-connection step을 제공한다.
- [x] 연결된 HTTP/1 요청은 기존 safe handler를 그대로 거쳐 처리한다.
- 제외: desktop thread/channel worker, Tauri command/UI, token reveal, MCP.

## 방법 선택

- 현재 순간: `serve_one`은 one client를 기다리므로 desktop worker가 stop signal을 폴링할 수 없다.
- 대상 언어·실행 단위: `cabinet-server` Hyper/Tokio outer HTTP runtime.
- 지배적 위험: nonblocking accept가 safe handler/auth/body bound를 우회하거나 busy-wait worker를 강제하는 것.
- 선택한 방법론·패턴: RED-GREEN-REFACTOR; same accepted-connection handler, `WouldBlock` only as a no-work result.
- 검증 근거·종료 기준: no-client step completes without network I/O; existing actual-client tests still prove safe handler path.

## 검증

- [x] RED: no-client nonblocking step contract test.
- [x] GREEN: minimal accepted-connection step reusing HTTP/1 handling.
- [x] REFACTOR: blocking `serve_one` and nonblocking actual-client handler tests share `serve_http1_connection`.
- [x] DOCS: server source index and task state.
- [x] REVIEW: no new route/parser/storage/legacy/MCP path.

## 결과

- 변경: `try_serve_one` returns `false` only for socket `WouldBlock`, otherwise services the same Hyper HTTP/1 safe handler as `serve_one`.
- 테스트: `cargo test -p cabinet-server --test personal_local_rest_http_runtime_tests --locked --offline --quiet` -> PASS (5); `cargo check -p cabinet-server --locked --offline --quiet` -> PASS.
- 문서: `crates/cabinet-server/src/source.md`.
- 위험/다음: desktop worker must provide bounded backoff and own start/stop sequencing.
