# 작업 006: Knowledge Search Port and Page Contract
Status: Completed

## 목표와 범위
- [x] trusted access context와 v2 query를 받는 current-only knowledge search port 및 revision-aware result page contract를 정의한다.
- [x] current source revision, results, next opaque cursor와 stale error 의미를 contract test로 고정한다.
- 제외: production adapter, legacy index migration, ranking algorithm, REST/MCP schema.

## 방법 선택
- 현재 순간: v2 query/result values는 있으나 access context를 받는 port와 revision-aware page boundary가 없다.
- 대상 언어·실행 단위: Rust, `cabinet-ports` trait/value contract와 focused contract test.
- 지배적 위험: permission을 application memory 후처리로 되돌리거나 current/history authority를 섞는 것.
- 선택한 방법론·패턴: TDD, query port accepts trusted context and returns explicit page/failure values.
- 검증 근거·종료 기준: port fake test가 context/query 전달, next cursor/revision 반환과 stale failure를 증명한다.

## 검증
- [x] RED: v2 port/page contract test가 missing types로 실패했다.
- [x] GREEN: trait, page and error contract를 추가하고 focused tests를 통과시켰다.
- [x] REFACTOR: legacy port를 유지하고 v2 page revision consistency를 value boundary에 격리했다.
- [x] DOCS: ports source index와 public declaration 문서를 동기화했다.
- [x] REVIEW: no engine/transport imports, no post-filter permission and current-only semantics를 확인했다.

## 결과
- 변경: trusted current-only v2 search port/page/error contract.
- 테스트: `cargo test -p cabinet-ports --test knowledge_search_contract_tests --locked --offline` -> PASS (6); legacy search contract -> PASS (3).
- 문서: ports source index와 public declaration docs 완료.
- 위험/다음: port consumer usecase와 production adapter are separate; task007에서 usecase input/output을 연결한다.
