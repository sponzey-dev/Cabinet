# 작업 013: Canvas viewport와 render preparation
Status: Completed

## 목표와 범위
- [x] Canvas viewport usecase/projection enforces its page caps and safe edge endpoints; the debouncer coalesces to the latest draft and cancels on dispose.
- [x] 2,000-node/4,000-edge synthetic data yields at most 250 nodes/500 edges and viewport-query/JS projection/React-tree-preparation p95 stays below the existing 300ms target under recorded host, mode, warm-up and sample conditions.
- 포함: viewport usecase/projection/debouncer, native durable-query performance, desktop viewport/minimap/neighborhood projection and React tree preparation. UI component invocation is not browser DOM/frame-time evidence.
- 제외: Canvas lifecycle/ownership (Task 012 완료), 새 카드 종류·변환·CRM, UI 재설계, 실제 사용자 data, 다른 호스트/package·사람 GUI 인증.

## 방법 선택
- 현재 순간: Task 012 Canvas lifecycle/target/archive/recovery 95/95 focused checks passed. Indexed current tests define 2k/4k fixtures, 250/500 caps, p95 <300ms and 5 native / 20 JS warm-ups; the native p95 gate must run in release mode for the project SLO.
- 대상 언어·실행 단위: Rust usecase/Tauri performance and TypeScript viewport/render projection on synthetic Canvas data.
- 지배적 위험: viewport churn or larger graph projection causing unbounded work, frame-path stalls or persisted selection/revision drift.
- 선택한 방법론·패턴: inspect the indexed current-source contracts and measured conditions first; if a regression is reproduced, add a focused RED test then minimal fix. Keep synthetic performance separate from release-scale certification.
- 검증 근거·종료 기준: debounce/coalescing, viewport read/write/restart contracts, node/edge bounds and current p95 budget pass with exact fixture, warm-up, sample count, host and build mode recorded; distinguish synthetic projection/React-tree timings from packaged DOM/frame performance; update source indexes and PROJECT REQ-10.

## 검증
- [x] BASELINE: inspected viewport owners, test source indexes, and existing thresholds/fixture sizes.
- [x] GREEN: viewport usecase 2/2; release-mode native p95 1/1; desktop viewport/minimap/neighborhood/debouncer/React-tree 12/12.
- [x] REFACTOR: not required; no product behavior change was needed. Added a server-rendered markup cap regression only.
- [x] DOCS: source indexes, PROJECT REQ-10 and active plan reflect current evidence without claiming release-scale certification.
- [x] REVIEW: viewport persistence, bounds and p95 claims match tests; final `git diff --check` pending.

## 결과
- 변경: no product behavior; added rendered viewport markup cap regression. Existing viewport durable-restart coverage was included in Task 012's current-source adapter suite.
- 테스트: 15/15 focused tests. Apple M2 Max, macOS 27 arm64, rustc 1.94.0 release: 2,000 nodes/4,000 edges, 5 warm-ups/30 samples, native durable viewport p95 0.320ms (<300ms). Node v26.0.0: same 2k/4k viewport projection p95 0.119ms and React tree preparation p95 5.180ms, each 20 warm-ups/200 samples. Server-rendered viewport markup stays at 250 cards and at most 500 edges. Synthetic evidence only; no browser frame-time/package certification.
- 문서: usecase/adapter/Tauri/desktop test indexes, PROJECT REQ-10, active plan, README, ROADMAP, SCHEDULE and loop state synchronized.
- 위험/다음: minimap still projects the full node set; evidence covers the 2,000-node fixture only. Phase 6 current-only search/local REST is next.
