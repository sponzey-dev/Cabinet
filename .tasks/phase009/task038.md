# 작업 038: P1 mixed ranking deep-page contract
Status: Completed

## 목표와 범위
- [x] relevance-tiered mixed results paginate without duplicate or skipped result across a revision-bound opaque cursor.
- [x] same tier visible-title/source-kind/opaque stable identity tie-break remains deterministic.
- 제외: new rank tiers, UI rendering, public cursor shape changes.

## 방법 선택
- 현재 순간: task037 introduced adapter-private mixed relevance tiers, but prior deep-page proof covered rowid-interleaved pages only.
- 대상 언어·실행 단위: `Fts5SearchIndex` mixed knowledge-search cursor test.
- 지배적 위험: relevance sort changes page boundary yet per-kind cursor state silently replays or skips same-tier rows.
- 선택한 방법론·패턴: RED multi-page mixed fixture with exact and partial labels; GREEN adjusts only cursor state/query predicate needed for complete ordered traversal.
- 검증 근거·종료 기준: all pages concatenate to the deterministic expected result set with no duplicate and stale revision remains fail-closed.

## 검증
- [x] RED: initial assertion exposed that same normalized primary label uses the documented source-kind tie-break (`asset_metadata` before `document`), rather than an implicit document-first policy; no duplicate/skip was observed.
- [x] GREEN: two pages traverse exact and partial document/asset fixtures exactly once in the deterministic tier/title/source-kind order.
- [x] REFACTOR: no production change required; existing opaque revision-bound mixed search-after predicate covers the new tier key.
- [x] DOCS: Not required: adapter responsibility and public contract are unchanged; task/state only.
- [x] REVIEW: result titles and opaque cursors remain the only presentation/cursor values; tier, identity and engine internals stay private.

## 결과
- 변경: adds tiered mixed deep-page characterization coverage.
- 테스트: `cargo test --locked --offline -p cabinet-platform --test fts5_search_index_tests` -> PASS (18); target `git diff --check` -> PASS.
- 문서: task/state updated; source index unchanged because production responsibility did not change.
- 위험/다음: P1 still needs normalized tag/body/media-type tier ordering and full release evidence.
