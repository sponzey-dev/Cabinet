# 작업 012: Durable Recent Changes Ordering Baseline
Status: Completed

## 목표와 범위
- [x] current document recent-change records가 restart 후 newest-first 후보 목록에 모두 포함된다.
- [x] corrupt/missing time·deleted/current guard fail-closed 계약을 보존한다.
- 제외: public REST/MCP cursor transport, backup package manifest, query UI

## 방법 선택
- 현재 순간: `durable_projection_lists_newest_internal_candidates_first`가 두 current document 중 하나만 반환한다.
- 대상 언어·실행 단위: Rust durable recent-change projection adapter와 focused adapter tests
- 지배적 위험: current catalog authority를 우회하거나 stale/deleted candidate를 다시 노출하는 것
- 선택한 방법론·패턴: failing ordering characterization, durable directory/readback contract 최소 수정, restart/negative regressions
- 검증 근거·종료 기준: 두 current candidate가 canonical occurrence time newest-first로 반환되고 corruption/deletion guards가 유지된다.

## 검증
- [x] RED: full adapter suite에서 two-document newest-first regression 재현; single-thread suite는 통과해 fixture race로 분리
- [x] GREEN: process·atomic-sequence를 포함한 unique temp root로 parallel fixture collision 제거
- [x] REFACTOR: parallel recent-change suite에서 ordering, stale/deleted/corrupt/time tests 재검증
- [x] DOCS: Not required — test fixture 경로 생성만 변경했고 production 책임·public contract는 불변
- [x] REVIEW: fixture가 body/path/log/product output에 닿지 않고 temp cleanup 계약을 유지함을 확인

## 결과
- 변경: recent-change adapter test fixture에 process-local atomic sequence를 추가
- 테스트: `cargo test -p cabinet-adapters --test durable_recent_changes_projection_tests --locked --offline` -> PASS (5); prior full-suite failure가 parallel fixture collision임을 serial run PASS (5)로 확인
- 문서: Not required
- 위험/다음: full desktop suite의 backup manifest-count baseline failure를 task013에서 분리한다.
