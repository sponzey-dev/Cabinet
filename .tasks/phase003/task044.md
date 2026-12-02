# Task 044. Package 백업 목록 선택과 복원 재시작 게이트

## 1. Task Purpose
- [x] 실제 macOS package에서 백업 생성 후 durable catalog가 나타나고 선택한 항목으로 복원되는지 검증한다.
- [x] restore 뒤 Document, Canvas, Assets의 current data와 별도 process restart readback을 확인한다.

## 2. Current Context
- [x] task042~043에서 catalog UI와 preflight impact UI를 추가했다.
- [x] 기존 package smoke는 backup 생성/restore는 검증하지만 catalog 선택을 통과하지 않는다.

## 3. Scope
### Included
- [x] smoke가 backup Ready 전에 catalog count/action을 확인한다.
- [x] catalog row를 실제 클릭한 뒤 preview/confirm을 진행한다.
- [x] current bundle initial/restart marker를 fail-closed 검증한다.
### Excluded
- [x] 새 smoke script를 만들지 않는다.
- [x] failure injection은 다음 태스크로 넘긴다.

## 4. Functional Units
### Functional Unit 1. Catalog acceptance
- [x] 생성 완료와 durable list refresh를 함께 기다린다.
- [x] safe row selection 뒤 manifest/preview target이 유지된다.
### Functional Unit 2. Restore convergence
- [x] restore 후 Document/Canvas/Assets current readback을 검증한다.
- [x] preflight/confirm action이 실제 callback/native command를 사용한다.
### Functional Unit 3. Restart gate
- [x] initial passed marker 없이는 restart를 실행하지 않는다.
- [x] same profile restart marker와 error 0을 검증한다.

## 5. Architecture Notes
- [x] smoke는 제품 controller/native 경계를 우회하지 않는다.
- [x] identity/path/content를 stdout에 추가하지 않는다.

## 6. Configuration Rules
- [x] isolated profile은 process start에만 전달한다.

## 7. Logging Requirements
- [x] stable marker/count/error만 출력한다.

## 8. State Machine Requirements
- [x] Backup Ready -> selected -> Previewing -> AwaitingConfirmation -> Applying -> Completed 순서를 검증한다.

## 9. TDD Plan
- [x] smoke workflow에 catalog assertion/selection을 추가한다.
- [x] smoke unit/contract, current bundle과 direct binary를 검증한다.

## 10. Implementation Checklist
- [x] workflow 수정과 테스트를 수행한다.
- [x] bundle/binary를 current source로 relink한다.
- [x] initial/restart를 marker assertion으로 실행한다.

## 11. Validation Checklist
- [x] catalog count가 1 이상이다.
- [x] restore/reopen readback과 restart가 passed다.
- [x] p95 300ms 이내, error 0이다.

## 12. Completion Report
- [x] `packaged_ui_smoke.ts`가 생성된 durable catalog row를 선택한 뒤 실제 preview/confirm command를 실행하도록 갱신했다.
- [x] TypeScript 관련 검증 50건이 통과했고 현재 bundle을 강제 relink했다.
- [x] 격리 profile의 direct package initial/restart marker가 모두 통과했다. initial은 sample 200, p95 22ms, error 0, action 123, durable readback 47을 기록했다.
- [x] restart에서 attachment와 Canvas durable readback이 유지되었고 error count는 0이었다.
- [x] 정상 경로는 입증했지만 rollback 자체가 실패하는 recovery-required 경로는 Task 045로 이관한다.

## 13. Next Task Decision Hook
- [x] 정상 package journey가 통과했으므로 restore rollback failure/restart recovery를 Task 045로 생성한다.

## 14. Stop Conditions
- [ ] package GUI session을 실행할 수 없다.
- [ ] restore가 current data를 손상시킨다.
