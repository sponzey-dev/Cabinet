# 작업 012: Deterministic P0 Corpus Specification
Status: Completed

## 목표와 범위
- [x] local 10k/shared 100k P0 fixture가 언어 분포, permission density, links/assets와 deterministic seed를 명시하는 pure corpus specification을 정의한다.
- [x] fixture size/seed/permission 분포가 잘못되거나 current fixture가 shared release evidence로 승격되는 것을 fail-closed로 검증한다.
- 제외: 실제 100k document materialization, storage adapter, benchmark runner와 engine comparison.

## 방법 선택
- 현재 순간: evidence validator는 scenario와 fingerprint를 요구하지만 fixture corpus의 재현 가능한 composition 계약은 없다.
- 대상 언어·실행 단위: Rust, cabinet-core pure fixture specification과 unit test.
- 지배적 위험: 100k benchmark가 실제 개인/조직 지식 특성 또는 permission filtering 비용을 대표하지 못하는 것.
- 선택한 방법론·패턴: TDD, immutable fixture profile + bounded composition validation.
- 검증 근거·종료 기준: local/shared size, stable seed와 language/permission/link/asset distribution validation이 deterministic test로 증명된다.

## 검증
- [x] RED: missing fixture composition API와 invalid distribution failure를 요구했다.
- [x] GREEN: minimum specification and focused tests passed.
- [x] REFACTOR: generic performance fixture와 P0 corpus contract의 책임을 분리했다.
- [x] DOCS: core source index와 declaration documentation을 동기화했다.
- [x] REVIEW: pure value boundary, no document body/logging, current release scope를 확인했다.

## 결과
- 변경: deterministic P0 corpus composition value와 fail-closed validation을 추가했다.
- 테스트: focused 9, `cargo test -p cabinet-core --locked --offline` PASS; `git diff --check` PASS.
- 문서: core source index 및 declaration comments 동기화 완료.
- 위험/다음: actual deterministic corpus materializer와 benchmark runner가 후속 범위다.
