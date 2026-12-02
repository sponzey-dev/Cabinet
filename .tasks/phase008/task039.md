# 작업 039: V2 Knowledge Search to Retrieval Consumer Contract
Status: Completed

## 목표와 범위
- [x] common `KnowledgeSearchPage` safe result를 existing retrieval boundary가 소비할 transport-neutral retrieval candidate input으로 매핑한다.
- [x] trusted context, opaque resource/citation/revision와 bounded visible content contract를 유지하며 LLM provider 호출은 하지 않는다.
- 제외: provider call, prompt construction, embedding/vector engine, desktop UI migration and listener.

## 방법 선택
- 현재 순간: P0 v2 search supports REST/MCP, while existing LLM retrieval uses a parallel legacy DTO/port boundary.
- 대상 언어·실행 단위: Rust adapter mapper and focused contract tests.
- 지배적 위험: mapping leaks raw path/ID, loses source revision/citation, or couples v2 usecase to legacy retrieval/provider types.
- 선택한 방법론·패턴: TDD, outer adapter maps common safe DTOs to existing retrieval values.
- 검증 근거·종료 기준: one page maps with stable opaque provenance; unsupported source and unsafe value failure paths are explicit.

## 검증
- [x] RED: no v2-to-retrieval mapping exists.
- [x] GREEN: focused adapter contract test passes.
- [x] REFACTOR: usecases/domain do not import retrieval adapter/provider types.
- [x] DOCS: source indexes synchronized.
- [x] REVIEW: no provider, prompt, listener or sensitive logging added.

## 결과
- 변경: `KnowledgeRetrievalMapper` maps v2 safe search results to provider-neutral allowed/current retrieval candidates with opaque resource/citation provenance.
- 테스트: `cargo test -p cabinet-adapters --test knowledge_retrieval_mapper_tests --locked --offline` -> PASS
- 문서: adapters source index 동기화 완료.
- 위험/다음: desktop UI remains on legacy search; provider/prompt/listener remain explicitly out of scope.
