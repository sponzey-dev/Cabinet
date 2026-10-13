# 작업 069: P1 actual engine decision evidence
Status: Completed

## 목표와 범위
- [x] FTS5/Tantivy가 같은 local-10k와 shared-100k fingerprint에서 measured runner/probe evidence를 생성한다.
- [x] approved dual-license compatibility record를 포함한 typed input으로 final decision을 재현 가능하게 기록한다.
- 제외: production dependency 제거, server/listener, user document benchmark.

## 방법 선택
- 현재 순간: same-fingerprint runner and typed process evidence contracts exist, but final selection has no retained actual two-candidate decision record.
- 대상 언어·실행 단위: development-only platform candidate runner/probe and scorecard integration boundary.
- 지배적 위험: synthetic literals, mismatched fingerprints, or a local-only result are mistaken for final selection evidence.
- 선택한 방법론·패턴: run isolated aggregate probes for both fixed candidates; use typed compatibility records and fail closed on missing corpus/boundary evidence.
- 검증 근거·종료 기준: both candidates produce complete matching 10k/100k evidence, and the pure decision rule selects one without exposing query/content/path/identity.

## 검증
- [x] RED: no retained actual two-candidate final decision record existed.
- [x] GREEN: same-fingerprint release probes passed all 12-scenario latency gates; FTS5 won the resource-first comparison.
- [x] REFACTOR: Tantivy remains benchmark-only and FTS5 remains the production default feature.
- [x] DOCS: plan, schedule and dependency table record the selected/deferred result.
- [x] REVIEW: probes retained only aggregate fingerprint/count/latency/resource data.

## 결과
- 변경: FTS5 selected; Tantivy deferred from production runtime.
- 테스트: release resource and latency probes PASS for both candidates at local-10k and shared-100k.
- 문서: `.tasks/plan.md`, `SCHEDULE.md`, `README.md` synchronized.
- 위험/다음: selected-engine composition and current-fingerprint recovery/package evidence remain.
