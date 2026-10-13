# 작업 010: P0 Search Evidence Schema
Status: Completed

## 목표와 범위
- [x] local 10k와 shared 100k corpus, p95와 commit-to-search freshness를 표현하는 fail-closed core evidence value를 정의한다.
- [x] simulated/shared-deferred 결과가 release-certified evidence로 승격되지 못하게 한다.
- 제외: 실제 search engine, 100k corpus 실행, production benchmark와 P1 engine 선택.

## 방법 선택
- 현재 순간: 기존 `cabinet-core::performance`는 10k large fixture와 p95 sample은 있으나 shared 100k, freshness, measurement validity/release eligibility를 계약으로 표현하지 않는다.
- 대상 언어·실행 단위: Rust, cabinet-core pure performance/evidence value와 단위 테스트.
- 지배적 위험: simulated 또는 deferred shared 결과가 현행 macOS release evidence로 오인되거나, full-scan/stale 측정이 통과하는 것.
- 선택한 방법론·패턴: TDD, immutable evidence DTO + explicit validity/eligibility policy.
- 검증 근거·종료 기준: invalid sample, wrong corpus, stale/freshness budget, simulation/deferred eligibility가 fail-closed test로 증명된다.

## 검증
- [x] RED: nonexistent P0 evidence API import failure를 확인했다.
- [x] GREEN: 최소 value와 focused tests를 통과시켰다.
- [x] REFACTOR: 기존 generic performance report와 별도 P0 evidence value를 유지했다.
- [x] DOCS: cabinet-core source index와 public declaration 문서를 동기화했다.
- [x] REVIEW: pure core boundary, release scope, log privacy와 full-scan evidence 제외를 확인했다.

## 결과
- 변경: P0 fixture/SLO/freshness/release-eligibility core policy를 추가했다.
- 테스트: focused 5, `cargo test -p cabinet-core --locked --offline` PASS; `git diff --check` PASS.
- 문서: cabinet-core source index와 declaration comments 동기화 완료.
- 위험/다음: 실제 fixture runner와 evidence validator는 후속 범위다.
