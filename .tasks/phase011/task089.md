# 작업 089: Actual Client Five-Operation REST Fixture
Status: Completed

## 목표와 범위

- [x] actual loopback HTTP client가 search, document, asset metadata, related, recent의 safe success response를 각각 받는다.
- [x] five responses가 v2 URI와 public fields만 포함하며 current common port가 정확히 한 번씩 호출됨을 fixture로 증명한다.
- 제외: desktop lifecycle composition, concurrency, performance, settings UI, MCP.

## 방법 선택

- 현재 순간: task088이 actual Hyper/Tokio 404/400 boundary를 증명했지만 success operation은 transport-neutral handler test에만 있다.
- 대상 언어·실행 단위: Rust `cabinet-server` actual TCP HTTP client fixture and one-request runtime invocations.
- 지배적 위험: real HTTP metadata/body conversion이 safe response schema 또는 route-to-port dispatch를 변형하는 것.
- 선택한 방법론·패턴: RED-GREEN-REFACTOR; deterministic injected all-operation port and per-route client assertions.
- 검증 근거·종료 기준: five real client calls yield 200, opaque v2 URIs and exactly-one matching port calls.

## 검증

- [x] RED: actual client success fixture와 all-operation port가 없던 transport boundary를 test로 확장했다.
- [x] GREEN: five 200 response, v2 URI-only output 및 port별 one-call assertion을 통과시켰다.
- [x] REFACTOR: one-request client helper와 deterministic all-operation fake port로 중복을 정리했다.
- [x] DOCS: Not required — source index의 HTTP runtime 책임은 task088 이후 동일하며 test fixture만 확대했다.
- [x] REVIEW: no raw handle/path/token leakage, legacy route or MCP scope.

## 결과

- 변경: actual client all-operation semantic fixture.
- 테스트: `cargo test -p cabinet-server --test personal_local_rest_http_runtime_tests --locked --offline --quiet` -> PASS (3); `cargo check -p cabinet-server --locked --offline` -> PASS.
- 문서: source index unchanged (runtime responsibility unchanged).
- 위험/다음: persistent listener lifecycle and desktop-owned composition remain separate.
