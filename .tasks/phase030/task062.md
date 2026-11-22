# 작업 062: 기존 Native Graph/Canvas query release 성능 인수
Status: Completed

## 목표
- [x] Phase4/A4: 기존 bounded Graph/Canvas 조회가 정확한 populated 결과와 기존 p95<300ms budget을 release/serial에서 유지한다.
- 인수 기준: Graph120nodes/119edges·5warmup100samples, Canvas2000nodes/4000edges·5warmup30samples·viewport node250/edge500 한도를 유지한다. 실제 query 응답의 expected topology/current metadata 및 비어 있지 않은 viewport·전체 counts/한도를 검증한다. `ok`만의 false-empty 또는 불충분 표본·budget 초과는 FAIL이다. 기존 비교 연산자·fixture/sample을 완화하지 않는다.

## 범위
- 기존 확장점: `graph_query_performance_tests.rs`, `canvas_performance_tests.rs`와 직접 knowledge graph/Canvas runtime 소비자, source index. Production runtime/정책은 실제 실패 확인 전 변경하지 않는다.
- 검증 부족 대조: Graph benchmark는 현재 `ok`만 확인하고 projection만 seed한다. Current catalog/pointer·topology 결과의 실제 authority를 확인해 필요한 fixture/응답 guard를 보강한다. Canvas는 totals/상한을 검사하지만 빈 viewport를 거부하지 않으므로 실제 visible 결과를 확인한다. 정확한 seed 보완은 준비 단계이며 측정 fixture 크기는 유지한다.
- 제외: force layout/renderer/UI IPC/대형 packaged topology·새 UI/MCP/API/OS 설정/타 컴퓨터/실사용 profile/서명. Capture·기존 REST·최신 package/restart·최종 문서/자원 인수는 후속 필수다.

## 검증
- [x] 실제 Native query/DTO 확인: Local Graph topology는 projection, 표시 metadata는 current catalog authority다. Global Graph의 별도 authoritative snapshot 계약을 혼동하지 않는다. Canvas fixture geometry에는 visible nodes/edges가 존재한다.
- [x] Graph Native authoring120current documents와 exact title/availability/unique topology guard 보강. Canvas populated viewport guard 및 두 fixture cleanup readback 보강. 제품 동작 변경 없는 측정/fixture 작업이며 인위적 RED 없음.
- [x] `cargo test -p cabinet-desktop-shell --release --locked --offline -j1 --test graph_query_performance_tests --test canvas_performance_tests --test knowledge_graph_runtime_tests --test canvas_runtime_tests -- --test-threads=1 --nocapture` actual exit0/23PASS/0ignored/0filtered.
- [x] REVIEW: 기존 budgets/samples/limits 유지·production 변경 없음·owned fixture 잔여0·`git diff --check` PASS.

## 결과
- 선행: task061 metadata19PASS/0ignored, p951.721/0.285ms≤300, sourcea2da9d638d50c51735b49ec7d8f083f2a6c06ccb65f41ba56490777692bda693/1444files. Task055~060의 scoped 근거는 각 task에 귀속하며 이번 topology 성능을 인증하지 않는다.
- 자원: 기존 target/release 재사용·Cargo locked/offline -j1·tests serial·자체 GUI 중첩 금지. 소유 synthetic fixture만 cleanup한다. 별도 binary copies/Docker 없음; 이전 package profiles 예외는 A4 뒤 정리한다.
- 검증: `/tmp/cabinet-native-graph-canvas-release.log`, session59563 actual exit0. Canvas1/runtime16/Graph1/runtime5=23PASS. Graph120nodes/119edges·5warmup100samples p955.700ms<300, Canvas2000/4000·5warmup30samples·250/500limits p950.171ms<300. Host macOS27.0.1/26A434 arm64/rustc1.94.0 release/serial. 측정 source는 실행 중·종료9b11d211a3ea5b32f8e7d6b4b51a9c8eece70eaa048ec8f26df85b9cfe2a18ce/1444files 동일이며 이후 source index 문서만 추가했다. 기존 freshness unused warning은 별도 보존한다.
- 다음: task063 QuickCapture 기존 release 성능·직접 runtime 인수. 전체 A4의 REST·필수 package/topology·최신 package/restart·문서/자원 인수는 미완료다.
