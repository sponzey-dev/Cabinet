# 작업 044: P1 actual two-engine candidate decision assembly
Status: Blocked

## 목표와 범위
- [ ] current same-fingerprint FTS5/Tantivy runner evidence and isolated process resource evidence를 scorecard decision input으로 함께 조립한다.
- [ ] literal fixture metrics가 아닌 actual measured values로 local candidate selection integration을 검증한다.
- 제외: production engine 전환, package release claim, shared server/listener 구현.

## 방법 선택
- 현재 순간: candidate runner and scorecard units exist, but `P1CandidateHardGates::all_passed()` is caller-supplied rather than derived from current execution. Project license metadata is also explicitly unresolved, so an actual decision must fail its license gate.
- 대상 언어·실행 단위: feature-gated platform candidate integration test and existing probe/evidence/scorecard ports.
- 지배적 위험: hard-gate constants or historical resource numbers silently select an engine instead of current measured same-fingerprint inputs.
- 선택한 방법론·패턴: RED rejects an actual runner/resource fingerprint mismatch; GREEN constructs both scorecards only from current fixture/probe output and invokes the pure decision rule.
- 검증 근거·종료 기준: owner-approved project license plus derived hard-gate contract are required before local 10k actual FTS5/Tantivy inputs may produce a decision without raw content/identity output.

## 검증
- [x] RED: source audit shows `all_passed()` can bypass un-derived hard-gate facts; it cannot be used as actual selection evidence.
- [ ] GREEN: blocked until project license is owner-selected/aligned and hard gates are derived from current runner/probe contracts.
- [ ] REFACTOR: Pending with GREEN.
- [x] DOCS: task/state records the fail-closed blocker; no public license claim changed.
- [x] REVIEW: no selection, package or release compliance claim is made.

## 결과
- 변경: no product code; evidence assembly correctly remains incomplete.
- 테스트: source audit only; prior long two-engine command has no retained final transcript and is not accepted as PASS.
- 문서: task/state updated.
- 위험/다음: blocked by required copyright-owner license decision and by absent derived-hard-gate contract. Continue independently with safe query-contract coverage.
