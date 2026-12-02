# 작업 017: Release candidate evidence collection
Status: Completed

## 목표와 범위

- [x] release-mode probe가 fingerprint·boundary·12-scenario aggregate를 안전하게 낼 수 있게 한다.
- [x] FTS5/Tantivy local-10k와 shared-100k 두 후보의 complete measured latency aggregate를 수집했다.
- [x] aggregate preflight와 complete per-scenario evidence를 scorecard input으로 함께 조립하는 contract를 고정했다.
- 제외: engine selection, production composition, public DTO 변경.

## 방법 선택

- 현재 순간: resource evidence handoff는 strict parser로 완성됐지만 actual release latency output은 scorecard input으로 조립되지 않았다.
- 대상 언어·실행 단위: Rust development-only release probe and platform evidence mapper tests.
- 지배적 위험: debug timing, incomplete scenarios, shared scope 또는 unverified stdout을 selection evidence로 쓰는 것.
- 선택한 방법론·패턴: TDD, isolated process, typed aggregate parser, fail-closed scorecard assembly.
- 검증 근거·종료 기준: release probe output rejects malformed/incomplete data and records all 12 scenarios with matching fingerprint.

## 검증

- [x] RED: missing scenario and invalid boundary rejection; sub-millisecond p95 `0ms` is accepted as a valid measured value.
- [x] GREEN: typed release latency aggregate/output mapping.
- [x] REFACTOR: aggregate preflight is explicitly not scorecard substitution; focused parser regression passes.
- [x] DOCS: platform source index/task/state synchronization.
- [x] REVIEW: no query/content/path/ID exposure or production composition change.

## 결과
- 변경: fingerprint/boundary-bearing release latency aggregate and strict parser.
- 테스트: latency parser 3 PASS; scorecard decision 1 PASS; release aggregates: FTS5 local 0/0ms, Tantivy local 2/2ms, FTS5 shared 9/3ms, Tantivy shared 12/141ms; all count=12.
- 문서: crates/cabinet-platform/src/source.md synchronized.
- 위험/다음: candidate decision must use actual resource/hard-gate evidence rather than scorecard test constants.
