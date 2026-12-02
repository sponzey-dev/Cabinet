# 작업 015: Candidate resource evidence completion
Status: Completed

## 목표와 범위

- [x] FTS5/Tantivy candidate runner의 typed disk/resource metric이 실제 disk build/rebuild로 구현됐음을 focused test로 검증한다.
- [x] 동일 fixture fingerprint evidence가 measured indexed projection만 허용하고 simulated/deferred 결과를 거부하는 core contract를 확인한다.
- 제외: candidate engine 선택, production composition, public DTO 변경.

## 방법 선택

- 현재 순간: task003 candidate runner는 `measure_resources` 미구현 때문에 resource evidence test가 compile하지 못한다.
- 대상 언어·실행 단위: Rust platform candidate runner와 focused evidence adapter test.
- 지배적 위험: 실제 disk/resource 측정 없이 synthetic metric을 evidence로 통과시키는 것.
- 선택한 방법론·패턴: TDD, feature-gated infrastructure measurement, engine-neutral evidence contract.
- 검증 근거·종료 기준: resource metric RED를 실제 temp index build/rebuild bytes와 typed error로 GREEN; focused test PASS.

## 검증

- [x] RED: prior missing implementation claim을 current source·focused test로 재검증했다.
- [x] GREEN: `measure_resources`가 ephemeral disk index initial/rebuild와 recursive byte measurement을 수행한다.
- [x] REFACTOR: existing shared disk metric boundary를 유지하고 10k/100k FTS5/Tantivy regression을 통과했다.
- [x] DOCS: source index가 current runner contract와 일치함을 확인하고 task/state를 동기화했다.
- [x] REVIEW: production composition 변경 없음; typed output은 aggregate metric만 노출한다.

## 결과

- 변경: 없음; 현재 worktree의 선행 runner implementation이 task 목표를 이미 충족했다.
- 테스트: `cargo test --locked --offline -p cabinet-platform --features p1-candidates --test p1_candidate_runner_tests` -> 14 PASS.
- 문서: source index existing contract verified; task/state synchronized.
- 위험/다음: candidate scorecard에는 package footprint와 child-process peak memory의 measured evidence가 여전히 필요하다.
