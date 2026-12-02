# 작업 015: Global Graph current-authority filtering
Status: Completed

## 목표와 범위
- [x] Current document catalog remains the authority for document nodes; Graph relation projections remain the authority for edges.
- [x] Stale/deleted projection documents and their dangling edges do not reappear; `existing documents only` excludes unresolved/absent nodes.
- [x] Orphan visibility, candidate/filtered counts and snapshot continuation/revision expiry match the current-source contract.
- 제외: tag query/presentation-preference verification (follow-up task), visual redesign, package/GUI acceptance.

## 방법 선택
- 현재 순간: source indexes map usecase authority to `authoritative_global_graph.rs` and native composition to `DesktopGlobalKnowledgeGraphRuntime`; their suites already contain focused catalog, deleted-node, orphan and revision tests.
- 대상 언어·실행 단위: Rust usecase and desktop Tauri runtime integration tests, synthetic documents/projections only.
- 지배적 위험: stale relation projection or version pointer can resurrect a deleted document; filtering may leave dangling edges or distort counts.
- 선택한 방법론·패턴: inspect authority/filter branches, run focused current-source usecase and native runtime suites, patch only if a reproducible contract gap appears.
- 검증 근거·종료 기준: current-only documents and relation edges are independently sourced, deleted/stale nodes are absent with their edges, and snapshot continuation fails closed when revision expires.

## 검증
- [x] BASELINE: inspected usecase filter/snapshot logic, runtime authority wiring, and focused tests before running.
- [x] GREEN: usecase suite — 7/7 PASS; includes 1,000-document page p95 3.445ms (50 samples, in-memory fake snapshot; not a release-scale receipt).
- [x] GREEN: native runtime suite — 7/7 PASS using isolated synthetic profiles.
- [x] REFACTOR: Not required; no production gap found.
- [x] DOCS: no source index update required because no source ownership or behavior changed.
- [x] REVIEW: no user data/credentials; targeted documentation/task `git diff --check` PASS.

## 결과
- 변경: no production source changes; existing authority/filter implementation matched the contract.
- 테스트: `authoritative_global_graph_tests` 7/7 PASS; `global_graph_runtime_tests` 7/7 PASS. Deleted/missing projection documents and dangling edges are removed; current documents without relation projections remain available; orphan/existing-only counts and snapshot revision-expiry behavior are covered.
- 문서: no main-document/source index synchronization needed for unchanged behavior; loop context advanced to the next Graph contract.
- 위험/다음: focused fixtures do not certify release-scale Graph performance or package identity. Next verify canonical Markdown link resolution/backlinks/unresolved projection persistence and restart behavior.
