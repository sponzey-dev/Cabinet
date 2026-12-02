# 작업 037: P1 engine-neutral primary-label ranking
Status: Completed

## 목표와 범위
- [x] selected FTS5 mixed document/asset search가 insertion order가 아니라 승인된 primary-label relevance tier로 결과를 정렬한다.
- [x] exact primary label이 partial primary label보다 앞서는 deterministic result를 검증한다.
- 제외: body/tag tier 전체 구현, public DTO 변경, search engine 교체.

## 방법 선택
- 현재 순간: selected adapter mixed search는 per-kind rowid page를 interleave해 insertion order가 visible ranking을 결정한다. P1 contract requires engine-neutral exact/partial primary-label tiers.
- 대상 언어·실행 단위: `Fts5SearchIndex` adapter and focused knowledge-search tests.
- 지배적 위험: raw rowid/engine order가 user-visible mixed rank와 opaque cursor semantics를 결정하는 것.
- 선택한 방법론·패턴: RED creates reverse-insertion exact/partial document and asset fixtures; GREEN computes a bounded adapter-private primary-label tier from indexed fields; cursor ordering remains revision-bound.
- 검증 근거·종료 기준: focused tests establish exact before partial independent of insertion order and existing pagination/visibility tests pass.

## 검증
- [x] RED: reverse insertion returned partial document before exact asset primary label.
- [x] GREEN: mixed FTS5 query assigns exact, partial, then other-match tiers using indexed primary-label columns and revision-bound cursor tie-breakers.
- [x] REFACTOR: adapter-private tier is not serialized; opaque resource/cursor and indexed query boundary remain intact.
- [x] DOCS: platform source index, task/state updated.
- [x] REVIEW: focused suite retains path exclusion, opaque cursor and workspace-isolation coverage.

## 결과
- 변경: mixed document/asset query now has deterministic primary-label relevance tiers instead of rowid interleaving.
- 테스트: RED failed; `cargo test --locked --offline -p cabinet-platform --test fts5_search_index_tests` -> PASS (17); target `git diff --check` -> PASS.
- 문서: `crates/cabinet-platform/src/source.md`, task/state updated.
- 위험/다음: P1 still needs the remaining tag/body tier, mixed deep-page evidence and full release gates.
