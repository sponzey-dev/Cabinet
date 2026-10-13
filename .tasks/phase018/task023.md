# 작업 023: Canvas geometry·viewport durable restart
Status: Completed

## 목표와 범위
- [x] Canvas node/edge/geometry/viewport state survives adapter reconstruction with the same Canvas revision and valid bounds.
- [x] Last-canvas selection survives restart, stays workspace-scoped and never selects archived/missing entries.
- [x] Native runtime readback after restart agrees with persisted DTO and viewport projection; viewport updates remain bounded/debounced.
- [x] Viewport presentation handles 2,000 nodes/4,000 edges within the focused 300ms synthetic budget.
- 제외: app/DMG receipt, human GUI, release-scale performance certification.

## 방법 선택
- 현재 순간: source indexes map revisioned Canvas persistence to `durable_canvas_repository`, viewport to the durable viewport projection, native catalog selection to `canvas_catalog_runtime`, and display projection/debounce to TypeScript canvas adapters.
- 대상 언어·실행 단위: Rust durable repository/catalog/runtime integration and pure TypeScript viewport/catalog tests using temporary synthetic profiles.
- 지배적 위험: UI draft/selection or viewport may diverge from durable revision after restart; unbounded viewport work may stall the route.
- 선택한 방법론·패턴: inspect exact adapter and runtime readbacks, run restart tests plus bounded projection/debounce suites, patch only demonstrated mismatch.
- 검증 근거·종료 기준: persisted geometry, targets, relations, viewport and last selection read back consistently; stale/corrupt viewport remains explicit; only latest bounded viewport draft dispatches.

## 검증
- [x] BASELINE: inspected durable repository, Canvas catalog selection, native readback and viewport projection/debounce source indexes/tests.
- [x] GREEN: durable Canvas repository roundtrip — 8/8 PASS.
- [x] GREEN: native Canvas catalog selection — 2/2 PASS.
- [x] GREEN: native Canvas runtime readback — 10/10 PASS.
- [x] GREEN: viewport projection/debounce/catalog controller/render — Node 10/10 PASS; 2,000 nodes/4,000 edges, 200 samples, p95 0.145ms on this host (synthetic; not release-scale).
- [x] REFACTOR: no product code change; no durable mismatch found.
- [x] DOCS: source indexes were accurate; Phase 6 summary prepared at phase close.
- [x] REVIEW: isolated synthetic fixtures only; targeted `git diff --check` PASS; scale result not used as a package/release claim.

## 결과
- 변경: no production source changes; current revision, geometry, viewport and selection roundtrip contracts passed.
- 테스트: adapter 8/8, native catalog 2/2, native runtime 10/10, desktop viewport/catalog 10/10 (30/30 total).
- 문서: Phase 6 evidence ready to synchronize in the plan and major status documents; no new package receipt.
- 위험/다음: 2k/4k p95 is a synthetic current-host projection measurement only. Next Phase 7 current-only search and existing opt-in local REST; API additions remain excluded.
