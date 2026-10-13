# 작업 001: 복원 handoff 검증 마감
Status: Completed

## 목표
- [x] plan Phase 1의 미종결 전체 core 회귀와 직접 경계 review를 완료한다.

## 범위
- 보관 phase028/task003의 구현·RED·집중 회귀를 source identity로 승계하고 전체 usecases8122의 terminal 결과를 확인한다.
- ConfirmBackupRestoreUsecase, WorkspaceRestoreHandoff, durable queue publisher, Native confirm/run/worker의 실제 순서·identity·lease·실패 status를 review한다.
- 제외: import/삭제 action/앱 인증, unrelated dirty 수정, 자동 commit. 새 실패가 있으면 해당 경계의 RED와 최소 수정만 포함한다.

## 검증
- [x] 기존 실제 RED/집중 GREEN은 phase028/task003에 귀속한다. 네 production 파일 SHA256가 보관 기록과 일치한다.
- [x] 공유 계약 전체 usecase 회귀: 606 PASS/exit0, failed/ignored/filtered0, 136 executable targets+doc tests(137 summaries), warnings/errors0.
- [x] REVIEW: same-root admission→reopen→durable enqueue/readback→finalize, worker 별도 admission, 실패 성공 오보고 방지와 직접 소비자 검증.
- [x] 문서/source index의 완료/미확인 설명을 맞췄고 git diff --check PASS. 활성 plan/task와 주요 5문서의 local link 검사 7파일 missing0/exit0.

## 결과
- 최종 검증: core full session8122 terminal exit0, `/tmp/cabinet-task003-full-usecases.log` 606 PASS; 네 production SHA256가 보관 기록과 여전히 동일하다. Live 동안 0bytes였던 로그가 terminal 후 77458bytes로 공개됐다. 재시작/skip 없이 동일 실행을 마감했다.
- 승계: core12/adapter63/Native51/TS35 terminal PASS는 보관 source의 집중 근거다. 현재 네 production SHA256가 보관 기록과 동일하다.
- 변경: 작업/상태 문서만 생성; 소스 frozen.
- Review: common handoff는 exact workspace/operation을 받고 Native private adapter가 callback 전 identity를 검사한다. Guard가 confirm 전체에 남고 worker는 함수 반환 뒤 guarded run_once/reconcile로 실행된다. Queue 새 write와 AlreadyExists replay 모두 parent sync/readback을 수행한다. Handoff 실패는 no finalize/RecoveryRequired, 상태 저장 실패도 ok=false로 전달한다. Core/port에 framework/fs/env/임시 debug 의존 없음. 실제 Native 경쟁 workspace/store 배제·Reopening 관찰·실패 rollback·redirect 보존 테스트와 core 순서/실패 계약을 확인했다.
- 로그 재확인: core12·adapter63·Native51은 실패/ignored/filtered 0; TS35는 fail/cancelled/skipped/todo 0이다. 전체 core 종료 전 scoped 완료는 보류한다.
- Source index: adapter/Native의 과거 task015/003 pending 설명을 실제 구현·phase028 증거/활성 task001로 정정했다. 코드·테스트는 변경하지 않았다.
- Phase 2 준비 근거(read-only): DurableAssetMetadataCatalog::remove_import_owned는 schema3의 operation ID만 확인하고 BackupPackage/Restore target slot은 assets/metadata를 통째로 보존/복원한다. 기존 real-adapter 테스트는 restart/archive/reimport 소유권만 다루며 restored old owner는 없다. 다음 RED는 실제 backup/restore 후 old operation cleanup이 metadata를 보존하는지 확인해야 한다. 아직 결함 확정/기능 변경은 아니다.
- 완료 판단: 전체 core606 및 직접 core12/adapter63/Native51/TS35, 경계 review와 링크/diff check로 plan Phase 1 scoped 인수 충족. 최신 앱·전체 writer·삭제 기능 완료는 아니다.
- 다음: task002에서 restored old import cleanup 권한의 실제 adapter RED부터 진행한다.
