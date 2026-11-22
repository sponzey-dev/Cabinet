# 작업 073: 최신 동일 artifact packaged topology scale gate
Status: Completed

## 목표
- [x] Phase4/A4: receipt-bound 실제 macOS WebView1k/5k/10k gate·same identity/pre-post receipt·actual terminal PASS. Presentation fixture와 residentBytes proxy의 명시적 측정 경계를 유지한다.
- 인수 기준: topology_scale_budget=passed, profile_count=3/finding_count=0, source/app identity 일치, actual exit0, pre/post receipt PASS. 실패 finding/timeout은 보존하고 기준을 낮추지 않는다.

## 범위
- 기존 앱 `--packaged-ui-scale-smoke <owned synthetic profile> <receipt sourceFingerprint> <receipt appDigest>`만 실행. 재빌드/소스 변경/새 UI·API 없음. 같은 package를 다음 app workflow에서도 사용한다.
- 기존 budget 그대로: mapping/query p95≤300ms, browser-ready/initial-layout≤3000ms, editor input≤100ms, hover/pan/settings p95·resize max≤50ms, sample30/route20/resize20/memory sample20, peak128MiB/retained32MiB.
- 측정 경계: query는 presentation fixture reducer이며 Native 검색 성능이 아니다. Heap-named fields는 기존 Native residentBytes provider의 delta proxy이므로 JS heap/WebKit subprocess 전체 memory 인증으로 확대하지 않는다. 원래 gate와 수치·fixture는 변경하지 않는다.
- 제외: signing/notarization/타 컴퓨터/사람 GUI/OS 안정성, 아직 별도 필수인 실제 initial/restart·삭제 중단 복구 인수.

## 검증
- [x] 동일 receipt verifier precheck PASS·자체 Cargo 종료/GUI 미중첩·fresh owned synthetic profile1개 생성.
- [x] Session99690 actual exit0·app84740 종료. `/tmp/cabinet-latest-packaged-topology-scale.log`: topology_scale_budget=passed/profile_count=3/finding_count=0/topology_process_exit=0. Sourcebb3487c739e402d1045acedcfd4202896eba76bd0962dcec362d818d7c257733/appcd364deacb2800c640d17c7aea61abd5ed267a7535f75b9341a2c1a0a12ad9bd가 receipt와 일치했다. Original budget/sample/profile 조건을 바꾸지 않았다.
- [x] Pre/post receipt readback PASS·종료 후 sourcebb3487c7…/1444files 동일. 성공 profile의 plain directory·canonical exact ownership을 확인한 뒤 삭제하고 ENOENT readback PASS. 테스트 데이터1개 profile만 폐기했으며 실사용 경로/다른 자원은 건드리지 않았다. `git diff --check` PASS.

## 결과
- 선행: task072 실제 최신 unsigned build/DMG identity/readback PASS; sourcebb3487c7…/1444, appcd364dea…, DMG634d1b95…. Rust/TS·release 성능 근거는 해당 task scope로 유지한다.
- 자원: 기존 fixed arm64 bundle을 직접 실행, 새 binary copy/output tree 없음. Same-Mac synthetic only·own Cargo 종료 후 GUI 실행.
- 실행: session99690/actual app84740을 same receipt precheck 후 bounded execFile로 실행했다. Log `/tmp/cabinet-latest-packaged-topology-scale.log`, owned profile `/tmp/cabinet-topology-scale-smoke.sn3RV8`. Source/app identity는 task072 receipt값을 정확히 인자로 전달한다. App terminal/marker/findings/postcheck는 아직 미확인이며 source 수정/GUI-Cargo 중첩 없음.
- 보존: 실패 시 해당 synthetic profile1개를 원인·readback 확인까지만 보존하며 성공 후 바로 정리한다. 새 바이너리/패키지 copy는 없다.
- 최종 판정: 실제 packaged gate PASS로 task073 Completed. 위 launch 상태는 종료 전 관측이다. Native storage query/JS heap·WebKit 전체 memory/host 안정성·사람 GUI 인증으로 확대하지 않는다. 수치 원문은 출력하지 않는 기존 validator handoff이며 0 findings가 기존 모든 budget 판정의 통과 근거다.
- 다음: task074 동일 artifact initial/restart/preservation/REST probe. 이후 최신 asset 원본 삭제 중단/재시도와 문서/자원 인수. A4 전체 미완료.
