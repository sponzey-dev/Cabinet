# 작업 002: 첨부 metadata 보상 실패의 durable recovery
Status: Completed

## 목표와 범위
- [x] definite no-commit link failure 뒤 새 metadata 제거에 실패하면 operation을 terminal `LinkFailed`로 가장하지 않고 retryable cleanup 상태를 저장한다.
- [x] app restart/startup recovery 또는 같은 operation 재시도가 metadata cleanup을 idempotently 완료하고 최종 실패 결과로 수렴한다.
- [x] 복구 직전 다른 문서 참조가 생긴 metadata는 삭제하지 않고, association 조회 오류 시 operation을 retryable 상태로 유지한다.
- [x] 이 cleanup 경로는 post-commit association `RecoveryRequired`와 분리되고 document revision/association을 만들거나 중복하지 않는다.
- 제외: post-commit association repair/resume(후속 task), 전체 staging/publishing failure matrix, UI redesign, 실제 사용자 파일/Keychain.

## 방법 선택
- 현재 순간: definite no-commit 오류에서 `metadata.remove`가 실패하면 usecase가 `LinkFailed` terminal로 기록할 수 있다. import state는 adapter에 durable 저장되므로 recovery intent가 필요하다.
- 대상 언어·실행 단위: Rust domain state transition, import usecase/recovery coordinator, durable operation repository, desktop startup composition/runtime tests.
- 지배적 위험: 보상 실패 후 metadata가 남았는데 operation은 끝났다고 오인되거나, 복구가 공유 metadata/문서 association을 삭제하는 것.
- 선택한 방법론·패턴: TDD failure injection; 먼저 cleanup port 실패 상태와 persisted operation을 검사한 뒤 최소 상태/복구 경계를 구현한다.
- 검증 근거·종료 기준: cleanup 실패 상태가 reopen 뒤 읽히고, cleanup 성공 시 새 metadata만 사라지며 operation은 terminal link failure로 수렴하고 revision/association은 불변이다.

## 검증
- [x] RED: metadata remove 실패를 주입해 현재 terminal state/metadata 잔류를 재현하는 usecase test를 추가한다.
- [x] GREEN: recovery intent, durable repository round-trip 및 startup cleanup 경계를 최소 구현한다.
- [x] REFACTOR: recovery action 명칭·transition을 명시적으로 두고 cancel/link-recovery와 혼합하지 않는다.
- [x] DOCS: domain/usecase/adapter/desktop source indexes 및 필요 contract/status 문서를 동기화한다.
- [x] REVIEW: retry idempotency, shared metadata safety, same identity/revision, error code/log privacy와 `git diff --check`를 확인한다.

## 결과
- 변경: metadata remove 실패를 durable `MetadataCleanupRequired`로 보존하고 startup에서 재시도; reference count가 0일 때만 삭제, shared metadata는 보존
- 테스트: usecase 13/13, adapter restart repository 6/6, native asset-import runtime 14/14, targeted desktop TypeScript 51/51 PASS; `git diff --check` PASS
- 문서: domain/usecase/adapter/Tauri/UI source indexes updated; durable wire state and restart retry guidance synchronized
- 위험/다음: startup recovery is retryable after relaunch; post-commit `RecoveryRequired` association resume is task003
