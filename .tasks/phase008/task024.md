# 작업 024: External Related-Knowledge Input Contract
Status: Completed

## 목표와 범위
- [x] REST v1 및 MCP가 opaque resource와 bounded limit만 받아 공통 `ListRelatedKnowledge` input으로 매핑한다.
- [x] actor, workspace, audience, scope, raw locator와 unbounded limit은 external payload에서 거부한다.
- 제외: listener, related-result serialization, graph rendering, write API.

## 방법 선택
- 현재 순간: common related-knowledge usecase는 있으나 REST/MCP read/search mapper와 연결되지 않아 외부 search-and-link contract가 불완전하다.
- 대상 언어·실행 단위: Rust protocol mapper and focused contract tests.
- 지배적 위험: related query가 trusted authority를 payload에서 수신하거나 raw internal locator를 허용하는 문제.
- 선택한 방법론·패턴: TDD, untrusted payload + separately supplied `TrustedAccessContext`.
- 검증 근거·종료 기준: valid opaque resource maps; raw path/zero-or-unbounded limit fails closed.

## 검증
- [x] RED: no external related input mapper exists.
- [x] GREEN: REST/MCP mapper tests pass.
- [x] REFACTOR: common usecase owns operation semantics; adapters own input representation only.
- [x] DOCS: relevant source indexes and task state synchronized.
- [x] REVIEW: no listener, result framing or graph UI scope added.

## 결과
- 변경: MCP와 REST v1 related mapper가 opaque resource와 1..100 limit만 공통 `ListRelatedKnowledgeInput`으로 변환한다.
- 테스트: `cargo test -p cabinet-adapters --test mcp_knowledge_mapper_tests --locked --offline`, `cargo test -p cabinet-server --test v1_related_knowledge_mapper_tests --locked --offline` -> PASS
- 문서: adapters와 server source index 동기화 완료.
- 위험/다음: related result serialization과 listener는 범위 밖이며, common related usecase의 `Read` scope guard는 별도 task가 필요하다.
