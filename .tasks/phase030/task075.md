# 작업 075: focus-wait 동일 artifact topology scale 인수
Status: Completed

## 목표
- [x] Phase4/A4: task074 최신 receipt-bound 실제 WebView1k/5k/10k gate의 original 조건·identity·actual terminal PASS를 확인한다.
- 인수 기준: topology_scale_budget=passed/profile_count=3/finding_count=0/actual exit0, source/app identity와 pre/post receipt PASS. 원래 실패·timeout은 FAIL이며 이전 task073 결과로 대체하지 않는다.

## 범위
- 기존 fixed app의 `--packaged-ui-scale-smoke <owned synthetic profile> <receipt source> <receipt app>`만 사용한다. 코드/새 UI/API/재빌드/새 binary copy 없음.
- Original mapping/query p95≤300ms, ready/layout≤3000ms, editor≤100ms, hover/pan/settings p95·resize max≤50ms; sample30/route20/resize20/memory20, peak128MiB/retained32MiB 유지.
- Query는 presentation fixture reducer, heap fields는 native residentBytes delta proxy다. Native query/JS heap/WebKit subprocess 전체 메모리 인증으로 확대하지 않는다.
- 제외: production/remote/MCP/서명/사람 GUI/host stability. 실패 profile은 원인 확인까지 보존, 성공 profile은 exact ownership 검증 뒤 정리한다.

## 검증
- [x] Same receipt precheck·own Cargo/app 없음 확인→fresh owned profile1개·bounded execFile timeout300s/maxBuffer2MiB/SIGKILL own child.
- [x] Session55675 actual exit0/topology_scale_budget=passed/profile_count=3/finding_count=0·exact source/app markers, `.tasks/task075-topology-scale.log`.
- [x] Post receipt/source PASS, own app/mount/staging 없음·owned profile 정리/ENOENT readback·diff check PASS.
- 동작 변경 없으므로 새 RED는 불필요하다. Source8ec79610…/1445의 전체TS1134PASS/직접83PASS·task074 공식5stage PASS를 승계한다.

## 결과
- 변경: 없음, 기존 artifact의 추가 실제 인수.
- 테스트: actual WebView gate PASS. Source8ec79610fd570a93650a636000f699e4c635c57b2fb9ec7ef242218035c51d18/1445/appa42c9bc7869adfa36b55e6145ad0b8aa7bb0c9b16d1cd70aa950bdc505834b85·task074 receipt와 동일. `/tmp/cabinet-topology-scale-smoke.aJpI0P`의 plain directory/canonical ownership을 검증하고 synthetic profile1개만 삭제했다. 원래 sample/budget은 유지했다.
- 위험: host 부하는 기록하고 기존 budget은 완화하지 않는다. Passing은 해당 gate scope에 한정한다.
- 다음: task076 최신 original deletion/retry actual 저장 결과·restart 인수, 이후 주요5문서 정합성/자원 인수. A4 전체 미완료.
