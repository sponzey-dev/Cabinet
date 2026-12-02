# 작업 018: Actual candidate scorecard decision
Status: Completed

## 목표와 범위
- [x] local-10k actual isolated resource evidence와 selected FTS5 license hard-gate evidence를 scorecard에 결합한다.
- [x] fingerprint-matched measured resource evidence만 사용해 deterministic FTS5 decision을 기록한다.
- 제외: selected engine production composition, public DTO 변경.

## 방법 선택
- 현재 순간: release latency aggregates와 pure scorecard exist, but decision test uses fixture constants rather than measured child resource output.
- 대상 언어·실행 단위: development-only Rust candidate decision assembly and focused tests.
- 지배적 위험: test constants, mismatched corpus, or incomplete gates causing premature selection.
- 선택한 방법론·패턴: TDD, fail-closed typed resource evidence, deterministic decision policy.
- 검증 근거·종료 기준: measured local candidate resource outputs and complete same-fingerprint scorecards select one engine.

## 검증
- [x] RED: prior resource parser mismatch rejection is reused by actual-fingerprint decision fixture.
- [x] GREEN: actual local release resource output (FTS5 14/14.6MB, Tantivy 103/62.8MB) selects FTS5.
- [x] REFACTOR: fingerprint-parametrized complete evidence fixture avoids synthetic fingerprint substitution.
- [x] DOCS: task/state synchronization.
- [x] REVIEW: no raw content/query/path/ID, no production composition.

## 결과
- 변경: actual measured local resource evidence scorecard decision fixture.
- 테스트: measured resource scorecard decision 1 PASS.
- 문서: task/state synchronized; policy is user-approved.
- 위험/다음: FTS5 selected for the next production-composition task; Tantivy remains deferred candidate.
