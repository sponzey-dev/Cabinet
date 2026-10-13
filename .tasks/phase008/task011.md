# 작업 011: Search Evidence Scenario Validator
Status: Completed

## 목표와 범위
- [x] P0 evidence에 한글·영문·짧은 query, permission density, zero-result, incremental update와 corruption recovery scenario coverage를 요구하는 validator를 정의한다.
- [x] sample 누락, fingerprint 불일치와 simulated evidence의 release 사용을 fail-closed로 검증한다.
- 제외: 실제 10k/100k fixture 생성·실행, benchmark runner, search engine 구현과 P1 선택.

## 방법 선택
- 현재 순간: task010이 fixture/SLO/freshness와 release eligibility를 고정했지만 required scenario coverage와 immutable corpus fingerprint 검증은 없다.
- 대상 언어·실행 단위: Rust, cabinet-core pure evidence validator/value와 unit test.
- 지배적 위험: 대표성이 없는 benchmark 또는 fingerprint가 다른 corpus 결과가 engine 선택/릴리스 evidence로 오인되는 것.
- 선택한 방법론·패턴: TDD, required scenario set + validated immutable evidence aggregate.
- 검증 근거·종료 기준: missing scenario, invalid fingerprint와 non-measured release assertion이 deterministic failure로 증명된다.

## 검증
- [x] RED: nonexistent validator API import failure를 확인했다.
- [x] GREEN: minimal validator와 focused tests를 통과시켰다.
- [x] REFACTOR: task010 evidence value의 SLO/eligibility를 그대로 조합했다.
- [x] DOCS: core source index와 declaration documentation을 동기화했다.
- [x] REVIEW: no corpus body/query logging, pure core 경계와 deferred shared scope를 확인했다.

## 결과
- 변경: required scenario, opaque corpus fingerprint와 complete evidence aggregate를 추가했다.
- 테스트: focused 7, `cargo test -p cabinet-core --locked --offline` PASS; `git diff --check` PASS.
- 문서: core source index 및 declaration comments 동기화 완료.
- 위험/다음: 실제 10k/100k deterministic fixture와 runner가 후속 범위다.
