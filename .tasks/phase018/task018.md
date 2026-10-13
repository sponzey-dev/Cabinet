# 작업 018: Graph safe query와 presentation-only 태그
Status: Completed

## 목표와 범위
- [x] Visual filter and grouping share one pure safe-query parser/matcher and match only safe labels/kinds/breadcrumbs/canonical tags, never identity/path/body.
- [x] `tag:<tag>` matches the exact tag and descendants only; malformed queries fail closed.
- [x] Tag-node preference defaults off; opt-in adds deduplicated non-navigable presentation nodes/edges without changing canonical Graph counts/candidate counts.
- [x] Display and force preferences affect appearance/layout parameters without unintended topology or layout-generation changes.
- 제외: core graph authority, relation projection and parser bounds (verified in task015–017), package/GUI acceptance.

## 방법 선택
- 현재 순간: source indexes map safe query, visual filter, groups, tag-node projection and visual preferences to desktop presentation modules/tests; the same `topology_safe_query.ts` function is imported by filter and group policies.
- 대상 언어·실행 단위: pure TypeScript query, presentation model and preference tests; synthetic graph nodes only.
- 지배적 위험: a malformed query or identity could select data, or a display preference could mutate canonical topology/rebuild layout; tags might accidentally become navigable.
- 선택한 방법론·패턴: inspect shared parser/matcher and topology-generation behavior, run focused safe filter/group/tag-node/preference suites and Global Graph transport validation; change only a demonstrated contract gap.
- 검증 근거·종료 기준: parser/matcher parity, exact/nested tag matching and fail-closed behavior, opt-in/tag default contract, non-navigation, source counts unchanged, and presentation stability are covered.

## 검증
- [x] BASELINE: inspected source indexes, shared parser imports and current preference defaults/wiring.
- [x] GREEN: focused visual filter/group/tag-node/renderer/preference/transport suite — Node 44/44 PASS.
- [x] GREEN: persisted graph preference runtime — Rust 6/6 PASS; tag nodes default inactive, and legacy preferences migrate with the same safe default.
- [x] REFACTOR: Not required; no runtime contract defect found.
- [x] DOCS: corrected stale usecase source index path (`local_knowledge_graph.rs` → `graph.rs`) discovered during source verification.
- [x] REVIEW: synthetic/pure fixtures only; targeted `git diff --check` PASS.

## 결과
- 변경: no product source changes; one stale navigation path in `crates/cabinet-usecases/src/source.md` corrected.
- 테스트: Node visual filter/group/tag-node/preferences/orchestrator/wiring/transport 44/44; Rust persisted preference runtime 6/6 (50/50 total).
- 문서: corrected Local Graph source index entry; no behavioral claim changed.
- 위험/다음: pure UI presentation tests do not by themselves prove Local/Global native Graph data parity. Add a direct same-fixture runtime comparison, then close Phase 5 if all Graph contracts have evidence.
