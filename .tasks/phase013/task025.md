# 작업 025: 최신 로컬 소스 선택 검색·REST 10k 성능 gate
Status: Completed

## 목표와 범위
- [x] 최신 task024 source identity에서 선택된 desktop-v2 local-10k 검색의 p95가 150ms 이하임을 측정한다.
- [x] 실제 loopback REST local-10k search/read p95가 각각 300ms 이하임을 측정한다.
- 제외: 다른 컴퓨터/clean-machine, production Keychain 계정, MCP, 제품 동작 변경, 전체 workspace aggregate.

## 방법 선택
- 현재 순간: task024 fresh local app receipt의 initial/restart/REST·topology와 TS/Tauri suite는 통과했지만 전용 P1 latency는 task023 source identity가 마지막 측정이다.
- 대상 언어·실행 단위: Rust release-only ignored integration tests, isolated synthetic local fixtures, serial macOS arm64 developer host.
- 지배적 위험: 10k fixture setup 비용 또는 parallel load가 latency 측정을 왜곡하거나 실제 선택 runtime/loopback path 대신 간접 candidate를 측정하는 것.
- 선택한 방법론·패턴: 동작 변경 없는 BASELINE→release measurement. 기존 선택 runtime 및 실제 loopback HTTP acceptance test를 계획에 고정된 warmup/sample 수와 직렬 실행으로 재사용한다.
- 검증 근거·종료 기준: 선택 desktop-v2 query 10,000 documents/5,000 asset metadata/20 warmups/200 samples, REST 10,000 documents/20 warmups/200 samples; 각 결과·예산·current source identity를 기록하고 p95 gate를 판정한다.

## 검증
- [x] BASELINE: 두 ignored release-only tests가 실제 selected desktop runtime과 TCP loopback HTTP 경로를 측정함을 source/index에서 확인했다.
- [x] GREEN: desktop-v2 p95 15.073ms ≤150ms; loopback REST search/read p95 12.265/6.522ms ≤300ms.
- [x] REFACTOR: Not required: 제품 코드 변경 없이 기존 측정 harness만 실행했다.
- [x] DOCS: `MVP_RELEASE.md`, `PROJECT.md` REQ-11, plan/state/context를 최신 source 기준으로 동기화했다.
- [x] REVIEW: fixtures synthetic; 20 warmups/200 samples; serial macOS 27.0 arm64; task024 receipt source identity와 실제 127.0.0.1 HTTP boundary 확인. Production Keychain은 미사용.

## 결과
- 변경: 없음. release-only 측정 harness 2개를 최신 task024 source에서 실행했다.
- 테스트: `cargo test --release -p cabinet-desktop-shell --test v2_knowledge_search_runtime_tests --locked --offline -- --ignored --nocapture --test-threads=1` → 1 passed; 10,000 docs·5,000 asset metadata, 20 warmups/200 samples, p95 15.073ms ≤150ms. `cargo test --release -p cabinet-server --test personal_local_rest_local_10k_performance_tests --locked --offline -- --ignored --nocapture --test-threads=1` → 1 passed; actual loopback HTTP, 10,000 docs·20 warmups/200 samples, search p95 12.265ms/read p95 6.522ms ≤300ms.
- 문서: current source `cb4c7194e6df06da893c93a3fc5e0f4c687757deeaa2bea36075061141c9dc1b`와 task024 app/DMG receipt에 지표를 연결해 `MVP_RELEASE.md`, `PROJECT.md`, `.tasks/plan.md`, state/context를 동기화했다.
- 위험/다음: macOS 27.0 arm64 개발 호스트의 synthetic local fixture 결과다. 실제 사용자 Keychain, clean macOS 26 설치·사람 GUI, MCP aggregate 및 DOC-09 sign-off 결정은 별도 상태로 유지한다.
