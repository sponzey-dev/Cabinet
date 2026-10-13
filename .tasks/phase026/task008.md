# 작업 008: constructor와 시작 migration의 공통 mutation 보호
Status: In Progress

## 목표와 범위
- [ ] Authoring/projection constructor의 revision-number migration이 common authority·complete reservation 검증 전에 저장소를 변경하지 않는다.
- [ ] 앱 시작 store migration의 staging/publication이 같은 보호를 사용하고 busy/reserved/corrupt 시 원본/current/history를 보존하며 재시도한다.
- 제외: Canvas/Search/backup writer, 삭제 runtime/Assets, 신규 API/UI, 다른 컴퓨터와 package 인증.

## 방법 선택
- 현재 순간: store/journal 배타 gate와 shared workspace gate, protected constructor migration·warm read-only bootstrap을 구현했다. 집중 adapter32/Native111 PASS(exit0); full adapter와 최종 검토가 남았다.
- 대상 언어·실행 단위: Rust local migration adapter와 Native composition, synthetic legacy/current stores.
- 지배적 위험: 시작 시 revision metadata/staged tree가 예약·동시 writer를 우회하거나 current/history를 덮어쓰는 것.
- 선택한 방법론·패턴: actual Root contention·pending reservation·malformed namespace no-write RED부터 시작; scoped migration boundary와 borrowed authority, read-only discovery와 protected authoritative reload.
- 종료 기준: clean/legacy/restart baseline 보존, Root 충돌·예약/손상 no-write, release/resolve 뒤 동일 migration 재시도, constructor·main 실제 wiring과 영향 regression terminal PASS.

## 검증
- [x] RED: store Root/예약/손상3, undiscovered writer1, constructor3, warm read-only restart2의 실제 assertion failure/exit101을 확인했다.
- [x] GREEN: exclusive store/journal guards·complete reservation admission·constructor no-write defer/retry·warm read-only recovery availability; 집중32/Native111 PASS.
- [ ] REFACTOR: 필요한 작은 정리와 영향 회귀만 수행.
- [x] DOCS: migration/authority public contract·source indexes·major5·plan/context/state, path/hash/크기 검사 완료; terminal 결과는 후속 반영한다.
- [ ] REVIEW: namespace·scope·guard 순서·partial/restart·설정/로그·diff-check.

## 결과
- 변경: 정상 writer는 shared store gate→workspace exclusive→Doc를 사용한다. Whole-store migration은 exclusive store+journal gate를 효과 종료까지 보유하고 global records를 bounded complete 검증한다. Main의 기존 execute 경로도 보호되며 private/canonical constructor revision writes를 연결했다. 경합/예약은 metadata no-write 유예, 손상은 명시적 오류, release/완료 뒤 재구성은 실제 전환을 재시도한다.
- 재시작: 이미 완료된 marker 또는 양쪽 canonical roots를 검증한 warm bootstrap은 읽기 전용이다. 예약이 있는 restart를 차단해 deletion recovery 진입을 막지 않으며 어떤 새 migration write도 승인하지 않는다. 실제 초기화/전환과 구분한다.
- RED 근거: 최초 store3 cabinet-migration-authority-red.tQigHdSDDc; undiscovered1 cabinet-migration-global-scope-red.6yHG1aMNNl; constructor3 cabinet-constructor-authority-red.ZTyAX9BRbY; warm restart2 cabinet-store-startup-noop-red.anuviClNkF. 모두 assertion FAIL/exit101이며 fixture compile 오류는 RED로 세지 않는다.
- 집중 adapter: journal13+migration10+claim9=32 PASS/failed0/ignored1/exit0/warnings0, cabinet-store-authority-contract-final.FBHo9N1oHF; ignored는 부모 subprocess helper. Foreign proof/invalid limit·raw journal writer exclusion·terminal/corrupt record·multi-workspace concurrency·process release·empty/corrupt namespace 포함.
- Native: authoring41+attachment14+mutation17+migration9+Inbox5+projection9+capture15+roundtrip1=111 PASS/failed0/ignored0/exit0/warnings0. `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml` 위8 targets, `--locked --offline -- --skip durable_quick_capture_success_p95_is_within_three_hundred_milliseconds`; 성능1 제외. Log cabinet-task008-native-regression.xt86zRgYiT. Private/canonical roots·defer/retry·legacy restart 보존을 검증했다.
- 문서: module/public/source indexes·major5·plan와 task/state/context를 실제 gate/32·111 근거로 동기화했다. Index3개 exact147 paths/missing0/duplicates0·diff-check PASS, plan11742자/100줄과 context hash valid. task007의491을 최신 package 결과로 쓰지 않는다.
- 전체 adapter: `cargo test -p cabinet-adapters --locked --offline`, session67248/PID26725 실행 중, log cabinet-task008-adapters-all.tQ2pMm9Znn. 최종 종료 미확인으로 PASS/완료에 합산하지 않는다.
- 다음: full adapter·boundaries/diff/index 최종 검사 후 완료 판정. 전체 writer·삭제 runtime/Assets·최신 app/DMG 목표는 여전히 미완료다.
