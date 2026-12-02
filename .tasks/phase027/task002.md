# 작업 002: 첨부 변경 시작 복구의 공통 mutation 보호
Status: Completed

## 목표와 범위
- [x] 첨부 committed projection 복구가 Root→Doc와 complete current/target refs를 검증한 뒤에만 변경한다.
- [x] Native startup Graph handoff까지 같은 authority를 유지하고 busy/reserved/incomplete는 no-write 유예·재시도한다.
- 제외: Canvas/Search/backup 구현, 삭제 action, 신규 API/다른 컴퓨터/앱 인증.

## 방법 선택
- 현재 순간: Root-held RED 후 scoped startup repair 구현, final focused34/Native107/supplemental Native45 및 full adapter510 terminal PASS. 다음은 production 문서 writer 감사.
- 대상 언어·실행 단위: Rust local attachment adapter와 Native composition, synthetic canonical current/history.
- 지배적 위험: startup 복구가 예약된 원본의 참조를 재등장시키거나 잠금 밖 stale handoff를 수행.
- 선택한 방법론·패턴: actual Root-held no-write RED, scoped recovery admission·borrowed handoff, authoritative reload·complete old/new scope.
- 종료 기준: Root/target reservation/corrupt/incomplete no-write·독립 asset·release/retry·stale/deleted current·handoff retry를 actual adapter/Native에서 확인하고 영향 회귀 terminal PASS.

## 검증
- [x] RED: Root-held startup 복구가 stale physical association을 지우는 actual assertion failure1/exit101; log cabinet-attachment-startup-authority-red.ooNdACNwYc.
- [x] GREEN: scoped admission·no-write defer/retry·leased handoff/readback; focused34/Native107/추가Native45와 full adapter510 PASS/exit0.
- [x] REFACTOR: scope dedup/recovery 분리 유지, legacy fixture 준비만 정정. 영향 Native45와 full adapter510 terminal PASS, 생산 대규모 정리 불필요.
- [x] DOCS: adapter/Native source indexes·public recovery 계약·major5·plan/state/context와 실제 terminal 결과 동기화, exact147 paths/missing0/duplicates0·diff-check PASS.
- [x] REVIEW: owned same-root Root→nonblocking Doc, live journal/current와 physical/previous/target scope·required bytes 검사, Ready/pointer/body/title/path readback, leased Graph handoff 확인. Unknown/deleted current no false-empty/resurrection, 환경/로그/API listener 추가 없음; index147/diff-check PASS.

## 결과
- 변경: common Root→Doc·exact journal reload, complete physical/current/old/new scope·Unknown/missing bytes defer, deleted current no resurrection, Ready/body/title/path/pointer readback와 Native Graph handoff를 같은 lease에 연결.
- 테스트: 최종 focused journal15+attachment19=34 PASS/failed0/exit0, log cabinet-attachment-startup-final-focus.tzzx1FaQuW. Native 최초 실행은 synthetic corruption fixture IsADirectory/exit101이며 생산 결함 RED가 아니다. records 경로 정정 후 Native6 suites(import23/attachment16/authoring41/mutation17/projection9/roundtrip1)=107 PASS/failed0/ignored0/exit0/warnings0; session84702/log cabinet-attachment-startup-native-verified.Jq5D1MD174. Full adapter session92642 terminal0/log cabinet-attachment-startup-adapters-all.RmAoiEYhzA는510 PASS/failed0/ignored1/warnings0. 초기33/최종34와 보관/이전 회귀를 중복 합산하지 않는다.
- 추가 영향 검증: Native4 targets 첫 실행은 Assets stale fixture2로 exit101(log cabinet-attachment-startup-callers.Fmk3bfx4Qj). Private version/pointer/current의 explicit Unknown fixture로 정정했다. 정정 중 private pointer/canonical projector StaleRevision과 import compile 오류는 생산 RED가 아니다. 후속 Assets log cabinet-assets-private-legacy-final.Yu53K9Qkj7은14 PASS/2 FAIL: 빈 Doc OS lock 생성과 의도적 corrupt records가 남은 retry 기대를 확인했다. no-write snapshot 전 lock 생성, 비교 후 synthetic corrupt file 제거로 준비 조건만 수정했다. Native4 targets(Assets16/migration9/Inbox5/capture15)=45 PASS/failed0/ignored0/filtered1/exit0/warnings0; session39284/log cabinet-assets-legacy-contracts.FvHlWS7JN2. Capture 성능1은 별도 gate이며 기존 Native107과 scope가 다르다.
- 최종 전체 회귀: `cargo test -p cabinet-adapters --locked --offline` → 510 PASS/failed0/ignored1/109 summaries/exit0/warnings0; session92642 terminal0/log cabinet-attachment-startup-adapters-all.RmAoiEYhzA. ignored workspace_claim_child는 부모 `another_process_holds_the_same_lease_and_process_exit_releases_it`에서 실행됐다. 앞선34/107/45와 중복 합산하지 않는다.
- 문서: adapter/Native source indexes·public recovery contract·major5·plan/state/context에 terminal 결과 동기화. exact147 paths/missing0/duplicates0, diff-check PASS.
- 위험/다음: 첨부 startup 누락은 검증 완료, Phase1은 production 감사가 남아 미완료. Canvas 이후는 Phase2, 삭제 action은 아직 활성화 금지.
