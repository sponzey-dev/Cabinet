# 작업 016: canonical Markdown 링크와 projection lifecycle
Status: Completed

## 목표와 범위
- [x] Current Markdown wikilinks and relative document links resolve only through the workspace current-document link catalog.
- [x] Resolved links create backlinks; unresolved targets remain bounded unresolved references; Graph projections contain the matching relation kinds.
- [x] Stale source-version work cannot overwrite/delete a newer projection; durable link catalog resolves and removes entries correctly after restart.
- 제외: Graph tag parsing/query/presentation, UI redesign, package/GUI acceptance.

## 방법 선택
- 현재 순간: `crates/cabinet-usecases/src/source.md` assigns link parsing/projection to `resolved_link_graph_writer.rs` and deletion/change lifecycle to `document_link_catalog_projection.rs`; `crates/cabinet-adapters/src/source.md` assigns durable resolution and restart storage to `durable_document_link_catalog.rs` and `durable_local_link_index.rs`.
- 대상 언어·실행 단위: Rust usecase writer, current document link catalog adapter, synthetic durable restart fixtures.
- 지배적 위험: an outdated path/title mapping or projection work item may resurrect stale links/backlinks, while unresolved links or relative paths may be lost.
- 선택한 방법론·패턴: inspect source and existing contract tests; run the focused parser-independent writer/catalog/projection suites; change source only for a reproducible missing case.
- 검증 근거·종료 기준: resolver exact/slug/path/relative behavior and ambiguity are deterministic, link writer emits resolved/unresolved projections only for current version, catalog rename/delete survives restart.

## 검증
- [x] BASELINE: inspected indexed usecase/adapter boundaries and their resolver/writer/delete/restart contracts.
- [x] GREEN: resolved link writer suite — 4/4 PASS.
- [x] GREEN: document link catalog projection lifecycle — 2/2 PASS.
- [x] GREEN: durable link catalog resolver/restart — 5/5 PASS.
- [x] REFACTOR: Not required; no production gap found.
- [x] DOCS: no source index update required because no ownership or behavior changed.
- [x] REVIEW: isolated synthetic data only; targeted documentation/task `git diff --check` PASS.

## 결과
- 변경: no production source changes; existing canonical resolver, link writer, and durable current link catalog contracts pass.
- 테스트: writer 4/4, catalog projection lifecycle 2/2, durable catalog resolve/restart 5/5 (11/11 total).
- 문서: no main or source index change needed; no source behavior changed.
- 위험/다음: link fixtures do not certify release-scale Graph operation. Next verify the same bounded parser-derived tags are exposed by Local and Global current-source Graph outputs.
