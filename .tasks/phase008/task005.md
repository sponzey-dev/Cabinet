# 작업 005: Knowledge Search Result Contract
Status: Completed

## 목표와 범위
- [x] v2 search result에 opaque scoped resource handle, bounded visible title/snippet/citation과 source revision을 정의한다.
- [x] raw path/version/storage identity와 empty/unbounded presentation fields를 fail-closed로 거부한다.
- 제외: ranking execution, index adapter, cursor pagination execution, REST/MCP serializer.

## 방법 선택
- 현재 순간: legacy search result는 raw `DocumentPath`와 unbounded string snippet을 반환하고 public-safe result가 없다.
- 대상 언어·실행 단위: Rust, `cabinet-ports` additive v2 output value와 focused contract test.
- 지배적 위험: opaque machine handle을 UI title로 쓰거나 raw storage locator를 public DTO에 다시 포함하는 것.
- 선택한 방법론·패턴: TDD, typed opaque reference and bounded presentation values.
- 검증 근거·종료 기준: malformed opaque values와 path-like title/snippet inputs are rejected; legacy result remains unchanged.

## 검증
- [x] RED: v2 result validation test가 missing types/errors로 실패했다.
- [x] GREEN: port output value와 focused test를 통과시켰다.
- [x] REFACTOR: cursor/resource/citation/revision opaque validation을 shared helper로 정리했다.
- [x] DOCS: ports source index와 public declaration 문서를 동기화했다.
- [x] REVIEW: raw path/version/storage identity, engine/transport imports와 logging surface를 확인했다.

## 결과
- 변경: public-safe v2 search result values와 focused contract tests.
- 테스트: `cargo test -p cabinet-ports --test knowledge_search_contract_tests --locked --offline` -> PASS (4); legacy search contract -> PASS (3).
- 문서: ports source index와 declaration docs 완료.
- 위험/다음: page/port execution, revision-aware cursor handling과 usecase integration은 다음 task로 분리한다.
