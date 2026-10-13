# 작업 013: 실제 projection repair 실행의 권한·완료 경계
Status: Completed

## 목표
- [x] 실제 repair 실행이 같은 app-root의 retained store/journal authority 아래 수행되고 경합·활성 삭제 예약·foreign runtime에서 operation/queue/projection을 변경하지 않는다.
- [x] current 대상 검증과 guarded worker/reindex·durable operation readback 후에만 성공한다. 오래된 Ready 또는 경합 fallback으로 성공하지 않는다.

## 범위
- Native `DesktopProjectionRepairOperationRuntime::run/transition`, 기존 `DesktopProjectionRuntime` admitted helper와 직접 테스트·source index·주요 문서.
- 실제 상태 조회 IPC는 read-only(`main.rs::get_desktop_projection_repair_status → status`), 실행 IPC는 별도 `run`이다. 상태 조회가 다른 writer를 호출하는지도 직접 감사하고 없는 Graph enqueue를 신설하지 않는다.
- 기존 core repair state machine·queue/claim/journal 계약을 재사용한다. 필요한 작은 helper 정리는 baseline과 별도로 검증한다.
- 제외: backup·삭제 action·새 API/스키마·UI/app/성능 인증.

## 검증
- [x] RED: 준비된 projection의 store exclusive 경합에서 실제 runtime이 Succeeded로 반환. session83848 exit101/FAILED1(`/tmp/cabinet-repair-busy-ready-red.log`).
- [x] GREEN: same-root admission을 effects/readback까지 유지, busy/reserved/corrupt/foreign no-write 및 release retry 검증.
- [x] REVIEW: current authority·완료 readback·설정/로그/계층·직접 영향 회귀·문서/index 일치.

## 결과
- 발견: 기존 `run`은 admission 전에 Start를 기록하고, retryable reindex 실패 시 freshness Ready이면 Succeeded로 전환한다. status IPC는 단순 조회이며 queue mutation이 아니다.
- 테스트: 최신 repair runtime12/transport2 session14471 terminal PASS(`/tmp/cabinet-repair-terminal-final.log`), projection38/Document query1 session91782 PASS(`/tmp/cabinet-repair-final-impact.log`); adapter6 session52453 PASS(`/tmp/cabinet-repair-journal-boundary-final.log`), core4 session34500 PASS(`/tmp/cabinet-repair-core-impact.log`). 모두failed0/warnings0/exit0. Adapter 변경 후 직접 Native journal consumer14 session92921도 PASS. Source index3개의 concrete path missing0/duplicate0, diff check PASS.
- 경계 확장 근거: 기존 DurableProjectionRepairRepository의 redirected namespace를 실제로 읽음. session8848 FAILED1/exit101(`/tmp/cabinet-repair-journal-redirect-red.log`). start/status/transition의 같은 저장 adapter에 namespace·regular-file·64KiB actual read bound·canonical operation identity 검증과 replace identity 보존을 최소 추가했다. 신규 API/형식이 아닌 직접 영향 경계이며 task012의 기존 directory 검증 helper를 재사용한다. Adapter6 session64367 terminal PASS/failed0/warnings0/exit0(`/tmp/cabinet-repair-journal-boundary-green.log`); Native 소비자 session65008 terminal14 PASS.
- 추가 RED: old Ready가 남은 selected index의 실제 document row를 제거한 뒤 repair가 Succeeded지만 검색 결과0. session70485 FAILED1/exit101(`/tmp/cabinet-repair-old-ready-actual-red.log`). 초기 두 compile 실패는 acceptance evidence가 아니다. 명시적 repair는 기존 Ready fast-path와 경합 fallback을 제거하고 같은 admission 아래 reset/publish를 실제로 실행해야 한다.
- 다중 batch RED: batch limit2에서 세 projection kind 중 하나가 남은 정상 미완료를 FailedFatal로 표시. session52930 FAILED1/exit101(`/tmp/cabinet-repair-small-batches-red.log`); 같은 source 전체 repair session80752는10 PASS/동일1 FAIL. 세 kind의 bounded drain 뒤 Ready를 검사하며 더 큰 backlog/무진행은 retryable로 남긴다.
- 검토: 추가 설정/env/제품 API/schema/log/Domain I/O 없음. 변경은 Native repair/admitted reindex, 기존 repair journal adapter와 직접 tests/index/주요 문서에 한정한다. 전역 worker 때문에 whole-store admission을 쓰며 current Doc guard는 worker가 동일 proof 아래 재획득하도록 preflight 뒤 해제한다. 실제 상태 IPC는 read-only이고 가상의 Graph enqueue를 신설하지 않았다. Backlog는 retryable, 실제 Failed freshness는 fatal로 구분한다. 전체 writer/app/성능 인증은 아니다.
- 다음: task014 backup snapshot 보호. apply/old import owner 무효화는 별도 후속 경계.
