# 작업 065: 기존 platform query/standard diff release 인수
Status: Completed

## 목표
- [x] Phase4/A4·MVP_RELEASE 명명 gate: 기존 `query_performance_benchmarks`의 small fixture20samples/0warmup 및 `standard_document_diff_performance_tests`의1024lines/5warmup20samples 계약으로 각각 기존p95≤300ms를 유지한다. Named gate를 더 좁은 Native 결과로 면제하지 않는다.

## 범위
- 기존 두 benchmark의 fixture/실제 결과 guard 및 직접 source index. 필요한 guard/cleanup만 보강하며 실제 제품 실패 전 production 변경 없음.
- 제외: 이 fixture를 실제 Native/packaged WebView 또는 대형 topology 인증으로 확대하지 않는다. P1 candidate·renderer/package/topology/latest app restart·최종 문서/자원 인수는 별도 필수다.

## 검증
- [x] Query50current docs·20samples/0warmup 및 표준1024generated lines+heading·5warmup20samples 유지. 기존 discarded query outputs에 exact current/version body, history5/search10/Graph51nodes50edges/permission Graph13nodes12edges/assets5 guard를 추가했다. Diff complete에 added2/removed2/hunks2 guard를 추가했다. Test 측정 경로 안의 검사이며 production 변경 없음.
- [x] `cargo test -p cabinet-platform --release --locked --offline -j1 --test query_performance_benchmarks --test standard_document_diff_performance_tests -- --test-threads=1 --nocapture` actual exit0/2PASS/0ignored/0filtered.
- [x] Test fixture는 nonce+create_dir로 exclusive 생성, 기존 fixture 선삭제 제거, 이번 owned query root explicit cleanup/readback/잔여0. 직접 index·diff review와 `git diff --check` PASS.

## 결과
- 선행: task064 기존 REST20PASS·search/read35.053/7.076ms≤300. source477000770b5b4235550eb186658685fb1f5cf1cb63ae4cc9294dbb7e72379fc7/1444files 동일. 과거 실패/미실행 증거 보존.
- 자원: fixed target/release 재사용·Cargo locked/offline-j1·tests serial·자체 GUI 중첩 금지. Synthetic only; package profile 예외는 A4 이후 정리.
- 검증: `/tmp/cabinet-platform-query-diff-release-latest.log`, session67614 actual exit0. Query current/history/version/search/link/permissionGraph/assets p950.042/0.120/0.044/0.051/0.023/0.011/0.062ms≤300. Standard current-version/version-version/preview p950.134/0.120/0.151ms≤300. Source 실행 전·종료62bde5a3317466681341b44f604ab1cff344d39b9ff134b47dd06d4156daa58d/1444files 동일. Host macOS27.0.1/26A434 arm64/rustc1.94.0 release/serial. Query는 legacy adapters, diff는 read-only fakes이며 Native/package 인증으로 확대하지 않는다.
- 다음: task066 기존 FTS5 local10k P1 latency probe 인수. 전체 A4 미완료.
