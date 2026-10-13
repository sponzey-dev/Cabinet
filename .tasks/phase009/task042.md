# 작업 042: P1 bounded document search snippets
Status: Completed

## 목표와 범위
- [x] v2 document search result가 title 반복 대신 canonical indexed body의 bounded plain-text matching context를 제공한다.
- [x] asset result는 safe metadata만 사용하고 path/internal identity/body 원문을 노출하지 않는 existing boundary를 유지한다.
- 제외: HTML highlights, editor rendering, raw Markdown/source endpoint, asset byte extraction.

## 방법 선택
- 현재 순간: all selected v2 query paths now share deterministic rank, but `knowledge_result` emits the title as every snippet, missing P1's bounded document context contract.
- 대상 언어·실행 단위: FTS5 selected adapter result projection and focused safe-result tests.
- 지배적 위험: contextual snippet implementation leaks raw Markdown, path/internal IDs, or causes query-time canonical storage reads.
- 선택한 방법론·패턴: RED document body fixture expects bounded plain context; GREEN carries only indexed projection content needed to produce safe context; assets stay metadata-only.
- 검증 근거·종료 기준: document body match yields bounded context containing query; asset and safe DTO tests preserve non-leak guarantees.

## 검증
- [x] RED: body-only document match returned the display title and contained no matching context.
- [x] GREEN: selected document queries carry indexed body only inside the adapter; matching line is Markdown-symbol/whitespace normalized and bounded to 240 Unicode scalars. Asset snippet remains the safe filename.
- [x] REFACTOR: no public engine/highlight types or query-time canonical storage read was added.
- [x] DOCS: platform source index, task/state updated.
- [x] REVIEW: focused test proves path exclusion, no heading marker, matching context and bound; safe result tests continue to pass.

## 결과
- 변경: v2 document result uses bounded plain indexed-body context rather than title repetition.
- 테스트: RED failed; `cargo test --locked --offline -p cabinet-platform --test fts5_search_index_tests` -> PASS (22); target `git diff --check` -> PASS.
- 문서: `crates/cabinet-platform/src/source.md`, task/state updated.
- 위험/다음: candidate comparison/scorecard evidence remains incomplete despite selected production adapter work; full release gates remain.
