# 작업 004: Document operation journal 경로 보호
Status: Completed

## 목표
- [x] Phase 1B/A1: journal root/부모/record redirect와 비정상 leaf에서 load/claim/complete 및 restore/attachment discovery가 typed corruption으로 실패하고 foreign record bytes를 읽거나 변경하지 않는다. Redirected empty source를 missing/empty로 보고하지 않는다.
- 인수 기준: same-Mac synthetic root/parent/leaf symlink와 directory leaf; corruption 및 foreign bytes/redirect 보존 PASS. 정상 missing/first-run/expected identity와 recovery scan의 기존 범위·limit 및 stable operation OS lock 계약 유지.

## 범위
- local_document_operation_journal.rs와 직접 tests/source index. 기존 directory validator 재사용, raw record read/write 및 두 candidate scan 경로만 보호한다.
- 직접 adapter journal/create/update/restore/attachment와 Native document mutation/attachment/backup 소비자 회귀. Native Capture/import도 canonical revision commit을 통해 journal을 소비하므로 migration/Canvas/projection과 함께 직접 회귀에 포함한다. 관련 없는 UI/API는 변경하지 않는다.
- 제외: bounded record/discovery, pagination, directory sync/exact durable readback, OS lock 정책 변경, port/schema/config/log/삭제 활성화.

## 검증
- [x] RED: redirected record load, redirected empty journal/root, non-regular leaf의 실제 실패.
- [x] GREEN: 같은 adapter 최소 common plain-path validation. Journal19 PASS/ignored·filtered0.
- [x] REVIEW: 두 recovery discovery와 direct record read는 common text reader, write는 같은 preflight를 사용한다. Missing은 정상 plain namespace에서만 None/empty이며 typed mapper·기존 Root→Doc/operation lock 유지.
- [x] 회귀: Journal19/직접 adapter63/OS lock2/Native14 suites232 PASS, source identity/terminal 확인.

## 결과
- RED19169 exit101/15 PASS/4 FAIL/ignored·filtered0 (`/tmp/cabinet-journal-namespace-red.log`): symlink record는 Some, root/empty parent는 None, directory leaf는 StorageUnavailable로 기준 위반을 확인했다.
- GREEN78759 exit0/19 PASS/ignored·filtered0/warnings0 (`/tmp/cabinet-journal-namespace-green.log`). common directory/regular leaf/read helper와 두 scan 매핑만 변경했으며 JSON schema1·OS lock·caller lease·scan limit을 유지했다. Journal SHA256 `0be0b0f89bbc514a13f1ae6743dece1c719de98594f88b36c14a8b1e6cd707b5`, test `576b4aacf0ed8a07f6bb57d6c66bad1bef48121d40382d704877d5ba7b59b5ea`.
- 직접 adapter5 suites16269(`/tmp/cabinet-journal-namespace-direct-consumers.log`) 및 Native7 suites57828(`/tmp/cabinet-journal-namespace-native-consumers.log`) 실행 중. Capture/import source와 Native lib는 이전 완료 source에서 변경하지 않았다. 최신 whole adapter/Phase1 gate는 미완료다.
- Adapter16269 terminal exit0/63 PASS/5 summaries/ignored·filtered0/warnings0. Journal namespace4와 concurrent claims, create/update/restore/attachment 직접 소비자 모두 PASS. Native57828는 document_assets child까지 전진한 것을 확인했으며 timeout/hang으로 재시작하지 않았다.
- Stable OS lock86611 exit0/2 PASS/16 filtered (`/tmp/cabinet-journal-namespace-lock-regression.log`): live owner serialization와 stable empty/inode/redirect rejection 회귀. 필터는 해당 lib tests2만 선택한 것이며 integration suites를 대체하지 않는다.
- Native57828 terminal exit0/103 PASS/7 summaries/ignored·filtered0/warnings0. 작성/current mutation·document assets·attachment mutation·backup operation/recovery·공유 첨부 복원 백업 왕복 PASS. Journal0be0b0f8 source 일치. 추가 실제 consumers7 suites29689(`/tmp/cabinet-journal-namespace-native-remaining.log`): migration/Canvas/projection/repair/Inbox/import/QuickCapture(성능 포함) 재검증 중. 이 종료 전 task는 In Progress 유지한다.
- 최종 Native29689 exit0/129 PASS/7 summaries/ignored·filtered0/warnings0. Import28/Canvas16/migration9/Inbox10/repair12/projection38/Capture16 PASS; capture p95 **277ms**(warmup20/sample200/debug/serial). 두 Native 명령 합계232 PASS/14 suites이며 이전856ms FAIL와278/292ms 결과는 그대로 보존한다. Journal0be0b0f8·import306ec557 identity 일치, Native lib/config/port 변경 없음. 경로 보호 부분 PASS, 전체 writer/성능 안정성/배포 인증은 미완료다. `git diff --check` PASS; 기존 Debug target 재사용, 신규 배포/Docker 자원 없음, synthetic fixture만 사용했다.
- 다음: import record의 요청/파일 identity 일치 검증을 독립 task에서 확인한다. Bounded/durable I/O와 Phase1 최종 gate는 계속 남아 있다.
- 다음: direct terminal 확인 후 migration/Canvas/projection의 같은 journal 소비자와 stable OS lock2 회귀. 검증 중 production source 고정, 이전 실패 로그 보존.
