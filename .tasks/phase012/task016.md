# 작업 016: Standard document diff and restore-preview performance gate
Status: Completed

## 목표와 범위
- [x] standard Markdown fixture에서 current↔version, version↔version diff와 restore preview의 p95 ≤300ms gate를 추가했다.
- [x] fixture 규모·warm-up·sample 수와 target별 결과가 기존 query performance evidence와 분리되어 관찰되게 했다.
- 제외: restore 동작 변경, UI/패키지 기능 변경, MCP·remote/shared scope, benchmark 결과를 실제 사용자 데이터 성능으로 일반화.

## 방법 선택
- 현재 순간: `query_performance_benchmarks.rs`는 small fixture current/history/version/search/link/asset만 p95로 측정하고, restore smoke는 기능만 검증한다. standard diff/restore preview p95 evidence는 없다.
- 대상 언어·실행 단위: Rust platform integration benchmark, core performance report contract, document diff/restore preview usecase.
- 지배적 위험: small fixture나 단일 timing을 standard diff/restore 성능 gate로 오인하거나, I/O·fixture 조건 없는 수치만 기록하는 것.
- 선택한 방법론·패턴: TDD; typed `PerformanceTarget`/report sample로 target을 분리하고 deterministic synthetic Markdown fixture와 fixed warm-up/sample protocol을 사용한다.
- 검증 근거·종료 기준: missing target 또는 incomplete report가 RED로 실패하고, three target p95 ≤300ms와 fixture/protocol assertion을 가진 focused integration test가 통과한다.

## 검증
- [x] RED: `PerformanceTarget`에 세 target이 없어 core performance test가 compile failure로 실패했다.
- [x] GREEN: target types와 1,024줄 standard Markdown usecase benchmark가 debug·release profile에서 통과했다.
- [x] REFACTOR: benchmark를 usecase가 아닌 core와 usecase를 조립하는 platform integration 계층에 뒀다.
- [x] DOCS: `crates/cabinet-core/src/source.md`, `crates/cabinet-platform/src/source.md`를 동기화했다.
- [x] REVIEW: body는 in-memory fixture에만 존재하며 report/evidence에 body, path, internal ID, host 값이 없다.

## 결과
- 변경: 세 typed performance target과 5 warm-up·20 sample standard diff/restore-preview platform benchmark
- 테스트: core target test PASS; platform benchmark debug PASS; platform benchmark release PASS
- 문서: `crates/cabinet-core/src/source.md`, `crates/cabinet-platform/src/source.md`, `.tasks/plan.md`
- 위험/다음: Phase 4 security/package aggregate gate evidence remains.
