# 작업 004: Knowledge Search Query V2 Contract
Status: Completed

## 목표와 범위
- [x] current-only knowledge search의 normalized query, requested source kinds, bounded limit와 opaque cursor value contract를 추가한다.
- [x] empty/control query, unsupported source, invalid bound와 malformed cursor를 fail-closed로 테스트한다.
- 제외: search engine 교체, ranking/snippet/result port, pagination execution과 API/MCP schema.

## 방법 선택
- 현재 순간: `SearchQuery`는 text/limit만 표현하고 raw path result를 반환하며 revision/cursor/source selection이 없다.
- 대상 언어·실행 단위: Rust, `cabinet-ports` additive v2 query contract와 focused contract test.
- 지배적 위험: existing `SearchQuery`를 breaking change로 바꾸거나 history/storage locator를 query contract에 포함하는 것.
- 선택한 방법론·패턴: TDD, additive immutable request value and bounded opaque cursor.
- 검증 근거·종료 기준: v2 test가 invalid inputs를 reject하고 legacy search contract remains unchanged.

## 검증
- [x] RED: v2 query/cursor/source validation test가 missing module로 실패했다.
- [x] GREEN: new port value contract와 focused test를 통과시켰다.
- [x] REFACTOR: legacy `SearchQuery`를 유지하고 P0 v2 type을 additive module로 분리했다.
- [x] DOCS: ports source index와 public declaration 문서를 동기화했다.
- [x] REVIEW: current-only, no raw path/version and no engine/transport imports를 확인했다.

## 결과
- 변경: `knowledge_search` port value, export와 focused contract test.
- 테스트: `cargo test -p cabinet-ports --test knowledge_search_contract_tests --locked --offline` -> PASS (2); legacy search contract -> PASS (3).
- 문서: `crates/cabinet-ports/src/source.md`와 declaration docs 완료.
- 위험/다음: source capability, ranking/result/citation, revision과 usecase integration은 다음 task로 분리한다.
