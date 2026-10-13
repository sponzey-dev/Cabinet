# 작업 031: Selected FTS5 performance acceptance evidence
Status: Completed

## 목표와 범위
- [x] selected FTS5 adapter의 required P1 search evidence와 acceptance results를 current code/config로 재측정한다.
- [x] local/REST-MCP mapper latency, commit-to-search, no-full-scan evidence가 completion criteria를 실제로 충족하는지 판정한다.
- 제외: listener deployment, new search engine candidate, unrelated UI redesign.

## 방법 선택
- 현재 순간: FTS5 is selected and desktop/MCP composition exists, but plan acceptance requires measured evidence under fixed corpus/scenarios.
- 대상 언어·실행 단위: Rust P1 candidate/release evidence runners and validation tests.
- 지배적 위험: old/candidate evidence or narrowed test conditions are incorrectly treated as selected production evidence.
- 선택한 방법론·패턴: evidence-first rehearsal with existing corpus fingerprint, hard-gate validation, no code behavior changes unless evidence exposes a defect.
- 검증 근거·종료 기준: selected FTS5 evidence covers required corpus/scenarios/boundaries and validates all P1 hard gates.

## 검증
- [x] RED: candidate-only probe is not selected desktop/MCP composition evidence; the 100k dense MCP release test exceeded the test framework's 60-second long-running warning before it could produce a p95 result.
- [x] GREEN: release desktop v2 runtime test covers selected FTS5, usecase and safe DTO at local 10k (p95 <1ms); exact shared 100k MCP document-only composition covers query and 100 commit-to-search cycles (both p95 <1ms); candidate FTS5 release probes cover all 12 scenario aggregates at both corpus sizes.
- [x] REFACTOR: selected adapter batches rebuilds and keeps durable document row locators; replacement/deletion and document-only cursor paging avoid FTS virtual-table record scans and dense title ordering.
- [x] DOCS: acceptance evidence and selected adapter source index synchronized.
- [x] REVIEW: local mixed 10k and shared mixed 100k selected-composition hard gates pass; row-locator, bounded per-kind search-after and cursor behavior are covered.

## 결과
- 변경: `Fts5SearchIndex` persists document/asset row locators, batches both projection kinds, and uses native per-kind rowid search-after with bounded document/asset interleaving for mixed v2 pages; release-only desktop/MCP composition acceptance tests cover selected adapter paths.
- 테스트: PASS `cargo test --locked --offline -p cabinet-platform --test fts5_search_index_tests` (16); PASS release desktop mixed 10k documents + 5k assets v2 p95 <1ms; PASS release MCP mixed 100k documents + 50k assets query p95 <1ms and 100 document/asset commit-to-search cycles each p95 <1ms; PASS candidate scorecard/evidence tests (10).
- 문서: `crates/cabinet-platform/src/source.md` synchronized.
- 위험/다음: performance evidence now covers the selected search composition; remaining P1 release evidence and status-document synchronization are separate work.
