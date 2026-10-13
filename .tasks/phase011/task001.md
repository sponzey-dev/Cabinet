# 작업 001: 불변 v1과 v2 공개 지식 계약
Status: Completed

## 목표와 범위
- [x] 기존 v1 schema/OpenAPI의 3개 read-only operation을 바꾸지 않는다.
- [x] v2 schema/OpenAPI에 search, current document, asset metadata, related, recent changes의 안전한 public contract를 선언한다.
- 제외: listener, credential, storage, MCP framing, usecase 구현

## 방법 선택
- 현재 순간: v1은 immutable closed catalog이고 asset/recent public port와 v2 OpenAPI는 없다.
- 대상 언어·실행 단위: Rust `cabinet-core` public schema와 handwritten OpenAPI contract
- 지배적 위험: v1 mutation 또는 public schema에 path/internal ID/history locator를 새로 노출하는 것
- 선택한 방법론·패턴: TDD contract golden → additive V2 catalog → OpenAPI alignment
- 검증 근거·종료 기준: core schema/OpenAPI tests가 v1 보존과 v2 fields/routes/read-only를 증명한다.

## 검증
- [x] RED: v2 catalog/OpenAPI absence와 v1 immutability를 검증하는 실패 test
- [x] GREEN: 최소 v2 schema·OpenAPI와 alignment test
- [x] REFACTOR: shared safe-field/operation assertions을 정리하고 집중 test 재실행
- [x] DOCS: `crates/cabinet-core/src/source.md`, `contracts/openapi/source.md` 갱신
- [x] REVIEW: public fields, versioning, write/path/internal ID/history locator 부재 확인

## 결과
- 변경: `PublicKnowledgeSchema::v2`, `v2-knowledge.yaml`, v1/v2 contract tests
- 테스트: `cargo test -p cabinet-core --test public_knowledge_schema_tests --test public_knowledge_openapi_tests --test public_knowledge_v2_openapi_tests --locked --offline` -> PASS (9)
- 문서: core/OpenAPI source index 갱신
- 위험/다음: asset metadata의 current-only port/usecase를 별도 task로 구현
