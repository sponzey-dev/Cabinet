# 작업 006: FTS5 projection adapter seam
Status: Completed

## 목표와 범위

- [x] selected FTS5를 `KnowledgeSearchPort` 계열 계약 뒤의 projection adapter로 도입할 수 있는 bounded seam을 만든다.
- [x] projection generation lifecycle의 shadow-ready/validation input을 explicit typed contract로 고정한다.
- 제외: desktop composition switch, public DTO 변경, durable current/asset projection write 또는 shared release activation.

## 방법 선택

- 현재 순간: task005가 FTS5를 benchmark-selected candidate로 결정했지만 production search는 legacy snapshot/full-scan 경로를 사용한다.
- 대상 언어·실행 단위: ports/usecase contract와 platform FTS5 infrastructure adapter의 최소 seam.
- 지배적 위험: FTS5/SQLite 타입·query syntax·filesystem 경로가 domain/usecase/public transport로 새는 것.
- 선택한 방법론·패턴: TDD, dependency inversion, immutable projection input and generation-state contract.
- 검증 근거·종료 기준: usecase는 engine type 없이 port만 사용하고, adapter는 safe projection input을 indexed query로 처리하며 shadow validation failure가 active generation을 바꾸지 않는다.

## 검증

- [x] RED: adapter absence와 validation success/failure generation transition test.
- [x] GREEN: FTS5 `SearchIndex` upsert/search/delete·workspace isolation·FTS syntax literalization, safe current `KnowledgeSearchPort` result와 mutation revision, opaque revision-bound search-after, pure generation lifecycle를 구현했다.
- [x] REFACTOR: shared row mapper, workspace revision과 bounded cursor registry로 query path를 정리하고 focused regression을 통과했다.
- [x] DOCS: source index·task/state 동기화.
- [x] REVIEW: no production switch, no raw body/path/ID output, no offset/full-scan fallback.

## 결과

- 변경: feature-gated in-memory `Fts5SearchIndex`가 existing `SearchIndex`와 current `KnowledgeSearchPort`를 구현하고 FTS5 syntax characters를 phrase-escaped plain text로 처리한다. trusted Search scope, opaque result/citation/revision만 허용하며 workspace mutation마다 revision을 변경하고 bounded registry-backed search-after cursor가 query/workspace/revision mismatch를 `IndexStale`로 거부한다. `SearchProjectionGeneration`은 absent/build/shadow/validation/active와 degraded/rebuild/recovery를 pure transition으로 고정한다.
- 테스트: FTS5 index tests 7, generation tests 4 PASS.
- 문서: ports/platform source index 동기화.
- 위험/다음: cursor registry와 generation state의 durable manifest·restart/corruption integration은 Phase 3 lifecycle task에서 구현해야 한다.
