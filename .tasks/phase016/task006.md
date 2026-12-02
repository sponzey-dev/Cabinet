# 작업 006: 복원 재시도·부분 실패 복구
Status: Completed

## 목표와 범위
- [x] 같은 restore operation 재시도는 동일하게 완료되고 version을 중복 append하지 않는다.
- [x] restore 중간 failure는 current/history를 불일치하게 성공 처리하지 않고 `RecoveryRequired` journal/status를 남긴다.
- [x] 재시작 repair 후 current/title/Home·Graph/search projection이 동일한 current version을 가리키고 operation replay는 idempotent하다.
- 제외: asset 복원 전반의 failure matrix, 지원 밖 backup format, user app-data/Keychain, 시각 UI 변경.

## 방법 선택
- 현재 순간: expected-current restore guard·new-version append·stale conflict no-write는 focused usecase/native/desktop tests에서 확인되었다. 남은 risk는 commit 이후 projection/journal 단계의 partial failure와 재시도다.
- 대상 언어·실행 단위: restore revision usecase, journal adapter/runtime, `DesktopDocumentAuthoringRuntime` 및 process-restart recovery tests.
- 지배적 위험: 첫 attempt의 version/current 반영과 derived projection 상태가 갈라져 중복 history나 과거 current 손실을 유발하는 것.
- 선택한 방법론·패턴: TDD failure injection; operation identity/state transition을 유지하고 최소 경계만 수정한다.
- 검증 근거·종료 기준: injected failure, restart repair, same-operation replay 뒤 exactly-one appended version, previous versions retained, current/body/title and derived projections agree.

## 검증
- [x] BASELINE: adapter restore runtime 15, projection recovery 6, operation journal 8, native authoring runtime 18 tests passed.
- [x] RED/contract assessment: same-operation replay, no duplicate commit, RecoveryRequired journal, crash-window startup repair and newer-current protection were already covered at adapter/runtime boundaries.
- [x] GREEN: same-current-source release package smoke passed `initial,restart,preservation,preservation_restart,rest`; restore/version/assets/projections were read back after a distinct process. No production changes were required.
- [x] REFACTOR: Not required.
- [x] DOCS: Phase 2 completion evidence and exact receipt were synchronized to plan, PROJECT, README, ROADMAP, SCHEDULE and MVP_RELEASE.
- [x] REVIEW: exactly-once version append/replay, previous current/history protection, operation identity, nonterminal repair and synthetic-only data boundary verified.

## 결과
- 변경: no production behavior change; completed the restore recovery/idempotency evidence chain and fresh receipt-bound current-source package run.
- 테스트: adapter restore 15/15, projection recovery 6/6, journal 8/8, native authoring runtime 18/18 PASS. Fresh unsigned arm64 receipt same-probe `initial,restart,preservation,preservation_restart,rest` PASS.
- 문서: `.tasks/task006-phase2-final-receipt.json`, `.tasks/plan.md` Phase 2, PROJECT/README/ROADMAP/SCHEDULE/MVP_RELEASE synchronized.
- 위험/다음: Phase 2 feature contract is complete for this local synthetic scope; proceed to Phase 3 attachment lifecycle. This is not a final RC, human GUI, clean-machine or full-workspace claim.
