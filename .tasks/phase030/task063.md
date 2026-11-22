# 작업 063: Native QuickCapture release 성능 인수
Status: Completed

## 목표
- [x] Phase4/A4: 실제 durable QuickCapture success의 기존20warmup/200samples·p95≤300ms를 최신 release/serial에서 확인한다. 성공은 canonical commit·metadata·handoff·readback 완료이며 준비만 성공하거나 samples/budget을 줄이면 FAIL이다.

## 범위
- 기존 `quick_capture_runtime_tests.rs` performance/runtime 계약과 직접 소비자. 먼저 기존 실제 입력·결과 guard를 확인한다. 실제 FAIL 전 production runtime/정책은 변경하지 않는다.
- 제외: GUI 전역 단축키·OS 설정·host 안정성·MCP/새 API/서명·타 컴퓨터. 기존 REST와 package/topology/latest app restart 및 문서/자원 인수는 후속 필수다.

## 검증
- [x] 기존 actual Native execute 성공·20/200·300ms 계약 유지. 같은 suite의 Home reopen, 실패 후 같은 operation recovery, canonical no-duplicate/readback 계약도 통과했다.
- [x] `cargo test -p cabinet-desktop-shell --release --locked --offline -j1 --test quick_capture_runtime_tests -- --test-threads=1 --nocapture` actual exit0/18PASS/0ignored/0filtered.
- [x] production/test 소스 변경 없음·owned fixture 잔여0·`git diff --check` PASS.

## 결과
- 선행: task062 Native Graph/Canvas23PASS, p955.700/0.171ms<300. 과거 Capture debug FAIL/PASS는 보존하며 최신 release 인증으로 대체하지 않는다.
- 자원: 기존 target/release 재사용, 자체 Cargo/GUI 중첩 금지, synthetic only. 별도 binary copies/Docker 없음; 기존 package profile 예외는 A4 후 정리.
- 검증: `/tmp/cabinet-native-capture-release-latest.log`, session37864 actual exit0/18PASS. p95217ms≤300,20warmup200samples/release/serial. 40표본별 p95203/212/208/248/210ms이며 max901ms를 보존한다. p95 합격은 tail latency나 host 안정성 인증이 아니다. Host macOS27.0.1/26A434 arm64/rustc1.94.0. 실행 전·종료source ed84e79477960603ef141ea39710ca359bf59287ca9c1e9abd7917e2de8cf3c7/1444files 동일.
- 다음: task064 기존 personal-local REST10k release 인수. 전체 A4 미완료.
