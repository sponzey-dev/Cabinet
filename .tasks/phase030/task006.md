# 작업 006: Journal recovery candidate의 filename identity 검증
Status: Completed

## 목표
- [x] Phase 1B/A1: 유효한 다른 journal record가 operation filename에 있으면 restore/attachment candidate discovery가 CorruptedJournal로 실패하고 복구 후보를 중복·잘못 반환하지 않는다.
- 인수 기준: same-Mac synthetic에서 두 committed operation의 record bytes를 한쪽으로 복사한다. 두 scan 경로 모두 corruption/no-write가 PASS. 정상 current operation load와 stable ordered/limited recovery 조회 유지.

## 범위
- LocalDocumentOperationJournal의 두 discovery decoder에서 실제 filename과 decoded operation identity를 exact 비교한다. 같은 source/test/index와 직접 restore/attachment/projection/backup 소비자를 검증한다.
- 제외: bounds/pagination/directory sync/readback, OS lock/port/schema/config/log, 성능 최적화 및 삭제 활성화.

## 검증
- [x] RED: restore/attachment에서 중복 operation candidate 반환 실제 실패.
- [x] GREEN: 기존 record_path encoding 재사용, 두 scan 경로에 exact identity guard. Direct adapter3 suites49 PASS.
- [x] REVIEW: 직접 read의 existing identity 검증 및 authoritative reload/lease 유지. 변경은 두 scan의 path 비교뿐이며 일반 load/lock/version/current write 순서는 바꾸지 않았다.
- [x] 회귀: Direct60 PASS와 Native96 PASS, journal/restore/attachment/projection/backup/공유 왕복.

## 결과
- RED82888 exit101/0 PASS/2 FAIL/19 filtered (`/tmp/cabinet-journal-candidate-identity-red.log`): committed restore와 attachment가 각각 같은 first operation을 두 번 후보로 반환했다. 두 파일은 valid schema였으며 checksum/JSON 손상 검증으로 대신 검출할 수 없다.
- 최소 구현: 두 scan의 decoded ID를 기존 record_path로 계산해 실제 path와 exact 비교하고 filter/state 판정 전에 CorruptedJournal로 거부한다. 직접 load의 existing expected-ID 검증, OS lock, bounds/limit/schema/Root→Doc는 그대로 유지한다.
- Journal source SHA256 `2c5c71ef1bcaf3c22122f7213b1c05ce328585d4b17e0d9f77ef77127144222c`, test `93758e078d79e074cfd0ed92a5de10b7b8981bbead7a445a2ac774f42dee34cd`. Direct3 suites51288(`/tmp/cabinet-journal-candidate-identity-green.log`) 실행 중. Shared restore scan에는 committed/claimed/recoverable 결과를 모두 검증하고 discovery 이후 별도 Root→Doc exact reload 계약을 유지한다.
- 다음: 실제 소비자인 restore projection recovery와 attachment startup를 검증한다. Advisory limit가 다음 page까지 인증한다는 주장은 하지 않는다.
- Direct51288 exit0/49 PASS/3 summaries/ignored·filtered0/warnings0: Journal21/restore19/attachment9. Native7 suites79263(`/tmp/cabinet-journal-candidate-identity-native.log`) 및 direct restore projection recovery(`/tmp/cabinet-journal-candidate-identity-recovery.log`) 실행 중. 기존 Debug target 재사용, source2c5c71ef 고정, 최신 whole adapter gate 미실행.
- Direct recovery99196 exit0/11 PASS/ignored·filtered0/warnings0: 실제 claimed/recoverable/committed restore startup·projection 소비자 회귀 PASS. Direct 합계60 PASS/4 suites. Native79263는 실제 child document_attachment_mutation까지 진행을 확인했으며 종료 전 source 고정/task In Progress 유지한다. `git diff --check` PASS.
- 최종 Native79263 exit0/96 PASS/7 summaries/ignored·filtered0/warnings0 (`/tmp/cabinet-journal-candidate-identity-native.log`): backup5+6/mutation17/attachment17/repair12/projection38/공유왕복1. Journal2c5c71ef/test93758e07 source 일치, no-write/정상 ordered candidates/실제 startup consumer PASS. Diff-check PASS, 기존 Debug target 재사용. Source/schema/port/OS lock/권한 경계는 유지했고 scope 밖 수정 없음. 전체 writer/성능/앱 인증은 미완료다.
