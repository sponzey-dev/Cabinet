# 작업 011: current Graph·relation·tag/query 정합성
Status: Completed

## 목표와 범위
- [x] Graph document node 권위는 current document catalog, relation edge 권위는 current relation projection으로 분리되며 stale/deleted 문서는 재노출되지 않는다.
- [x] Global/Local Graph의 link/backlink/unresolved/orphan/existing-only 결과와 count는 같은 current snapshot/authority를 사용한다.
- [x] bounded Markdown tag parser와 safe filter/group matcher는 current source에서 결정적으로 동작하고 malformed query/tag는 fail-closed 한다.
- [x] preference/presentation 변경은 Graph topology/layout authority나 canonical count를 바꾸지 않는다.
- 제외: Graph UI 재설계·사람 GUI sign-off, MCP/remote access, AI/조직 graph, 대규모 검색 성능·새 API.

## 방법 선택
- 현재 순간: Phase 3 task010에서 current-document deletion, restart current-not-found, history/shared asset 보존이 current source에서 확인됐다. Graph contracts/tests는 넓은 범위에 분산돼 있어 freshness, query safety와 Global/Local parity를 수직으로 audit해야 한다.
- 대상 언어·실행 단위: graph/link/tag usecases, canonical Markdown parser, local/global query adapters, durable relation/current-catalog projections, desktop renderer/controller preference mapping.
- 지배적 위험: stale projection, 본문/path/ID 추정, 다른 parser/matcher 분기, visual preference가 topology를 바꾸는 것으로 count/freshness와 navigation이 어긋날 수 있다.
- 선택한 방법론·패턴: source index 및 existing contract test를 먼저 맵핑한다. missing safety/freshness assertion은 parser/usecase/adapter/runtime layer별 failing test로 최소 추가한다. Domain/UseCase는 UI/DOM/transport를 모른다.
- 검증 근거·종료 기준: create/edit/delete/restore synthetic lifecycle, restart current catalog/relation readback, Global/Local parity, bounded tag edges, malformed safe-query rejection 및 preference-only topology stability 통과.

## 검증
- [x] RED/BASELINE: current source authority, stale repair, safe parser/matcher, orphan/existing-only count and preference-to-renderer boundary were mapped. One coverage gap: a 97-character tag was placed after the parser's 64-tag cap, so its length rejection was not independently asserted.
- [x] GREEN: added a parser boundary assertion for 96 accepted/97 rejected Unicode characters and one normalized duplicate; implementation behavior was already correct.
- [x] REFACTOR: no production change; canonical parser and shared safe matcher boundaries remain unchanged.
- [x] DOCS: update `PROJECT.md` REQ-09, graph/usecase source indexes, README/ROADMAP/SCHEDULE and task state/context.
- [x] REVIEW: focused Rust/native/UI suites 121/121 PASS, including graph p95 assertion against 1,000 synthetic documents; `git diff --check` PASS.

## 결과
- 변경: strengthened `local_markdown_parser_tests.rs` to independently prove 96/97 Unicode character boundary and normalized duplicate suppression; production behavior unchanged.
- 테스트: graph usecase 29/29, graph adapter 26/26, native graph/preference runtime 18/18, desktop query/filter/tag/preference/presenter/layout suites 48/48; total 121/121 PASS. Current snapshot/stale document/orphan filters, durable relation/current catalog restart, Global/Local safe labels/tags, malformed safe-query rejection, presentation-only tag projection and layout generation invariance are covered.
- 문서: `PROJECT.md` REQ-09, `crates/cabinet-usecases/src/source.md`, `crates/cabinet-adapters/src/source.md`, `apps/desktop/src-tauri/source.md`, `apps/desktop/src/source.md`, `apps/desktop/tests/source.md`, README, ROADMAP, SCHEDULE, `.tasks/state.md`, `.tasks/context.md`.
- 위험/다음: Graph contract evidence is focused current-source synthetic coverage, not a fresh `.app`/DMG receipt or human GUI acceptance. Phase 5 task012 validates Canvas lifecycle/restart/ownership.
