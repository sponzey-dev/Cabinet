# 작업 022: Canvas target safety와 Graph relation ownership
Status: Completed

## 목표와 범위
- [x] Missing/deleted document and asset targets display safe non-sensitive labels and cannot navigate to/resurrect absent data.
- [x] Canvas relation projection includes only eligible document/asset targets; text-only relations are excluded, removal/archive clears derived edges idempotently.
- [x] Target documents/assets and their source data remain owned by their existing stores; Canvas edge/node removal never deletes them.
- [x] Safe target/relation state remains correct across native restart and presentation interaction.
- 제외: full geometry/viewport durability, package/GUI acceptance.

## 방법 선택
- 현재 순간: source indexes assign safe batch target labels to `canvas_target_presentation`, derived Graph handoff to `canvas_graph_projection`, durable edge projection to `durable_canvas_graph_projection`, and click/navigation rules to `node_viewer_interaction_policy`.
- 대상 언어·실행 단위: Rust usecase + adapter + native runtime, plus pure TypeScript node interaction policy; temporary synthetic Canvas/doc/asset records only.
- 지배적 위험: stale/deleted target labels may leak identity or allow invalid navigation; deleting a Canvas relation may cascade into document/asset owner data.
- 선택한 방법론·패턴: inspect target lookup and graph projection ownership, run existing synthetic no-write/restart/missing-target tests and UI policy tests, patch only a reproduced violation.
- 검증 근거·종료 기준: missing targets are safe/non-navigable, eligible Canvas relations are reflected/removed from Local and Global Graph, restart does not resurrect stale edges, and backing documents/assets remain untouched.

## 검증
- [x] BASELINE: inspected target presentation, Graph projection, durable edge store, native runtime and node-interaction source indexes/tests.
- [x] GREEN: Canvas target presentation usecase — 1/1 PASS.
- [x] GREEN: Canvas Graph projection usecase — 4/4 PASS.
- [x] GREEN: durable Canvas Graph relation adapter — 2/2 PASS, including remove/restart and stale-reference behavior.
- [x] GREEN: native Canvas runtime — 10/10 PASS, including deleted-target readback and relation removal/archive.
- [x] GREEN: node interaction/navigation policy — Node 5/5 PASS.
- [x] REFACTOR: no product code change; existing ownership separation passed.
- [x] DOCS: no source index update needed.
- [x] REVIEW: isolated synthetic data only; targeted `git diff --check` PASS.

## 결과
- 변경: no product source changes; safe missing-target and Graph ownership contracts already pass.
- 테스트: usecase target presentation 1/1 + Graph projection 4/4, adapter relation store 2/2, native runtime 10/10, Node interaction policy 5/5 (22/22 total).
- 문서: existing source indexes accurately describe the tested boundaries.
- 위험/다음: viewport projection has a focused performance assertion but complete geometry/viewport/catalog-selection restart evidence still needs direct confirmation.
