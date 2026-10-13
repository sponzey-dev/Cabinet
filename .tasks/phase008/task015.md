# 작업 015: Local P0 Benchmark Evidence Adapter
Status: Completed

## 목표와 범위
- [x] local-10k phase012 benchmark output을 P0 evidence value/scenario validator에 입력 가능한 structured, non-release-overclaim adapter contract로 정의한다.
- [x] malformed/missing measurement, unsupported query path, shared/deferred output의 current-release assertion을 fail-closed로 검증한다.
- 제외: shared 100k execution, P1 engine comparison, CI performance gate와 production release certification.

## 방법 선택
- 현재 순간: local benchmark는 descriptor-driven fixture로 실행 가능하지만 stdout measurement를 task010/011 evidence aggregate에 연결하는 boundary가 없다.
- 대상 언어·실행 단위: Rust, cabinet-platform adapter/parser plus focused test.
- 지배적 위험: human-readable benchmark output이 SLO/freshness/fixture fingerprint 근거 없이 release certification으로 오인되는 것.
- 선택한 방법론·패턴: TDD, explicit structured measurement mapper + fail-closed result classification.
- 검증 근거·종료 기준: malformed result, full-scan label, missing scenario and deferred scope are rejected by tests.

## 검증
- [x] RED: structured benchmark evidence mapper API 부재를 확인했다.
- [x] GREEN: minimum mapper and focused tests passed.
- [x] REFACTOR: benchmark process I/O와 pure P0 evidence policy를 분리했다.
- [x] DOCS: platform/core source index and declaration docs를 동기화했다.
- [x] REVIEW: no query/body/path logging, scope and certification claims를 확인했다.

## 결과
- 변경: typed local benchmark measurement-to-evidence adapter를 추가했다.
- 테스트: focused 2, `cargo test -p cabinet-platform --locked --offline` PASS; `git diff --check` PASS.
- 문서: platform source index 및 declaration comments 동기화 완료.
- 위험/다음: actual benchmark execution은 결과를 typed measurement로 제공해야 하며 shared execution은 deferred다.
