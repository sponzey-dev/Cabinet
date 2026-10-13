# Task 046. Rollback journal 손상 차단과 fail-closed 복구

## 1. Task Purpose
- [x] 적용 marker와 rollback 원본 slot이 불일치할 때 현재 workspace를 삭제하거나 복원을 성공 처리하지 않는다.
- [x] 손상된 operation을 `RecoveryRequired`로 유지하고 startup report에 cleanup-required로 노출한다.
- [x] `.tasks/plan.md` Phase 7의 corrupt rollback과 partial workspace 차단 조건을 강화한다.

## 2. Current Context
- [x] Task 045는 rollback 실패를 durable `RecoveryRequired`로 기록하고 정상 journal의 재시작 rollback을 완료한다.
- [x] 현재 journal marker는 slot이 적용되었다는 사실만 기록하며 이전 target 존재 여부를 구분하지 않는다.
- [x] marker가 남고 rollback slot이 사라지면 기존 `restore_slots`가 live target을 제거한 뒤 성공할 수 있다.

## 3. Scope
### Included
- [x] apply 전에 각 slot의 rollback 기대 여부를 durable journal에 기록한다.
- [x] rollback 전 journal/rollback/target 구조를 검증하고 손상 시 write side effect 없이 실패한다.
- [x] startup recovery 실패가 operation을 완료/rolled-back으로 표시하지 않고 cleanup-required report에 남는지 검증한다.
### Excluded
- [x] 정상 backup/restore UI 구조 변경은 하지 않는다.
- [x] six-menu readback 확장은 다음 태스크로 넘긴다.
- [x] 새 설정과 테스트 스크립트를 만들지 않는다.

## 4. Functional Units
### Functional Unit 1. Journal intent
- [ ] slot marker는 `rollback_expected` 또는 `no_previous_target`을 구분한다.
- [ ] legacy marker는 안전하게 해석하거나 명시적 recovery-required로 격리한다.
- [ ] symlink와 비정상 marker는 외부 경로를 따라가지 않는다.
### Functional Unit 2. Preflight rollback validation
- [ ] 모든 slot을 검증한 뒤에만 target 제거/rename을 시작한다.
- [ ] rollback expected인데 원본이 없으면 `CorruptedOperation`을 반환하고 live target을 보존한다.
- [ ] 검증 실패 중 status는 `Completed`/`RolledBack`으로 전이하지 않는다.
### Functional Unit 3. Startup isolation
- [ ] 손상 operation은 cleanup-required 목록에 포함한다.
- [ ] 같은 workspace의 다른 정상 recovery operation은 독립적으로 처리한다.
- [ ] operation/path/content 원문을 일반 UI나 Product Log에 추가하지 않는다.

## 5. Architecture Notes
- [ ] 검증과 filesystem mutation은 infrastructure adapter 내부에 둔다.
- [ ] domain/usecase/port 계약은 Task 045의 `RecoveryRequired`를 재사용한다.
- [ ] journal codec과 mutation을 작은 함수로 분리해 테스트 가능하게 한다.

## 6. Configuration Rules
- [x] 새 외부 설정은 없다.
- [ ] app data root 외 filesystem 접근이 없음을 검증한다.

## 7. Logging Requirements
- [x] Product Log 추가 없이 recovery report와 안정적 error code로 판정한다.
- [x] Field Debug/Development Log를 production 경로에 추가하지 않는다.

## 8. State Machine Requirements
- [ ] 손상 rollback은 `RecoveryRequired`를 유지한다.
- [ ] `Completed`와 `RolledBack`은 모든 slot 검증 및 durable status write 후에만 가능하다.

## 9. TDD Plan
- [ ] marker는 있으나 rollback 원본이 없는 실패 테스트를 먼저 작성한다.
- [ ] live current data가 byte-for-byte 보존되는지 먼저 검증한다.
- [ ] symlink marker/rollback slot 경계 테스트를 추가한다.
- [ ] 정상 apply/rollback/restart 회귀 테스트를 실행한다.

## 10. Implementation Checklist
- [ ] RED를 확인한다.
- [ ] journal intent codec과 전체 preflight 검증을 최소 구현한다.
- [ ] mutation 이후 status와 idempotency를 검증한다.
- [ ] rustfmt와 adapter/native 관련 테스트를 실행한다.

## 11. Validation Checklist
- [ ] 손상 journal이 live target을 삭제하지 않는다.
- [ ] 손상 operation이 정상 완료로 보이지 않는다.
- [ ] 정상 rollback과 restart recovery가 유지된다.
- [ ] symlink를 따라 app data root 밖을 읽거나 쓰지 않는다.
- [ ] 설정/로그/계층 규칙을 위반하지 않는다.

## 12. Completion Report
- [x] RED에서 누락 rollback slot 때문에 Graph projection까지 먼저 삭제되는 partial mutation을 재현했다.
- [x] slot별 `intent/applied`, `rollback_expected` journal codec과 전체 preflight 검증을 adapter에 추가했다.
- [x] rollback 원본 누락, rollback symlink, legacy ambiguous marker를 모두 mutation 전 격리하고 외부 sentinel/live authoritative bytes를 보존한다.
- [x] adapter 11건, usecase 7건, native runtime/restart 6건이 통과했다.
- [x] 정상 rollback/restart는 유지되며 손상 operation은 cleanup-required report와 `RecoveryRequired` status로 남는다.

## 13. Next Task Decision Hook
- [x] missing/corrupt package와 staging cleanup은 기존 테스트가 이미 보장하므로 중복하지 않는다.
- [x] 실제 package smoke에서 빠진 Home/Search/Graph restore convergence를 Task 047로 선택하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] 기존 journal 호환성을 데이터 손실 없이 해석할 수 없다.
- [ ] 테스트가 app data root 외부를 변경한다.
- [ ] 정상 restore 회귀가 해결되지 않는다.
