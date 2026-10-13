# 작업 023: Knowledge Read/Search Scope Enforcement
Status: Completed

## 목표와 범위
- [x] `SearchKnowledge`는 trusted context의 `Search` scope 없이는 port를 호출하지 않고 `AccessDenied`로 실패한다.
- [x] `ReadCurrentKnowledge`는 trusted context의 `Read` scope 없이는 port를 호출하지 않고 `AccessDenied`로 실패한다.
- 제외: authentication provider, audience/workspace identity validation adapter, listener 및 public error framing.

## 방법 선택
- 현재 순간: trusted context는 scope를 보유하지만 v2 usecase가 scope를 확인하지 않아 port 구현마다 권한 정책이 달라질 수 있다.
- 대상 언어·실행 단위: Rust usecase, fake port contract test.
- 지배적 위험: scope 없는 caller의 query/read가 storage adapter까지 도달하거나 consumer별 정책이 달라지는 문제.
- 선택한 방법론·패턴: TDD, usecase boundary guard before port I/O.
- 검증 근거·종료 기준: missing scope returns `AccessDenied` and fake port call count remains zero.

## 검증
- [x] RED: missing scope reaches the port or lacks an `AccessDenied` result.
- [x] GREEN: search/read guard tests pass.
- [x] REFACTOR: trusted context remains the authority source; no payload scope is introduced.
- [x] DOCS: usecase source index and task state synchronized.
- [x] REVIEW: no authentication/listener/runtime scope added.

## 결과
- 변경: `SearchKnowledge`는 `Search`, `ReadCurrentKnowledge`는 `Read` scope를 usecase 경계에서 검사하고 port 호출 전 `AccessDenied`를 반환한다. REST current-read error mapping도 access denied를 보존한다.
- 테스트: `cargo test -p cabinet-usecases --test search_knowledge_tests --test read_current_knowledge_tests --locked --offline`, `cargo test -p cabinet-server --test v1_knowledge_search_mapper_tests --test v1_current_knowledge_mapper_tests --locked --offline` -> PASS
- 문서: usecases source index 동기화 완료.
- 위험/다음: audience/workspace matching은 authentication/composition adapter가 trusted context를 만들 때의 다음 contract이며, listener 구현은 여전히 범위 밖이다.
