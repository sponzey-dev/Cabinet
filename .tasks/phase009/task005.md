# 작업 005: P1 embedded engine 결정
Status: Completed

## 목표와 범위

- [x] task003·004의 동일 fingerprint hard-gate evidence를 scorecard로 대조해 P1 embedded engine 하나를 결정한다.
- [x] 결정 근거와 deferred 후보를 plan-consistent benchmark record로 남기고 다음 projection adapter phase의 입력을 확정한다.
- 제외: production composition, public DTO, durable projection 또는 release scope 변경.

## 방법 선택

- 현재 순간: 두 후보는 correctness/lifecycle/latency hard gate를 통과했다. release shared 100k에서 FTS5는 `14` dependency packages·`79,364,096` peak bytes·max p95 `10/3ms`, Tantivy는 `103`·`150,110,208`·`11/142ms`였다.
- 대상 언어·실행 단위: P1 candidate decision record와 benchmark-only platform scorecard.
- 지배적 위험: one-run timing 또는 raw engine score로 선택하거나 shared offline evidence를 현재 release로 오표시하는 것.
- 선택한 방법론·패턴: evidence review, pure comparison rule 및 fail-closed decision record.
- 검증 근거·종료 기준: 같은 corpus fingerprint, complete required scenarios, hard gates, package/peak/build values와 macOS release compatibility가 있는 후보만 비교하고, 선택·보류 사유가 typed output과 docs에 일치한다.

## 검증

- [x] RED: fingerprint/gate/required value가 빠진 scorecard 및 resource evidence 없는 decision input 거부 테스트.
- [x] GREEN: scorecard comparison이 FTS5를 selected, Tantivy를 deferred로 반환하는 outcome test.
- [x] REFACTOR: resource-first comparison과 macOS runtime tie rank를 하나의 pure helper로 유지.
- [x] DOCS: source index·task/state와 다음 phase input 동기화.
- [x] REVIEW: production switch, shared release claim, raw content/path/ID output이 없음을 확인.

## 결과

- 변경: complete scorecard의 fingerprint가 같고 engine이 다르며 package/peak evidence가 nonzero일 때만 `decide_candidate`가 package footprint → peak memory → max search p95 → max freshness p95 → macOS runtime simplicity 순으로 비교한다. FTS5를 selected, Tantivy를 deferred로 유지한다.
- 테스트: `decision_prefers_the_lower_footprint_candidate_after_both_scorecards_pass` PASS; scorecard fingerprint/hard-gate tests PASS.
- 문서: `crates/cabinet-platform/src/source.md`, `.tasks/state.md` 동기화.
- 위험/다음: 선택은 benchmark-only다. task006에서 FTS5 projection adapter를 port 뒤에 구현하고 production composition은 phase 계약이 충족된 뒤에만 전환한다.
