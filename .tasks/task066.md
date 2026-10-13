# 작업 066: 기존 FTS5 local10k P1 latency 인수
Status: Completed

## 목표
- [x] Phase4/A4·MVP_RELEASE 명명 gate: 기존 FTS5 local10k latency probe의12scenario·20warmup200samples·100mutation 계약을 실제 release 실행으로 검증한다. `local_ui` boundary와 기존 materializer가 생성하는 `corpus:v1:p1-local-4c4f43414c313030-d10000-a5000-p2500` identity 및 모든 scenario의 search≤150ms/commit-to-search≤1000ms를 만족해야 PASS다. Exit0만으로 합격하지 않는다.

## 범위
- 기존 `p1-candidate-probe`, `p1_candidate_runner`와 protocol/aggregate의 직접 실행 증거. 먼저 fixture·scope/budget·결과 검증·임시 자원 소유권을 확인한다. Actual FAIL 전 production/policy 변경 없음.
- 제외: Tantivy 선택 변경·shared100k·MCP·신규 API·외부 서비스·실사용 profile·OS/서명. 이는 candidate measurement boundary이며 actual packaged WebView가 아니다. Renderer/package/topology/latest app restart·문서/자원 인수는 후속 필수다.

## 검증
- [x] CLI20/200/100와 runner의12scenario iteration·최댓값 계산 및 aggregate150/1000ms budget 확인. Corpus는10k docs/5k assets/2.5kpermission-filtered distribution·기존hex seed identity다. 최초 task의 seed7 identity는 다른 fixture 표기를 잘못 가져온 문서 오류로 source 계약에 맞춰 정정했다. 데이터/정책은 변경하지 않았다.
- [x] `cargo run -p cabinet-platform --release --locked --offline -j1 --features p1-candidates --bin p1-candidate-probe -- fts5 local-10k latency` actual exit0,12scenarios/local_ui/exact corpus, max search2ms≤150/max mutation0ms≤1000. Millisecond rounding 결과로0이 무지연을 뜻하지 않는다.
- [x] Aggregate 검증은 feature 포함 release3PASS/0ignored/0filtered. 첫 feature 없는 실행0tests는 합격 근거에서 제외하고 보존했다. FTS5 측정은 RAM SQLite scope-local drop이며 임시 durable fixture/새 binary copies/Docker 없음. `git diff --check` PASS.

## 결과
- 선행: task065 query7/diff3targets≤300ms·2PASS/0ignored, source62bde5a3317466681341b44f604ab1cff344d39b9ff134b47dd06d4156daa58d/1444files 동일. 기존 actual Native/REST 별도 근거와 과거 실패는 각 task에 보존.
- 자원: fixed target/release 재사용·Cargo locked/offline-j1·자체 GUI 중첩 금지. Synthetic only; package profile 예외는 A4 이후 정리.
- 검증: `/tmp/cabinet-p1-fts5-latency-release-latest.log`, session68681 actual exit0. `/tmp/cabinet-p1-latency-aggregate-feature-tests.log`, session79557 actual exit0/3PASS. Feature 없는 `/tmp/cabinet-p1-latency-aggregate-tests.log`는0tests. Source 실행 전·종료62bde5a3317466681341b44f604ab1cff344d39b9ff134b47dd06d4156daa58d/1444files 동일. Host macOS27.0.1/26A434 arm64/rustc1.94.0 release. Production/test source 변경 없음. Aggregate latency 인수이며 전체 candidate quality scorecard나 real UI/durable commit 인증이 아니다.
- 다음: task067 기존 Graph completion/Canvas presentation preparation 성능 검증. 실제 packaged topology는 계속 별도 필수다. 전체 A4 미완료.
