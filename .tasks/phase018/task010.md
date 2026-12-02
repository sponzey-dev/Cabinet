# 작업 010: current/history와 diff/restore 성능 gate
Status: Completed

## 목표와 범위
- [x] current document, paginated history, specific version 조회가 계획된 300ms p95 목표를 통과하는지 확인한다.
- [x] 1,024-line Markdown current↔version diff, version↔version diff, restore preview가 300ms p95를 통과하는지 확인한다.
- [x] 결과에 fixture 크기, warm-up/sample 수, Mac host와 toolchain을 함께 기록한다.
- 제외: 10k search, release package performance, 다른 컴퓨터 검증.

## 방법 선택
- 현재 순간: Phase 3 기능·recovery boundaries pass. Existing integration benchmarks use isolated synthetic files and a standard Markdown corpus; this plan has not yet recorded their results.
- 대상 언어·실행 단위: Rust cabinet-platform integration performance test targets.
- 지배적 위험: toy-only or undocumented timing claims could hide history/diff cost or falsely imply release acceptance.
- 선택한 방법론·패턴: run the existing 50-document query fixture (20 samples) and standard 1,024-line diff fixture (5 warmups/20 samples) on an idle local host; preserve measured p95 and scope exactly.
- 검증 근거·종료 기준: all tested targets report p95 <= 300ms with corpus/host/sample details; any miss remains visible and blocks Phase 3 completion.

## 검증
- [x] BASELINE: 50-document small fixture and 1,024-line standard fixture verified; host/toolchain captured before runs.
- [x] GREEN: both Rust benchmark targets passed without production modification; all tested p95 values are below 300ms.
- [x] REFACTOR: Not required; no code behavior change.
- [x] DOCS: Phase 3 p95 evidence synchronized to plan, PROJECT, README, ROADMAP and SCHEDULE.
- [x] REVIEW: output values/conditions, synthetic-only scope and `git diff --check` verified.

## 결과
- 변경: Production source unchanged; active Phase 3 closes with current-source query/diff/restore/recovery and performance evidence.
- 테스트: `query_performance_benchmarks` 1/1; 50 docs, 20 samples, 0 warmups: current 0.071ms, history 0.270ms, specific version 0.084ms (additional measured targets: search 0.183ms, links 0.115ms, permission-aware graph 0.050ms, assets 0.133ms). `standard_document_diff_performance_tests` 1/1; 1,024 Markdown lines, 5 warmups/20 samples: current→version 1.452ms, version-pair 1.503ms, restore preview 1.537ms.
- 문서: plan, PROJECT REQ-05/06/07, README, ROADMAP, SCHEDULE updated. Host: Apple M2 Max arm64, rustc 1.94.0. `git diff --check` PASS.
- 위험/다음: synthetic focused benchmark is not a release/package measurement. Phase 4 current-document deletion is next.
