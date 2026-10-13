# 작업 040: P1 document-only relevance cutover
Status: Completed

## 목표와 범위
- [x] document-only selected v2 search를 rowid order에서 P1 relevance tier/search-after contract로 전환한다.
- [x] document-only tag exact match가 body-only match보다 앞서는 deterministic page를 검증한다.
- 제외: legacy `SearchIndex` compatibility rank, UI policy, asset behavior.

## 방법 선택
- 현재 순간: task039 fixes mixed pages, but document-only v2 route still explicitly uses native rowid order and therefore violates the same approved relevance contract.
- 대상 언어·실행 단위: `Fts5SearchIndex` document-only v2 query and cursor tests.
- 지배적 위험: per-kind rowid cursor fields leak old ordering and cause rank drift between document-only and mixed v2 requests.
- 선택한 방법론·패턴: RED reverse-title tag/body fixture through document-only request; GREEN uses the same adapter-private tiered search-after semantics without changing public cursor shape.
- 검증 근거·종료 기준: document-only order agrees with the mixed relevance tier for same documents and stale cursor remains fail-closed.

## 검증
- [x] RED: document-only rowid request returned a body match before a tag exact match.
- [x] GREEN: document-only selected v2 query now applies primary/tag/body tiers and revision-bound title/identity search-after.
- [x] REFACTOR: removed the superseded document rowid cursor branch; legacy `SearchIndex` compatibility remains separate.
- [x] DOCS: platform source index, task/state updated.
- [x] REVIEW: public result/cursor remains opaque; rank and engine details remain adapter-private.

## 결과
- 변경: document-only v2 selected search now shares deterministic relevance tiers with mixed v2 search.
- 테스트: RED failed; `cargo test --locked --offline -p cabinet-platform --test fts5_search_index_tests` -> PASS (20); target `git diff --check` -> PASS.
- 문서: `crates/cabinet-platform/src/source.md`, task/state updated.
- 위험/다음: asset-only v2 search still uses its separate rowid ordering; full P1 rank/cutover and release gates remain.
