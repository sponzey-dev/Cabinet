# 작업 043: P1 candidate scorecard evidence audit
Status: Completed

## 목표와 범위
- [x] P1 plan의 FTS5/Tantivy same-fingerprint candidate decision evidence와 current source를 대조해 정확한 미달 계약을 확정한다.
- [x] selected FTS5 production composition이 incomplete candidate evidence를 대체하지 않도록 follow-up implementation priority를 정한다.
- 제외: engine 교체, benchmark 수치 추정, release/package claim, product query behavior 변경.

## 방법 선택
- 현재 순간: focused selected-FTS correctness and local/shared measurements exist, but plan's two-candidate 12-scenario scorecard is a separate hard gate.
- 대상 언어·실행 단위: candidate runner/evidence tests, plan acceptance criteria and current manifest/feature composition.
- 지배적 위험: one-engine focused performance or a passing adapter suite is incorrectly treated as a valid selection decision.
- 선택한 방법론·패턴: read-only evidence audit; classify each required scenario/metric as proven, contradicted or missing and create one next TDD task only for the highest blocking contract.
- 검증 근거·종료 기준: source/test/command mapping has no inferred pass; next task scope is concrete and preserves P1 boundary.

## 검증
- [x] RED: `decision_prefers_*` and measured-resource scorecard tests construct complete evidence and parse literal probe values; they validate scorecard logic but not a current two-engine decision run.
- [x] GREEN: current runner does execute FTS5/Tantivy local/shared fixture scenarios, and scorecard tests exercise each engine's local measured evidence; however no single current integration test binds both actual runner evidence and isolated process resources to a decision input for both corpus sizes.
- [x] REFACTOR: Not required: audit only.
- [x] DOCS: task/state only; plan claim remains valid and requires stronger evidence.
- [x] REVIEW: a combined candidate test command was launched, but the long-running shell did not retain final transcript/exit status, so it is not accepted as a PASS or selection proof.

## 결과
- 변경: no product code; current evidence gap is classified.
- 테스트: source/test audit completed; long candidate command outcome is unverified because final transcript was unavailable.
- 문서: task/state only; no release, selection or package status changed.
- 위험/다음: highest P1 evidence gap is a same-fingerprint integration assembly that binds actual FTS5/Tantivy runner evidence plus isolated resources before a scorecard decision; implement it next.
