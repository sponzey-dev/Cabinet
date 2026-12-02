# 작업 014: 일관된 개인 로컬 backup snapshot
Status: Completed

## 목표
- [x] 실제 backup snapshot이 같은-root workspace authority를 discovery부터 package publication/readback까지 유지한다. 현재 writer 경합과 관련 삭제 예약은 package/staging 효과 전에 거부한다.
- [x] Native 직접 create와 operation worker 및 실제 package adapter가 같은 경계를 사용하며 현재 문서/Canvas/metadata/원본/association/history snapshot을 섞어 읽지 않는다.

## 범위
- Native DesktopBackupRecoveryRuntime::create/run_operation, 기존 LocalBackupPackageStore::build_package와 직접 테스트·index·주요 문서.
- 먼저 기존 admission 확장 지점을 확인하고 실제 RED로 entry 우회를 검증한다. Core state machine·port·기존 package schema를 유지하고, 필요한 retained proof의 직접 조립만 추가한다.
- 구현 경계: 기존 package adapter에 exact issuing LocalWorkspaceMutationClaim/Root guard를 차용하는 좁은 port view를 추가한다. 기본 build는 동일 WorkspaceSnapshot guard를 직접 소유하고, Native create/run_operation은 admission을 core journal 전이 전에 확보한 뒤 그 view를 주입해 중첩 claim 없이 publication/readback까지 유지한다. Source/package parent namespace preflight와 실제 manifest/payload readback을 기존 helper로 수행한다. Workspace별 source만 복사하므로 다른 workspace 예약은 전역 차단하지 않는다.
- 제외: restore/apply 및 import compensation owner 무효화(후속 작업), 삭제 action·UI·새 API/schema·앱/package·전체 성능 인증.

## 검증
- [x] RED: Root 경합 중 Native snapshot이 Ready/package를 출판. session4534 FAILED1/exit101(`/tmp/cabinet-backup-snapshot-root-busy-red.log`). Compile 실패가 아닌 실제 package manifest/출판 확인.
- [x] GREEN: 보호된 complete snapshot, 경합/예약/corrupt/redirect no-publication 및 release retry; adapter 직접 consumer와 operation worker 회귀.
- [x] REVIEW: 같은 origin·lease 수명·읽기/쓰기 경계·정책·직접 영향 테스트·문서 일치.

## 결과
- 발견: Native create/run_operation과 selected package build는 workspace claim 없이 discovery/staging/copy/rename한다. Source class는 workspace별 current/history/Canvas/asset metadata/objects/associations/inbox이며 Graph/Search는 rebuild metadata만 기록한다.
- 테스트: final focused adapter16 session3936(`/tmp/cabinet-backup-snapshot-final-focused.log`), Native5 session36099(`/tmp/cabinet-backup-snapshot-final-native-focused.log`) terminal PASS. 직접 영향 adapter31 session16189(`/tmp/cabinet-backup-snapshot-adapter-final.log`), Native15 session48454(`/tmp/cabinet-backup-snapshot-native-final.log`), core23 session3098(`/tmp/cabinet-backup-snapshot-core-impact.log`)도 terminal PASS. 모두failed0/warnings0/exit0. Source index3 missing0/duplicate0, 전체 diff check PASS.
- 검토: public adapter view의 exact issuing origin·foreign store/workspace·scope 재검증 계약 테스트를 추가했다. Domain/usecase/port/schema 변경, env/설정/새 log·제품 API/광범위 리팩터링 없음. Native/기존 package adapter와 직접 tests/index/주요 문서만 변경했다. 현재 문서 읽기는 backup 중에도 기존 300ms fixture budget을 통과했으나 별도 전체 성능/app 인증이 아니다. Restore/apply 미참여 경계와 old import owner 무효화는 아직 남아 전체 backup/writer 완료로 승격하지 않는다.
- 다음: task015 restore apply/rollback/recovery의 retained authority·handoff 보호. Old import compensation owner publication 검증도 후속으로 완료해야 Phase2를 닫을 수 있다.
