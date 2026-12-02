# 작업 024: Opaque asset result consumer boundary
Status: Completed

## 목표와 범위
- [x] v2 asset search 결과가 Markdown current-read 대신 explicit local asset presenter/open route로만 소비되게 하는 typed boundary를 만든다.
- [x] document/asset handle kind routing, asset-as-Markdown-read rejection, opaque value preservation을 focused test로 고정한다.
- 제외: public asset read endpoint, network listener, asset binary/content exposure.

## 방법 선택
- 현재 순간: selected FTS5 returns kind-aware opaque asset results, but the current knowledge-read flow is document Markdown-only and has no selected-engine asset consumer route.
- 대상 언어·실행 단위: Rust adapter/platform consumer mapping and contract tests.
- 지배적 위험: asset result handle을 document resource로 오해해 Markdown read를 시도하거나 raw asset identity/locator를 노출하는 것.
- 선택한 방법론·패턴: TDD, typed source-kind router, existing asset metadata/open presenter ports, opaque boundary preservation.
- 검증 근거·종료 기준: result source kind determines only an allowed local action; asset results never reach Markdown current-read and no raw handle payload is exposed.

## 검증
- [x] RED: opaque hash-only FTS5 asset result had no safe local resolution path and no typed read/action router.
- [x] GREEN: FTS5 persists opaque resource-to-source mapping; typed router sends assets only to local asset metadata action and rejects document Markdown extraction.
- [x] REFACTOR: deterministic kind-aware handles are shared by search and resource map; no raw source ID crosses action boundary.
- [x] DOCS: `crates/cabinet-platform/src/source.md` records resource-map and result-action boundaries.
- [x] REVIEW: resolver/action tests plus FTS5 document worker/MVP/startup-repair regressions and diff check pass.

## 결과
- 변경: durable FTS5 opaque resource map, local asset resolver, and typed document-vs-asset action router with explicit Markdown rejection.
- 테스트: `cargo test --locked --offline -p cabinet-platform --test fts5_search_index_tests --test knowledge_result_action_tests --test fts5_document_projection_runtime_tests --test mvp_end_to_end_smoke --test startup_repair_smoke` -> PASS (19).
- 문서: `crates/cabinet-platform/src/source.md` updated.
- 위험/다음: production desktop command composition must consume typed actions; external read remains document-only by design.
