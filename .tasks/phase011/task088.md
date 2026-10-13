# 작업 088: Personal-Local REST HTTP Accept Boundary
Status: Completed

## 목표와 범위

- [x] private loopback socket에서 Hyper/Tokio HTTP/1 request 한 건을 bounded transport-neutral handler input으로 변환하고 safe response를 쓴다.
- [x] actual loopback HTTP client가 closed route/request boundary를 통과해 exact status/body를 받는 focused test를 만든다.
- 제외: desktop lifecycle composition, multi-request concurrency policy, settings UI, MCP.

## 방법 선택

- 현재 순간: task087이 actual private socket과 endpoint를 만들었고 task085–086이 complete transport-neutral handler를 제공하지만 둘은 아직 연결되지 않았다.
- 대상 언어·실행 단위: Rust `cabinet-server` Hyper/Tokio outer transport adapter with injected handler dependencies.
- 지배적 위험: raw HTTP body/header가 bounds 밖에서 parse되거나 legacy route/socket path가 혼입되는 것.
- 선택한 방법론·패턴: RED-GREEN-REFACTOR; one-request serialized accept boundary, Hyper parser, bounded collected body and actual client test.
- 검증 근거·종료 기준: socket-derived endpoint의 client request가 handler safe response를 받고 unknown/invalid boundary가 no-usecase response로 끝난다.

## 검증

- [x] RED: actual client가 call할 HTTP runtime module 부재를 test로 재현했다.
- [x] GREEN: one-request Hyper/Tokio accept, bounded body, safe response writer와 404/400 actual-client tests를 통과시켰다.
- [x] REFACTOR: body 수집 뒤 actual byte length를 request gate DTO에 반영하고 빈 GET body를 empty JSON object로 처리했다.
- [x] DOCS: source index와 runtime boundary contract를 동기화했다.
- [x] REVIEW: no legacy composition, wildcard bind, CORS, raw token/body logs or MCP ownership.

## 결과

- 변경: private socket clone 기반 Hyper/Tokio one-request runtime boundary.
- 테스트: `cargo test -p cabinet-server --test personal_local_rest_http_runtime_tests --locked --offline --quiet` -> PASS (2).
- 문서: `crates/cabinet-server/src/source.md` updated.
- 위험/다음: actual client five-operation success and lifecycle/desktop composition remain separate.
