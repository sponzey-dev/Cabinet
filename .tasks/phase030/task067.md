# 작업 067: 기존 Graph/Canvas presentation 성능 인수
Status: Completed

## 목표
- [x] Phase4/A4·기존 desktop 성능 gate: Global Graph1000docs/10pages·50samples p95<300ms와 Canvas2000nodes/4000edges·20warmup200samples React-tree preparation p95<300ms 및 visible viewport250nodes/≤500edges를 유지한다. Empty/pagination omission 또는 samples/budget 축소는 FAIL이다.

## 범위
- `global_graph_completion_performance_tests.ts`, `canvas_render_performance_tests.ts`의 기존 fixture/result guard와 직접 소비자. 필요 시 test guard만 보강하며 actual product FAIL 전 production 변경 없음.
- 제외: injected Graph pages/React-tree preparation을 실제 WebView frame time/force layout/packaged topology로 인증하지 않는다. 최신 unsigned package·actual initial/restart·문서/자원 인수는 후속 필수다.

## 검증
- [x] Graph10cursor requests/unique1000nodes/labels/navigation 및 Canvas measured tree의 populated markup·overlap edges>0 guard 보강. 기존 fixture/sample/budget 유지. Graph 검사 일부는 기존 timer 밖, Canvas markup은 측정 후 검사로 tree-preparation을 DOM timing으로 바꾸지 않는다.
- [x] `node --experimental-strip-types --test --test-concurrency=1 apps/desktop/tests/global_graph_completion_performance_tests.ts apps/desktop/tests/canvas_render_performance_tests.ts` session71877 actual exit0/3PASS/0skip, Graph p950.589ms<300/Canvas4.526ms<300.
- [x] Graph controller/Canvas viewport/React exploration 직접3files exit0/62PASS/0skip. test/직접 index만 변경, production 변경 없음·`git diff --check` PASS.

## 결과
- 선행: task066 actual P1 latency12scenarios/max2·0ms within150/1000 budgets와 aggregate3PASS. Source62bde5a3317466681341b44f604ab1cff344d39b9ff134b47dd06d4156daa58d/1444files 동일. 기존 task065 scoped query/diff 증거와 과거 실패 유지.
- 자원: 현재 source/test outputs만 사용·binary copies/Docker 없음·자체 Cargo와 GUI 중첩 금지. Synthetic only; package profiles 예외는 A4 후 정리.
- 검증: `/tmp/cabinet-presentation-performance-latest.log`3PASS와 `/tmp/cabinet-presentation-consumers-latest.log`62PASS. Source 실행 전·종료111baa12f2ea8fa5d8655c43452e9b0abb71fc41ab303acb828083b72f519142/1444files 동일. Host macOS27.0.1/26A434 arm64/Node26.0.0·serial. Injected pages/Node React-tree evidence로 actual WebView/frame/layout/package를 인증하지 않는다. Disk fixture/binary copies/Docker 없음.
- 다음: task068 unsigned runner의 기존 산출물 보존·실패 복구 계약을 TDD로 보완한 뒤 최신 app/DMG·topology·initial/restart·문서/자원 인수. A4 전체 미완료.
