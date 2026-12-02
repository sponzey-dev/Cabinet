# 작업 026: V2 Public Resource URI Boundary Contract
Status: Completed

## 목표와 범위
- [x] `cabinet://knowledge/v2/` public resource URI와 trusted common opaque resource handle 사이의 explicit pure boundary를 정의한다.
- [x] malformed/oversized/wrong-kind URI가 fail-closed 함을 contract test로 고정한다.
- [x] v1 handle input/output compatibility를 변경하지 않는다.
- 제외: HTTP/MCP listener, network parsing, storage lookup, write resource

## 방법 선택
- 현재 순간: v2 core/OpenAPI declares public URI while the trusted shared port uses `resource:v1:` handles; without a boundary an output cannot safely become a later v2 read input.
- 대상 언어·실행 단위: pure adapter codec and unit contract tests
- 지배적 위험: raw locator leakage, reversible unbounded opaque data, resource kind confusion, accepting a malformed URI into trusted input
- 선택한 방법론·패턴: strict versioned URI codec with bounded opaque payload and explicit resource kind; decode returns only validated `KnowledgeResourceHandle`
- 검증 근거·종료 기준: document/asset URI round-trips a valid opaque handle, rejects malformed/oversized/wrong-prefix/kind values, and does not mutate v1 mapper behavior.

## 검증
- [x] RED: missing module caused URI contract test compile failure
- [x] GREEN: strict document/asset URI codec and focused tests pass
- [x] DOCS: adapter source index boundary updated
- [x] REVIEW: no raw path/ID/decoded cursor or listener ownership

## 결과
- 변경: `cabinet://knowledge/v2/{document|asset}/{hex-encoded-handle}` pure codec with strict parse/decode
- 테스트: `cargo test -p cabinet-adapters --test v2_public_resource_uri_tests --locked --offline` -> PASS (2)
- 문서: `crates/cabinet-adapters/src/source.md` updated
- 위험/다음: v2 recent page does not currently carry resource kind, so URI presentation must be applied first to typed document/asset output paths or a future public semantic model must make kind explicit; do not guess a kind in mapper code.
