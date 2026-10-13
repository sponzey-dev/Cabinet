# 작업 016: Search·기존 REST current-source 성능 게이트
Status: Completed

## 목표와 범위
- [x] 현 source의 desktop local-10k FTS p95가 기존 ≤150ms 목표를 만족하는지 release mode로 측정한다.
- [x] 실제 loopback REST current read/search의 local-10k p95가 기존 ≤300ms 목표를 만족하는지 측정한다.
- [x] durable document commit 이후 Search 반영 p95가 기존 ≤1초 목표를 만족하는지 측정한다.
- 포함: 현재 선택된 FTS5와 이미 있는 personal-local REST, canonical commit→projection→current Search freshness 경로.
- 제외: 새 API/MCP/shared·remote 100k, 앱/DMG package receipt, 다른 컴퓨터, 사용자 데이터, 실제 Keychain 계정, benchmark threshold 변경.

## 방법 선택
- 현재 순간: Phase 6 Task 014 freshness/recovery contracts 74/74, Task 015 existing local REST access/parity 99/99 통과; 해당 경계의 동작 변경은 불필요했다.
- 대상 언어·실행 단위: Rust release-mode ignored performance integration tests on this Mac, with deterministic synthetic documents, fake credentials, temporary stores and actual ephemeral loopback HTTP only for the REST case.
- 지배적 위험: 이전 source identity의 수치나 debug-build timing을 최신 release p95로 오인하거나 fixture·warmup·sample 조건 없이 수치만 인용하는 것.
- 선택한 방법론·패턴: use only the existing ignored acceptance tests and thresholds; record host/OS/architecture/compiler, release command, fixture size/fingerprint, warm-ups, samples and each p95; never modify code or targets solely to make the measurement pass.
- 검증 근거·종료 기준: all three tests execute to completion; each result is recorded against its existing target, or a failed threshold/measurement is kept visible as a Phase 6 gap. No package receipt is produced.

## 검증
- [x] BASELINE: confirmed the three ignored release-only targets, fixture ownership and pre-existing budgets before executing.
- [x] GREEN: desktop local-10k Search, actual loopback REST local-10k read/search, and durable commit-to-search freshness all completed within existing p95 budgets.
- [x] REFACTOR: not applicable; no source or performance policy change was needed.
- [x] DOCS: recorded measured conditions/results in this task and synchronized active plan, PROJECT, README, ROADMAP, SCHEDULE and source indexes; no `MVP_RELEASE` receipt was added.
- [x] REVIEW: macOS/build/fixture/sample/threshold evidence is recorded below; all results remain current-source synthetic evidence, not app package or clean-machine acceptance.

## 결과
- 변경: performance evidence and documentation only; no product behavior change.
- 테스트: `cargo test --release --locked --offline -- --ignored --nocapture --test-threads=1` on the three existing targets. Apple Silicon Mac, macOS 27.0 (26A428) arm64, rustc/cargo 1.94.0. `desktop local-10k FTS`: 10,000 documents + 5,000 asset metadata, 20 warm-ups/200 samples, p95 15.334ms (≤150ms). `actual loopback REST local-10k`: fixture `personal-local-rest-current-10k-v1`, 10,000 current documents, 20 warm-ups/200 samples per operation, search p95 12.197ms and read p95 8.131ms (each ≤300ms). `durable commit-to-search freshness`: one synthetic document, 20 warm-ups/200 samples, p95 123.807ms (≤1,000ms). All three tests passed.
- 문서: Phase 6 marked complete in active plan; PROJECT REQ-11/21, README, ROADMAP, SCHEDULE, Tauri/server performance indexes and state/context synchronized. No app/DMG receipt.
- 위험/다음: measurements are host-specific current-source release results and do not certify package/WebView/clean-machine performance. Phase 7 Task 017 verifies Quick Capture/Inbox commit, exact handoff, retry and restart readback with synthetic data.
