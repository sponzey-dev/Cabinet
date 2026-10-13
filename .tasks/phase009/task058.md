# 작업 058: P1 both-candidate derived comparison input
Status: Completed

## 목표와 범위
- [x] FTS5/Tantivy의 same-fingerprint runner output과 isolated process resource aggregate를 각각 derived hard gate/decision input으로 연결하는 integration contract를 TDD로 확정한다.
- 제외: owner license decision, final engine selection, dependency removal.

## 방법 선택
- 현재 순간: one-candidate actual derivation exists; final decision still uses literals in some test paths.
- 대상 언어·실행 단위: candidate probe/scorecard integration tests.
- 지배적 위험: one candidate uses a different probe fingerprint or resource aggregate yet enters comparison.
- 선택한 방법론·패턴: build each scorecard only from derived gates and matching probe; compare only typed decision inputs.
- 검증 근거·종료 기준: two current candidates with same fixture/probe fingerprint produce comparison inputs; mismatched process evidence rejects before decision.

## 검증
- [x] RED: existing decision test could use complete evidence and hard-gate literals without any runner output.
- [x] GREEN: `derive_decision_input` derives a scorecard and typed resource decision input only after same-fingerprint runner/probe hard gates pass.
- [x] REFACTOR: decision rule remains untouched; helper only assembles validated benchmark input.
- [x] DOCS: platform source index updated.
- [x] REVIEW: full FTS5/Tantivy local 10k actual runner test uses explicit compatibility=true test input only; it does not make a license decision or mutate production selection.

## 결과
- 변경: both-candidate derived decision-input contract and actual local candidate integration test.
- 테스트: `cargo test --locked --offline -p cabinet-platform --features p1-candidates --test p1_candidate_scorecard_tests both_actual_candidates_only_enter_decision_with_same_fingerprint_derived_inputs` -> PASS (1, 80.99s); targeted `git diff --check` -> PASS.
- 위험/다음: task059 should replace the test-only compatibility literal with a durable owner-approved license compatibility record; without that record final engine selection remains blocked.
