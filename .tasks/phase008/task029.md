# 작업 029: Versioned Public Knowledge OpenAPI Declaration
Status: Completed

## 목표와 범위
- [x] v1 read-only knowledge operation과 safe schemas를 선언하는 OpenAPI artifact를 추가한다.
- [x] declaration test가 catalog operation/field contract와 raw locator/write exclusion을 검증한다.
- 제외: HTTP listener, authentication implementation, code generation 및 deployment.

## 방법 선택
- 현재 순간: public schema catalog/mappers exist but no versioned REST declaration artifact lets external consumers validate the contract.
- 대상 언어·실행 단위: OpenAPI YAML plus Rust declaration contract test.
- 지배적 위험: artifact drifts from closed catalog or implies a listener/write API exists.
- 선택한 방법론·패턴: TDD, static v1 declaration verified against core catalog values.
- 검증 근거·종료 기준: `/v1/knowledge/search`, `/v1/knowledge/current`, `/v1/knowledge/related` only; no write/path/storage fields.

## 검증
- [x] RED: versioned OpenAPI declaration and catalog compatibility test are absent.
- [x] GREEN: declaration test passes.
- [x] REFACTOR: artifact remains descriptive and does not create a runtime listener.
- [x] DOCS: contracts source index and task state synchronized.
- [x] REVIEW: no credential, raw locator or write operation declared.

## 결과
- 변경: `contracts/openapi/v1-knowledge.yaml`에 search/current/related GET declaration과 bounded query parameter 및 safe response schema를 추가했다.
- 테스트: `cargo test -p cabinet-core --test public_knowledge_openapi_tests --test public_knowledge_schema_tests --locked --offline` -> PASS
- 문서: contracts openapi index 및 core source index 동기화 완료.
- 위험/다음: declaration은 descriptive contract이며 listener, auth implementation, codegen과 deployment는 아직 범위 밖이다.
