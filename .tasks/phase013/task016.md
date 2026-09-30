# 작업 016: Phase 5B release-mode 성능 gate
Status: Completed

## 목표와 범위
- [x] Release native query/diff/Graph/Canvas를 직렬 실행하고 fixture·sample·p95 및 300ms budget을 기록했다.
- [x] dev-only local-10k FTS candidate probe(150ms/1s), ignored loopback REST(300ms), Global Graph completion(1,000 docs) gate를 실행해 통과 결과를 기록했다.
- [x] ignored selected desktop-v2 runtime UI search를 실제 runtime/response mapper로 실행했다(10,000 documents + 5,000 asset metadata, 20 warm-up/200 samples, 정확한 duration 비교, p95 ≤150ms).
- 제외: threshold 완화, 제품 범위 확장, packaged topology WebView scale 및 same-artifact smoke(후속 task; GUI-required).

## 방법 선택
- 현재 순간: task014 F7 focused GREEN, task015 asset build/TypeScript 1,021/Rust workspace 1,879 pass·4 ignored GREEN. Query/diff/Graph/Canvas, P1 candidate, selected desktop-v2 runtime P1 UI-search, REST local-10k, Global Graph 1k를 전부 측정했다. Global Graph fixture는 1,000 documents/10 pages/50 samples다.
- 대상 언어·실행 단위: Rust release integration benchmarks, dev-only P1 candidate probe, ignored desktop-v2 runtime test와 ignored REST test; Node TypeScript Global Graph completion; serial host-sensitive execution.
- 지배적 위험: suppressed output, debug/ignored gate 생략, 병렬 CPU load, 또는 Global Graph completion 1k와 packaged topology 1k/5k/10k를 혼동해 성능을 오판하는 것.
- 선택한 방법론·패턴: budget/fixture는 그대로 둔다. query/diff·Graph/Canvas·candidate P1·selected runtime P1·REST·Graph completion은 release/직렬/기존 sample로 측정했다. runtime P1 test의 millisecond truncation을 제거해 `Duration`으로 정확히 budget을 비교한다. MCP-specific ignored gates는 승인된 제외 범위다.
- 검증 근거·종료 기준: 각 실행에서 fixture, warm-up/sample, p95 또는 freshness, final exit와 budget이 evidence에 남고 모든 budget pass하거나 구체적인 fail/follow-up task로 분리된다.

## 검증
- [x] BASELINE: 각 host-sensitive 실행 전 CPU/idle을 확인하고 benchmark를 직렬 실행했다. Host: Darwin 27.0 arm64, 12 CPU; top idle snapshots 53.53–72.64%; target test/index paths에는 사용자 입력이 없다.
- [x] GREEN: native query/diff/Graph/Canvas release; P1 candidate; selected FTS5 desktop-v2 local-10k runtime search(10k docs/5k assets, 20 warm-up/200 samples, 14.936ms ≤150ms); ignored REST local-10k (20 warm-up/200 sample, search 20.219ms/read 5.787ms ≤300ms); Global Graph 1k (10 pages/50 samples, 0.861ms <300ms).
- [x] REFACTOR: Not required — 제품 runtime 변경 없이 test-only measurement output/precision만 보완했고 관계된 Rust release test 파일 포맷 확인.
- [x] DOCS: `PROJECT.md` REQ-11, `SCHEDULE.md` P1 current evidence, `MVP_RELEASE.md` commands/current evidence를 fixture·p95·host·남은 artifact gate와 동기화했다. 관련 source indexes의 테스트 책임·경계 설명도 실제 코드와 대조해 최신임을 확인했다. 결과/실행 이력은 source.md에 복제하지 않았다.
- [x] REVIEW: 모든 기존 budget 유지. Test output은 합성 fixture·aggregate metric만 출력하며 사용자 data/path/secret 없음. REST/runtime ignored tests는 명시적 `--ignored`, 모든 benchmark는 직렬 실행.

## 결과
- 변경: test-only query/diff nanosecond p95 output과 selected desktop-v2 P1 acceptance의 exact `Duration` threshold/output, current performance evidence/doc sync.
- 테스트: native query/diff 2 passed (50-doc query 0.011–0.168ms; 1,024-line diff/preview 0.113–0.143ms); Graph/Canvas 2 passed (0.415/0.219ms); candidate P1 exit 0 (search 1ms, freshness <1ms at integer resolution); selected runtime normal 2 passed/1 ignored + explicit ignored P1 1 passed (14.936ms); REST ignored 1 passed (20.219/5.787ms); Global Graph 1 passed (0.861ms).
- 문서: `PROJECT.md` REQ-11, `SCHEDULE.md` P1 evidence, `MVP_RELEASE.md` commands/current evidence를 동기화했다. `crates/cabinet-platform/src/source.md`, `crates/cabinet-server/src/source.md`, `apps/desktop/src-tauri/source.md`의 benchmark test 책임·경계 설명이 코드와 일치함을 확인했다.
- 위험/다음: performance source tests ran on macOS 27.0 arm64 developer host, not the macOS 26 target. REST wall time 158.94s includes fixture setup; observed live process CPU activity and final exit 0 show slow setup rather than hang. Proceed to GUI-independent non-GUI security/package task; GUI packaged and clean-machine gates remain.
