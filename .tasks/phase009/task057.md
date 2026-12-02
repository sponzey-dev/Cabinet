# 작업 057: P1 actual candidate hard-gate derivation
Status: Completed

## 목표와 범위
- [x] current P1 candidate runner/probe output에서 completeness, fingerprint and resource hard gate를 derived decision input으로 만드는 계약을 TDD로 확정한다.
- 제외: copyright-owner license decision, final engine selection, production dependency removal.

## 방법 선택
- 현재 순간: candidate scorecard can compare supplied evidence, but tests do not bind current actual runner/probe output to hard-gate derivation.
- 대상 언어·실행 단위: platform candidate evidence/scorecard contracts and focused tests.
- 지배적 위험: caller-supplied booleans or different corpus fingerprints make provisional FTS5 look selected.
- 선택한 방법론·패턴: pure derived gate assembler; same candidate/fingerprint/boundary outputs only, fail closed on missing/mismatched evidence.
- 검증 근거·종료 기준: FTS5/Tantivy actual evidence inputs derive gates; incomplete, mismatched or missing process resource evidence rejects decision.

## 검증
- [x] RED: scorecard accepted caller-supplied `all_passed` gates even when runner/probe outputs were not assembled.
- [x] GREEN: pure derivation validates same engine, corpus fingerprint, indexed record count, all required scenario outputs, measured SLO evidence, lifecycle flags and process resources before constructing hard gates.
- [x] REFACTOR: measurement runner and scorecard decision remain separate; resource evidence gained read-only typed accessors only.
- [x] DOCS: platform source index updated.
- [x] REVIEW: license/Rust compatibility remains an explicit caller input; no final selection or distribution claim added.

## 결과
- 변경: actual candidate evidence-to-hard-gate derivation contract plus FTS5 actual-runner/probe integration test.
- 테스트: `cargo test --locked --offline -p cabinet-platform --features p1-candidates --test p1_candidate_scorecard_tests actual_runner_and_process_evidence_derive_hard_gates_for_one_candidate` -> PASS (1); targeted runner evidence test -> PASS (1).
- 위험/다음: task058 should execute the same derivation against both candidates with current isolated process resource probes and record a fail-closed comparison input; owner license decision remains required for final scorecard/selection.
