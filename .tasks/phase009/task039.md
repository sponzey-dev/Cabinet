# 작업 039: P1 tag/body mixed relevance tiers
Status: Completed

## 목표와 범위
- [x] mixed selected FTS5 rank order를 primary exact/partial 뒤에 normalized document tag exact/partial, body 또는 safe media-type match 순으로 확장한다.
- [x] document tag match가 body-only match보다 먼저 나오는 결정적 결과를 검증한다.
- 제외: fuzzy/semantic ranking, snippet redesign, public DTO/cursor format 변경.

## 방법 선택
- 현재 순간: task037 distinguishes primary labels but folds tag, body and media-type matches into one residual tier, contrary to P1 relevance contract.
- 대상 언어·실행 단위: selected FTS5 mixed query and focused adapter tests.
- 지배적 위험: parser-derived tag relevance is erased by raw FTS candidate order or a body match outranks the tag contract.
- 선택한 방법론·패턴: RED reverse-insertion tag/body fixture; GREEN assigns adapter-private indexed field tiers before deterministic tie-break.
- 검증 근거·종료 기준: tag exact/partial and body/media-type order is observed through safe v2 results; full FTS focused suite passes.

## 검증
- [x] RED: a reverse-title fixture returned body-only match before parser-tag exact match because both used the residual tier.
- [x] GREEN: mixed SQL tier is primary exact, primary partial, tag exact, tag partial, then remaining indexed body/safe-media-type match.
- [x] REFACTOR: ranking remains adapter-private SQL over projection fields with the existing opaque cursor predicate.
- [x] DOCS: platform source index, task/state updated.
- [x] REVIEW: no Markdown/path scan, engine score, tag parser state, or internal ID crosses the result boundary.

## 결과
- 변경: selected mixed FTS5 rank now distinguishes parser tags from body/safe media-type matches.
- 테스트: RED failed; `cargo test --locked --offline -p cabinet-platform --test fts5_search_index_tests` -> PASS (19).
- 문서: `crates/cabinet-platform/src/source.md`, task/state updated.
- 위험/다음: document-only v2 search still has its legacy rowid ordering and needs the same relevance contract before P1 ranking is complete.
