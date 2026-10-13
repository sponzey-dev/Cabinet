# 작업 086: Personal-Local REST Five-Operation Handler Semantics
Status: Completed

## 목표와 범위

- [x] handler가 document, asset metadata, related, recent route를 각각 해당 typed common port로 한 번만 전달한다.
- [x] common execution의 not-found/stale/unavailable 분류가 safe 404/409/500 response로 유지됨을 handler-level fake-port test로 고정한다.
- 제외: actual TCP accept loop, desktop composition, settings UI, MCP.

## 방법 선택

- 현재 순간: task085가 search happy path와 request/access boundary no-I/O를 증명했지만 남은 네 operation의 handler-level dispatch는 component test에만 있다.
- 대상 언어·실행 단위: Rust `cabinet-server` transport-neutral REST handler integration tests with injected common ports.
- 지배적 위험: route-to-port 오배선 또는 common execution failure가 handler response에서 일반 500으로 손실되는 것.
- 선택한 방법론·패턴: RED-GREEN-REFACTOR; per-operation fake port call counts and content-free response assertions.
- 검증 근거·종료 기준: focused handler test가 five routes, no internal handle/path leakage와 404/409/500 failure mapping을 증명한다.

## 검증

- [x] RED: `AccessDenied`가 401로 합쳐지던 handler-level 403 expectation을 재현했다.
- [x] GREEN: remaining four route dispatch와 404/403/409/500 content-free responses를 focused fake-port tests로 통과시켰다.
- [x] REFACTOR: typed `SearchFailure`/all-operation fixture로 route call count와 response assertions을 중복 없이 고정했다.
- [x] DOCS: Not required — source index의 handler/response 책임은 task085와 동일하고, 내부 status branch 추가만 발생했다.
- [x] REVIEW: no socket, legacy route, raw request/log or MCP ownership.

## 결과

- 변경: remaining four route-to-port dispatch proof; common access denial은 bearer failure와 분리한 safe 403 `forbidden` response로 정정했다.
- 테스트: focused personal-local REST adapter suite -> PASS (26); `cargo check -p cabinet-server --locked --offline` -> PASS.
- 문서: source index unchanged (responsibility unchanged).
- 위험/다음: actual loopback TCP accept/write and desktop composition remain separate.
