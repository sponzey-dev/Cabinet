# 작업 064: 기존 personal-local REST10k release 인수
Status: Completed

## 목표
- [x] Phase4/A4: 기존 opt-in personal-local REST current read/search의10k fixture·20warmup200samples·p95≤300ms 계약을 최신 release/serial에서 확인한다. 실제 결과 guard·기존 protocol/sample/budget을 유지하고 빈 성공·미실행은 FAIL이다.

## 범위
- `crates/cabinet-server/tests/personal_local_rest_local_10k_performance_tests.rs`와 직접 기존 personal-local REST 소비자. 실제 fixture·경계·결과 검증을 먼저 확인하고 필요 시 test guard만 보강한다. 실제 실패 전 production 정책/구현 변경 없음.
- 제외: MCP·신규 REST/write API·외부 server·실사용 account/profile·OS 설정·서명·타 컴퓨터. 기존 query/renderer/topology와 최신 package/restart·문서/자원 인수는 계속 필수다.

## 검증
- [x] fixture10k/current paths·20/200·300ms 유지. 기존 HTTP200-only guard를 complete HTTP/JSON, unique20public results/continuation/revision/citation와 exact read resource/title/body로 보강했다. 검증 비용은 기존 timed path에 포함하며 production 변경 없음.
- [x] `cargo test -p cabinet-server --release --locked --offline -j1 --test personal_local_rest_local_10k_performance_tests --test personal_local_rest_http_runtime_tests --test personal_local_rest_response_tests --test personal_local_rest_handler_tests -- --include-ignored --test-threads=1 --nocapture` actual exit0/20PASS/0ignored/0filtered.
- [x] 직접 HTTP/handler/response 소비자19PASS와10k1PASS·이번 owned fixture explicit cleanup/readback 및 실제 temp namespace 잔여0·`git diff --check` PASS.

## 결과
- 선행: task063 actual18PASS/p95217ms≤300, source ed84e79477960603ef141ea39710ca359bf59287ca9c1e9abd7917e2de8cf3c7/1444files 동일. Task062 Graph/Canvas23PASS. 과거 실패/미실행 기록 보존.
- 자원: fixed target/release, Cargo locked/offline-j1·tests serial·자체 GUI 중첩 금지. Synthetic only; 기존 package profile 보존 예외는 A4 후 정리.
- 검증: `/tmp/cabinet-personal-rest-release-latest.log`, session31862 actual exit0/20PASS. Search p9535.053ms/read7.076ms≤300, 각20warmup200samples·actual loopback HTTP·10,000current docs/selected FTS records. Fixture는 직접 current catalog publication으로 version history 인증이 아니다. Source 실행 전·종료477000770b5b4235550eb186658685fb1f5cf1cb63ae4cc9294dbb7e72379fc7/1444files 동일. Host macOS27.0.1/26A434 arm64/rustc1.94.0 release/serial. 변경은 test 및 직접 source index만이다.
- 다음: task065 기존 platform query/standard diff release gate 대조·실행. 전체 A4 미완료.
