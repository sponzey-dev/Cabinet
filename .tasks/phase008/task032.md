# 작업 032: OpenAPI Public Error Declaration
Status: Completed

## 목표와 범위
- [x] OpenAPI v1 declaration이 stable public knowledge error vocabulary를 reusable error schema로 명시한다.
- [x] read/search/related endpoints가 relevant non-success response를 expose while no raw error detail is declared.
- 제외: listener, HTTP error serializer, stack trace and credential handling.

## 방법 선택
- 현재 순간: core catalog and mapper errors are aligned but OpenAPI only declares successful response schemas.
- 대상 언어·실행 단위: OpenAPI YAML and Rust static declaration contract test.
- 지배적 위험: external consumers infer unstable error shapes or receive raw implementation details.
- 선택한 방법론·패턴: TDD, single safe error schema tied to core public error keys.
- 검증 근거·종료 기준: all catalog error keys appear in declaration; no path/storage/internal identifiers appear.

## 검증
- [x] RED: OpenAPI contract test proves public error declaration absent.
- [x] GREEN: error schema declaration test passes.
- [x] REFACTOR: error representation remains descriptive, not HTTP runtime implementation.
- [x] DOCS: contract source index and task state synchronized.
- [x] REVIEW: no raw debug detail, listener or secret fields added.

## 결과
- 변경: OpenAPI v1에 reusable `PublicKnowledgeError` response/schema와 six stable error keys를 추가했다.
- 테스트: `cargo test -p cabinet-core --test public_knowledge_openapi_tests --locked --offline` -> PASS
- 문서: contracts OpenAPI source index 동기화 완료.
- 위험/다음: HTTP serialization and listener remain deliberately out of scope.
