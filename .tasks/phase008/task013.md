# 작업 013: P0 Deterministic Corpus Materializer Port
Status: Completed

## 목표와 범위
- [x] P0 corpus specification을 실제 benchmark harness가 materialize할 수 있는 deterministic, content-safe fixture record descriptor boundary로 변환한다.
- [x] fixture seed, ordinal, permission visibility와 relation/asset assignment가 bounded·deterministic함을 테스트한다.
- 제외: 10k/100k 전체 실행, durable storage write, search engine indexing, benchmark measurement와 production data import.

## 방법 선택
- 현재 순간: task012가 corpus composition을 고정했지만 platform harness가 재현 가능한 record stream으로 만들 public boundary는 없다.
- 대상 언어·실행 단위: Rust, cabinet-core additive fixture descriptor contract와 focused tests.
- 지배적 위험: benchmark fixture 생성이 document body, real path나 external storage를 core contract로 끌어들이는 것.
- 선택한 방법론·패턴: TDD, deterministic pure seed/ordinal mapper; ports가 core에 역의존하지 않도록 platform materializer는 후속 adapter로 둔다.
- 검증 근거·종료 기준: same specification의 stable assignment, invalid ordinal rejection과 no user-content/path contract가 tests로 증명된다.

## 검증
- [x] RED: deterministic fixture descriptor API 부재를 확인했다.
- [x] GREEN: minimal descriptor와 focused tests를 통과시켰다.
- [x] REFACTOR: core-to-port 역의존을 피하고 materializer adapter를 후속으로 분리했다.
- [x] DOCS: core source index와 declaration documentation을 동기화했다.
- [x] REVIEW: layering, no content/path/log leakage와 release-scope claims를 확인했다.

## 결과
- 변경: deterministic ordinal descriptor와 range guard를 추가했다.
- 테스트: focused 10, `cargo test -p cabinet-core --locked --offline` PASS; `git diff --check` PASS.
- 문서: core source index 및 declaration comments 동기화 완료.
- 위험/다음: platform fixture materializer는 후속 adapter task다.
