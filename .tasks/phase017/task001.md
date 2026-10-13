# 작업 001: 첨부 취소와 확정 실패의 artifact 정리
Status: Completed

## 목표와 범위
- [x] import 취소는 staging을 정리하고 동일 operation 재시도에 terminal 취소 결과를 replay한다.
- [x] 확정 no-commit association 실패는 이번 import가 새로 만든 metadata만 제거하고 기존/shared metadata는 보존한다.
- [x] 불확실한 post-commit recovery가 필요한 metadata·asset은 보상 삭제하지 않는다.
- 제외: 보상 remove 자체의 실패복구(작업 002), post-commit association recovery resume(후속 작업), 나머지 중간 저장 장애 matrix, UI redesign, 실제 사용자 파일/Keychain.

## 방법 선택
- 현재 순간: 첨부 import operation/recovery와 cancellation의 dirty worktree 변경을 현재 source에서 검증했다. 별도의 보상 remove 실패복구 공백은 재현 대상으로 분리했다.
- 대상 언어·실행 단위: Rust `cabinet-domain`, `cabinet-usecases`, `cabinet-adapters`, Tauri desktop import/cancel runtime.
- 지배적 위험: 취소·실패 cleanup이 이미 공유되는 metadata를 지우거나 고아 metadata를 남기고 terminal success로 오인되는 것.
- 선택한 방법론·패턴: TDD characterization/fault injection; 단위·usecase→adapter→desktop 경계로 순서대로 검증한다.
- 검증 근거·종료 기준: 정확한 operation state, staging 존재, metadata ownership, revision/association count 및 replay 결과가 맞고 영향 suite가 통과한다.

## 검증
- [x] BASELINE: `cabinet-usecases` 3 targets 12/12, desktop import/selection 2 targets 14/14, adapter staging/publisher/operation 3 targets 8/8 통과.
- [x] RED: task009의 stale-current 회귀는 보상 전 새 metadata가 2개가 되는 오류를 재현했다. cancel cleanup/replay와 uncertain recovery metadata 보존 assertion도 존재한다.
- [x] GREEN: 현재 usecase는 definite no-commit 실패에서 `Created` metadata만 제거하고 `AlreadyPresent` 및 `RecoveryRequired` metadata를 보존한다. 이미 구현된 cancel runtime은 staging cleanup 및 terminal replay를 통과했다. 이 작업에서 추가 production 변경은 없었다.
- [x] REFACTOR: Not required; 경계 로직과 테스트가 변경 이유를 분리해 표현한다.
- [x] DOCS: domain/usecase/desktop test source indexes를 실제 recovery/compensation 경계에 맞췄다. REQ-04는 Phase 1 전체 완료 전까지 미완료다.
- [x] REVIEW: 공유 metadata와 uncertain commit 보존 assertion, bounded local fixture와 `git diff --check`를 확인했다. 보상 remove 자체 실패는 작업 002에 명시적으로 분리했다.

## 결과
- 변경: 현재 worktree에 있던 import compensation/cancel 변경을 검증했으며 이번 작업에서 production code는 추가 수정하지 않았다.
- 테스트: usecase 12/12, desktop 14/14, adapter 8/8 PASS; `git diff --check` PASS.
- 문서: domain/usecase/desktop test source indexes 동기화 완료.
- 위험/다음: compensation `metadata.remove` 자체가 실패할 때 terminal `LinkFailed`와 metadata 잔류 위험을 재현하고 durable cleanup recovery를 구현한다.
