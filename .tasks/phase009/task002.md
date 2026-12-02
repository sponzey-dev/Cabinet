# 작업 002: P1 deterministic candidate corpus
Status: Completed

## 목표와 범위

- [x] local/shared corpus specification에서 같은 document·tag·asset metadata·visibility fixture를 결정적으로 materialize한다.
- [x] candidate runner가 gold relevance, first/deep page, mutation 및 permission scenario를 query text 원문 로그 없이 선택할 수 있게 한다.
- 제외: FTS5/Tantivy dependency, durable index I/O, production search composition.

## 방법 선택

- 현재 순간: P0 materializer는 descriptor만 반환하며 title/body/tag/asset metadata와 gold scenario 입력을 만들지 않는다.
- 대상 언어·실행 단위: Rust `cabinet-platform` candidate-fixture adapter와 focused tests.
- 지배적 위험: 후보가 서로 다른 corpus, permission 분포 또는 공개되지 않은 path/body fallback을 비교하는 것.
- 선택한 방법론·패턴: TDD, seeded immutable fixture record와 scenario catalog; platform adapter가 synthetic content를 소유한다.
- 검증 근거·종료 기준: 동일 specification/ordinal이 같은 bounded record를 만들고 required scenario가 expected source-kind/rank/visibility를 표현한다.

## 검증

- [x] RED: deterministic content, tag normalization, asset metadata, visibility와 scenario coverage가 없는 test.
- [x] GREEN: bounded synthetic corpus records와 scenario catalog 최소 구현.
- [x] REFACTOR: record/scenario value type을 분리하고 focused test 재실행.
- [x] DOCS: `crates/cabinet-platform/src/source.md` 갱신.
- [x] REVIEW: raw path/history/real user content·engine type·runner I/O가 fixture boundary에 없음을 확인.

## 결과

- 변경: `p1_candidate_fixture` platform adapter와 2개 focused contract test 추가.
- 테스트: `cargo test -p cabinet-platform --test p1_candidate_fixture_tests` -> PASS (2); `cargo test -p cabinet-platform --test p0_benchmark_evidence_adapter_tests` -> PASS (3).
- 문서: `crates/cabinet-platform/src/source.md` 완료.
- 위험/다음: synthetic fixture는 engine 실행이 아니다. 다음 task에서 FTS5/Tantivy candidate adapter의 동일 입력 계약을 만든다.
