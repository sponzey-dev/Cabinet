# Task 017. Phase 2 route-remount와 restart readback gate

## 1. Task Purpose

- [x] 첨부 작업과 완료된 연결이 문서 UI remount 및 macOS local runtime restart 후에도 올바르게 조회되는지 실행 증거로 고정한다.
- [x] `.tasks/plan.md` Phase 2 mandatory exit gate를 검증한다.
- [x] 완료 후 정적 source/이름뿐 아니라 실제 runtime 재생성과 durable query가 증거가 되어야 한다.

## 2. Current Context

- [x] parent app state는 route 이동 중 동일 document operation queue를 보존한다.
- [x] durable native repository와 startup recovery usecase가 존재한다.
- [x] 기존 native test 이름은 restart를 주장하지만 import runtime을 실제 재생성하지 않는다.
- [x] packaged smoke는 별도 프로세스 profile 재사용과 restart attachment readback을 요구한다.

## 3. Scope

### Included

- [x] workspace/document 왕복 후 동일 document queue 보존과 다른 document reset을 검증한다.
- [x] 완료 import runtime을 drop/recreate하고 operation status와 document metadata를 다시 조회한다.
- [x] packaged restart validator와 attachment workflow unit suites를 실행한다.

### Excluded

- [x] active import를 재시작 후 계속 실행하지 않는다. startup policy는 cancel/cleanup이다.
- [x] 새 command, schema, config를 추가하지 않는다.
- [x] Phase 3 diff/restore 변경을 포함하지 않는다.

## 4. Functional Units

### Functional Unit 1. Route remount evidence
- [x] 같은 document identity는 queue와 terminal state를 보존한다.
- [x] 다른 document identity는 queue와 import state를 reset한다.

### Functional Unit 2. Real runtime restart evidence
- [x] runtime instance를 drop하고 같은 app-data root로 재생성한다.
- [x] known operation ID status가 terminal completed로 조회된다.
- [x] 새 document query runtime이 같은 attachment safe metadata를 반환한다.

### Functional Unit 3. Gate validation
- [x] restart smoke validator가 missing/false evidence를 거부한다.
- [x] initial/restart stage가 같은 isolated profile을 사용한다.
- [x] paths, bytes, raw IDs는 report/UI에 노출하지 않는다.

## 5. Architecture Notes

- [x] restart 검증은 native adapter/runtime 경계에 둔다.
- [x] UI remount 검증은 controller snapshot contract에 둔다.
- [x] domain/usecase를 Tauri나 UI 타입에 결합하지 않는다.

## 6. Configuration Rules
- [x] isolated app-data root를 constructor로 전달한다.
- [x] 환경 변수를 중간 변경하지 않는다.

## 7. Logging Requirements
- [x] 새 Product/Field/Development 로그를 추가하지 않는다.
- [x] test assertion이 로그 문자열 대신 durable query를 사용한다.

## 8. State Machine Requirements
- [x] startup active import는 existing `active -> Cancelling -> Cancelled | CleanupRequired` 정책을 유지한다.
- [x] completed는 terminal idempotent 상태로 유지한다.

## 9. TDD Plan
- [x] test evidence의 실제 restart 결손을 먼저 확인했다.
- [x] runtime recreation assertion을 추가했다.
- [x] focused native/controller/smoke suites를 실행했다.

## 10. Implementation Checklist
- [x] native restart test를 실제 runtime recreation으로 보강했다.
- [x] route-remount controller assertion을 보강했다.
- [x] focused tests를 실행했다.

## 11. Validation Checklist
- [x] operation status와 document association 모두 restart 후 조회된다.
- [x] same-document queue가 보존되고 cross-document queue는 제거된다.
- [x] packaged validator가 false restart marker를 거부한다.
- [x] 민감 정보 노출이 없다.

## 12. Completion Report
- [x] native runtime 실제 재생성과 controller workspace/document 왕복 assertion을 추가했다. Rust restart 1/1, controller 1/1, packaged/smoke 22/22, `git diff --check`를 통과했다.
- [x] Phase 2의 picker/drop/existing-link, per-file outcome, route-remount/restart readback gate를 닫았다. 다음은 Phase 3 attachment diff/restore/projection convergence의 기존 증거와 결손을 감사한다.

## 13. Next Task Decision Hook
- [x] Phase 2를 닫을 수 있다고 판단했다.
- [x] Phase 3의 attachment-only revision/diff/restore/recovery 증거 감사를 다음 task로 선택했다.
- [x] 다음 task를 즉시 생성·실행한다.

## 14. Stop Conditions
- [ ] runtime recreation이 durable state를 읽지 못한다.
- [ ] packaged validation 환경이 없다.
- [ ] schema migration 또는 사용자 결정이 필요하다.
