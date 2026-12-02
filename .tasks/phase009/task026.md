# 작업 026: Desktop selected FTS5 search cutover
Status: Completed

## 목표와 범위
- [x] macOS Tauri desktop runtime의 document/asset search instances를 selected durable FTS5 projection으로 전환한다.
- [x] desktop search command가 current FTS5 projection을 읽고 legacy `LocalSearchIndex`에 의존하지 않는 것을 focused test로 고정한다.
- 제외: network listener, shared deployment, permission UI redesign.

## 방법 선택
- 현재 순간: platform/release composition은 FTS5를 사용하지만 actual `apps/desktop/src-tauri` runtime still owns a legacy `self.search_index` instance.
- 대상 언어·실행 단위: Rust Tauri desktop composition and focused desktop command tests.
- 지배적 위험: UI path가 legacy in-memory index를 계속 읽거나 durable projection worker와 다른 index instance를 사용하는 것.
- 선택한 방법론·패턴: TDD, composition-root substitution, existing selected worker/action boundaries.
- 검증 근거·종료 기준: desktop command searches document and asset data through file-backed FTS5 after current projection work, with no legacy search index construction on the runtime path.

## 검증
- [x] RED: FTS5-seeded document command returned no result while the runtime still read the legacy index.
- [x] GREEN: document, asset, v2 knowledge and document-projection regressions read `search-projection.sqlite`.
- [x] REFACTOR: runtime-owned mutex protects the non-Sync SQLite connection without changing usecase contracts.
- [x] DOCS: `apps/desktop/src-tauri/src/source.md` records the shared selected projection boundary.
- [x] REVIEW: focused tests pass; public values remain safe and document projection no longer constructs the legacy index.

## 결과
- 변경: Tauri document/asset/v2 search and document projection now share durable FTS5 composition.
- 테스트: `cargo test --locked --offline -p cabinet-desktop-shell --test projection_runtime_tests --test v2_knowledge_search_runtime_tests --test document_search_runtime_tests --test document_assets_runtime_tests` -> PASS (14)
- 문서: `apps/desktop/src-tauri/src/source.md` synchronized.
- 위험/다음: asset search's durable work queue still needs desktop worker composition so imported metadata reaches FTS5 without test seeding.
