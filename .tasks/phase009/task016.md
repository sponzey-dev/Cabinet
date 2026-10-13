# 작업 016: Candidate scorecard evidence handoff
Status: Completed

## 목표와 범위

- [x] isolated child-process resource probe의 package footprint·peak memory가 scorecard input으로 안전하게 연결된다.
- [x] 같은 corpus fingerprint의 complete measured latency evidence만 scorecard가 수용하는 integration contract를 고정했다.
- 제외: engine 선택, production dependency/composition 변경.

## 방법 선택

- 현재 순간: runner metric은 검증됐고 child-process probe와 pure scorecard가 존재하지만 end-to-end evidence assembly 여부는 미확인이다.
- 대상 언어·실행 단위: Rust platform probe/scorecard integration tests.
- 지배적 위험: stdout aggregate를 검증 없이 scorecard에 넣거나 corpus/engine evidence를 혼합하는 것.
- 선택한 방법론·패턴: TDD, isolated-process parsing boundary, fail-closed scorecard contract.
- 검증 근거·종료 기준: malformed/mismatched probe data rejection 및 two candidate complete-scorecard acceptance tests.

## 검증

- [x] RED: malformed, duplicate, missing and zero probe fields plus engine mismatch rejection tests.
- [x] GREEN: strict typed process resource evidence parser and matching scorecard conversion.
- [x] REFACTOR: focused parser, child-process and scorecard regression.
- [x] DOCS: platform source index/task/state synchronization.
- [x] REVIEW: aggregate fields only; production composition unchanged.

## 결과
- 변경: fingerprint-bound child-process resource output and strict parser-to-scorecard boundary.
- 테스트: parser 2, matching scorecard 1, child process 1 PASS.
- 문서: crates/cabinet-platform/src/source.md synchronized.
- 위험/다음: actual release latency evidence collection remains needed before engine selection.
