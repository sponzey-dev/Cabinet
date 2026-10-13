# 작업 022: Public Knowledge Error Meaning Alignment
Status: Completed

## 목표와 범위
- [x] REST v1와 MCP request mapper 오류가 public v1 catalog의 stable error meaning을 직접 반환하도록 정렬한다.
- [x] transport-specific diagnostic code는 유지하되 public contract meaning과 분리한다.
- 제외: listener, HTTP/MCP error framing, authentication provider, deployment 및 write API.

## 방법 선택
- 현재 순간: schema field drift는 catalog로 막았지만 REST/MCP mapper error enum은 shared semantic catalog를 직접 참조하지 않는다.
- 대상 언어·실행 단위: Rust, mapper error-to-catalog mapping and focused contract tests.
- 지배적 위험: transport code prefix가 public error meaning으로 오인되거나 adapter별 의미가 달라지는 문제.
- 선택한 방법론·패턴: TDD, explicit total mapping from adapter error enum to immutable public error enum.
- 검증 근거·종료 기준: all mapper error variants map to one catalog meaning; raw request payload is never included.

## 검증
- [x] RED: mapper error has no shared public meaning accessor.
- [x] GREEN: complete mappings and focused tests pass.
- [x] REFACTOR: transport code remains adapter-owned; core catalog remains transport-neutral.
- [x] DOCS: relevant source index and task state synchronized.
- [x] REVIEW: no listener, framing or sensitive logging scope added.

## 결과
- 변경: MCP invalid-argument 및 REST v1 read/search error enum이 `PublicKnowledgeError`를 직접 반환하게 했다. 기존 adapter diagnostic code는 유지했다.
- 테스트: `cargo test -p cabinet-adapters --test mcp_knowledge_mapper_tests --locked --offline`, `cargo test -p cabinet-server --test v1_knowledge_search_mapper_tests --test v1_current_knowledge_mapper_tests --locked --offline` -> PASS
- 문서: adapters와 server source index 동기화 완료.
- 위험/다음: error 의미는 정렬됐지만 HTTP/MCP framing과 listener는 아직 구현 범위가 아니다.
