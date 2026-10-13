# 작업 003: post-commit 첨부 연결의 durable same-operation 복구
Status: Completed

## 목표와 범위
- post-commit/불확실한 attachment link 결과가 `RecoveryRequired`로 보존되는지 확인한다.
- 동일 attachment operation ID로 앱 재시작 후 복구를 재시도할 때 current document version과 association을 중복 생성하지 않는지 검증한다.
- metadata/object 원본과 다른 문서의 참조를 유지하고, durable status와 본문·history·association readback을 대조한다.
- 제외: metadata 보상 cleanup(task002 완료), Graph projection repair, 새 API, 실제 사용자 자료/Keychain, MCP/다른 플랫폼.

## 방법 선택
- 현재 근거: domain/usecase에는 `RecoveryRequired`와 `ResumeLink`가 있고, native runtime은 persisted operation identity를 사용한다. 다만 현재 focused tests에는 uncertain post-commit link failure 뒤 동일 identity로 restart/resume 하는 증거가 부족하다.
- 대상: asset import usecase, revision-guarded desktop linker, durable operation/association/current-version boundaries.
- 위험: 이미 commit된 current version을 재추가하거나 association을 중복 저장하거나, operation이 `Completed`로 오인될 수 있다.
- 방법: 기존 failure-injection port와 격리 filesystem fixture를 우선 재사용한다. 필요한 테스트를 먼저 RED로 추가하고 minimum boundary fix만 수행한다.

## 검증
- [x] RED evidence gap: exact same-operation restart scenario was missing; new filesystem-backed integration assertion was added. It passed against existing production code, so no artificial implementation change was made.
- [x] GREEN: same operation ID replay confirms the durable committed link idempotently and moves the import operation to `Completed`.
- [x] REFACTOR: uncertain commit recovery remains separate from definite no-commit metadata cleanup and uses the existing guarded linker journal.
- [x] DOCS: Tauri runtime test source index documents post-commit same-operation restart coverage.
- [x] REVIEW: restart-safe version count, association count, asset identity and durable operation state plus `git diff --check` were verified.

## 결과
- 변경: existing implementation verified; added a durable restart regression test without production behavior changes
- 테스트: native asset-import runtime 15/15 PASS; usecase 8/8 and adapter repository 6/6 previously PASS; targeted UI contract 51/51 PASS
- 문서: Tauri runtime test index updated
- 위험/다음: Phase 1 shared-asset unlink preservation and remaining failure matrix are reviewed by task004
