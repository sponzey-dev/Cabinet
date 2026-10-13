# 작업 004: Quick Capture common authority와 저장 전 실패 복구
Status: Completed

## 목표와 범위
- [x] Native capture가 draft를 보존하고 Root→Doc lease를 lifecycle/commit/metadata/handoff/readback까지 유지하며 create runtime에 exact borrowed authority를 전달한다.
- [x] receipt 없는 commit failure도 exact operation identity로 복구하고, ambiguous commit 또는 receipt 저장 실패 뒤 재시작 재시도가 canonical 문서/version을 중복 생성하지 않는다.
- 제외: current delete, legacy canonical/migration/import, Canvas/Search/backup writer, 삭제 runtime/UI/package. receipt 있는 post-commit repair는 기존 no-recommit 계약을 유지한다.

## 방법 선택
- 현재 순간: actual Root 충돌 RED2와 fake definite/ambiguous/receipt failure RED3, changed facts adapter RED1 후 scoped Root→Doc·receiptless exact commit retry를 구현했다. 집중 core12/domain6/guard4·Native50·release serial p95300ms PASS; shared 전체 회귀1,407 PASS/failed0/ignored1(exit0, warnings0)로 종료됐다.
- 대상 언어·실행 단위: Rust capture domain/usecase/port·local execution adapter 및 Native composition, fake와 actual synthetic stores.
- 지배적 위험: 새 nested Root, Root busy 이후 재시도 영구 실패, ambiguous commit 중복 append, receipt 없는 상태를 임의 성공/초기화, newer current 덮어쓰기.
- 선택한 방법론·패턴: Root-busy restart no-write/retry 및 no-receipt/ambiguous commit RED; state guard·exact facts/operation·idempotent canonical commit와 borrowed Root→Doc 조립. body/fingerprint 불일치와 stale current는 fail-closed.
- 검증 근거·종료 기준: Root/corrupt scope에서 canonical/lifecycle write를 하지 않고 draft 보존, 같은 요청 재시작 성공·history1, definite/ambiguous commit 및 receipt failure 복구, 이미 receipt 있는 repair는 commit 호출0, newer current/foreign guards 무변경, 기존 capture/Inbox/authoring/mutation/roundtrip와 core 상태 계약 회귀.

## 검증
- [x] RED: actual Root-held capture→restart retry와 fake no-receipt/ambiguous commit failure 및 immutable facts 불일치 재현.
- [x] GREEN: scoped guard, receiptless retry·receipt-bearing no-recommit와 집중 contract/runtime 테스트.
- [x] REFACTOR: capture effect lifetime을 scoped ports로 분리해 nested claim fallback 제거; 별도 무관한 정리는 없음. 집중 회귀 통과.
- [x] DOCS: domain/usecase/port/adapter module·public/index·주요5개·plan/context/state 중간 사실 동기화; changed indexes 320 paths/중복0/누락0 및 diff-check PASS. 공유 회귀 최종 결과도 같은 작업에서 반영했다.
- [x] REVIEW: receipt-bearing retry guard, exact facts/body·obsolete pointer checks, scoped Root→Doc lifetime과 경계/설정/로그를 확인했다. corrupt Native no-lifecycle 및 newer actual-current body 검증을 보강했으며 최종 shared 종료와 changed contract 포함·ignored helper를 확인했다.
- [x] SHARED: Domain213/Port130/UseCase584/Adapter480, 합계1,407 PASS/failed0/ignored1(exit0, warnings0), 344 target/result pairs. 새 capture/advance/actual guard 계약 포함; ignored는 부모가 실행하는 workspace_claim_child다.

## 결과
- 변경: Native private draft 뒤 Root→Doc·complete scope를 검증하고 scoped execution에 exact guards를 전달한다. receipt 없는 Recovery/Committing 상태는 idempotent commit 재시도, receipt 있는 실패/중단은 no-recommit repair다. commit port의 facts/body·stale current 계약과 receipt-bearing retry event 거부를 명시했다.
- 테스트: RED core3(exit101) cabinet-capture-receiptless-red.8QRehczosx; actual Root2 및 changed facts1 RED. GREEN core12 cabinet-capture-core-contract-corrected.CJUX1OOmGc, domain6 cabinet-capture-domain.2upgckAcAD, guard4 cabinet-capture-facts-green.nVO8tQFk9C, Native50 cabinet-capture-native-final.TXmbOXPhmt 모두 exit0. Native 초안 재시도 기대값을 새 계약으로 정정, newer-current fixture는 독립 canonical repair 후 실제 update를 사용했다. 잘못된 target/fixture compile 실패는 PASS로 세지 않는다.
- 문서: source/module/public·주요5개·plan/context/state 중간 사실 일치, 캐시 hash 갱신. ports index의 기존 잘못된 test 상대경로도 실제 파일로 정정했다. 최신 artifact/전체 writer 완료를 주장하지 않는다.
- 성능: release serial p95300ms(20 warmups/200 samples) 1 PASS(exit0), cabinet-capture-release-serial.H3PtaHtC1T; 측정 중 이 프로젝트 다른 테스트를 실행하지 않았다. numeric p95 출력은 없으며 small synthetic gate evidence만 인정한다.
- 전체 회귀: `cargo test -p cabinet-domain -p cabinet-ports -p cabinet-usecases -p cabinet-adapters --locked --offline --jobs 2` -> exit0, 1,407 PASS/failed0/ignored1/warnings0; log cabinet-capture-shared-all.jWNFrEhf2y. 344 target/result 순서 일치와 새 receiptless retry·receipt guard·actual authority tests 포함을 확인했다.
- 추가 검증: Native quick_capture functional 15 PASS/failed0/ignored0/filtered1(exit0), cabinet-capture-final-no-write.RFhp6rIMGh. corrupt reservation no-lifecycle와 obsolete retry 후 actual current body/pointer/history 보존을 확인했다. 기존 Native50의 capture14를 이 최신15로 대체하며 중복 합산하지 않는다. no-version assertion은 실제 LOCAL_DOCUMENT_VERSION_ROOT 상수를 사용한다.
- 위험/다음: Native current delete는 lib.rs:3468에서 Root를 취득하지 않는다. complete current reader는 삭제 current의 남은 physical association을 current 참조로 세지 않으므로 다음 writer task는 Root→Doc와 complete old scope·fan-out/Inbox/pointer 정리의 lease lifetime부터 검증한다. Phase1 나머지 writer와 deletion runtime/Assets/package는 미완료다.
