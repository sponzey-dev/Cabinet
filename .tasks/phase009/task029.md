# 작업 029: FTS5 v2 search-to-read consistency
Status: Completed

## 목표와 범위
- [x] selected FTS5 v2 document search resource가 desktop current-read command에서 같은 current document를 연다.
- [x] legacy local search adapter에 의존하지 않는 search-to-read regression을 고정한다.
- 제외: asset binary preview, network listener, shared deployment.

## 방법 선택
- 현재 순간: v2 search uses FTS5 opaque resources, while current-read construction still uses the old local search adapter.
- 대상 언어·실행 단위: Rust desktop v2 knowledge access composition and focused command regression.
- 지배적 위험: search result resource가 read boundary에서 not-found가 되어 사용자에게 열리지 않는 것.
- 선택한 방법론·패턴: TDD, resource resolver port adapter, selected FTS5 composition.
- 검증 근거·종료 기준: an FTS5 v2 search resource reads the matching current Markdown through the desktop boundary.

## 검증
- [x] RED: FTS5 search resources were passed to legacy current-read and related resolvers.
- [x] GREEN: selected document resource resolver, current-read, and related-result regression pass.
- [x] REFACTOR: current-read and relation adapters remain separate from asset metadata actions.
- [x] DOCS: platform and desktop source indexes synchronized.
- [x] REVIEW: canonical current Markdown, relation projection, and opaque public values use selected FTS5 resolution.

## 결과
- 변경: selected FTS5 knowledge read/related adapters and desktop composition.
- 테스트: `cargo test --locked --offline -p cabinet-desktop-shell --test v2_knowledge_search_runtime_tests` -> PASS (2)
- 문서: `crates/cabinet-platform/src/source.md`, `apps/desktop/src-tauri/src/source.md` synchronized.
- 위험/다음: external MCP/API search adapter status needs evidence review.
