# 작업 028: Public Knowledge Operation Catalog
Status: Completed

## 목표와 범위
- [x] v1 public knowledge contract가 `search`, `read_current`, `list_related`만 지원 operation으로 선언한다.
- [x] unknown/write operation은 catalog에서 fail-closed로 거부한다.
- 제외: listener, OpenAPI file generation, JSON-RPC method registration 및 write usecase.

## 방법 선택
- 현재 순간: mapper modules exist but no common operation catalog lets a future adapter discover allowed read-only operations without duplicating policy.
- 대상 언어·실행 단위: Rust protocol-neutral core catalog and contract test.
- 지배적 위험: future REST/MCP adapters expose write or disagree on the supported operation set.
- 선택한 방법론·패턴: TDD, closed enum with explicit string parser and fail-closed lookup.
- 검증 근거·종료 기준: exactly three v1 operations resolve; write/unknown return no operation.

## 검증
- [x] RED: public schema has no allowed-operation lookup.
- [x] GREEN: focused catalog test passes.
- [x] REFACTOR: no transport registration or listener is introduced.
- [x] DOCS: source index and task state synchronized.
- [x] REVIEW: no write command or payload is made public.

## 결과
- 변경: v1 catalog에 search/read_current/list_related만 허용하는 closed operation enum과 fail-closed lookup을 추가했다.
- 테스트: `cargo test -p cabinet-core --test public_knowledge_schema_tests --locked --offline` -> PASS
- 문서: core source index 동기화 완료.
- 위험/다음: actual OpenAPI declaration artifact와 transport registration are separate bounded contract tasks; listener remains out of scope.
