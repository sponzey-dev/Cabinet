# 작업 007: Search Knowledge Usecase Contract
Status: Completed

## 목표와 범위
- [x] trusted access context와 v2 query port를 조합하는 `SearchKnowledge` usecase input/output/error contract를 추가한다.
- [x] port stale/access failures가 stable usecase errors로 매핑되고 transport type이 유입되지 않음을 테스트한다.
- 제외: production search adapter, UI/API/MCP serializer, ranking implementation.

## 방법 선택
- 현재 순간: v2 query/result/page/port는 있으나 UI, API, MCP가 공통으로 호출할 usecase DTO가 없다.
- 대상 언어·실행 단위: Rust, `cabinet-usecases` and focused fake-port test.
- 지배적 위험: usecase가 request/response framework type을 받거나 permission을 port 밖에서 적용하는 것.
- 선택한 방법론·패턴: TDD, explicit application input/output and port-error mapper.
- 검증 근거·종료 기준: fake port test가 trusted context/query 전달, stale/access error mapping과 output preservation을 증명한다.

## 검증
- [x] RED: SearchKnowledge contract test가 missing module로 실패했다.
- [x] GREEN: minimum usecase and focused test를 통과시켰다.
- [x] REFACTOR: legacy `SearchDocumentsUsecase`를 유지하고 v2 module을 병행했다.
- [x] DOCS: usecases source index와 public declaration 문서를 동기화했다.
- [x] REVIEW: framework type, post-filter permission, raw path/version logging 유입이 없음을 확인했다.

## 결과
- 변경: `SearchKnowledge` application input/output/error and focused fake-port test.
- 테스트: `cargo test -p cabinet-usecases --test search_knowledge_tests --locked --offline` -> PASS (2); legacy search test -> PASS (3).
- 문서: `crates/cabinet-usecases/src/source.md`와 declaration docs 완료.
- 위험/다음: current read/list related v2 usecase와 production adapter는 후속 task로 분리한다.
