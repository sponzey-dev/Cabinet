# Task 038. Package 첨부 필터 복원과 문서 재진입 정상화

## 1. Task Purpose
- [ ] Assets filter acceptance가 다음 workflow의 선택·연결 문서 action을 숨기지 않게 한다.
- [ ] 실패한 task037 package initial journey의 Document attachment tab 진입을 복구한다.
- [ ] filter 종류를 모두 검증한 뒤 neutral `전체 파일` 상태를 명시적으로 복원한다.

## 2. Current Context
- [ ] current package screenshot에서 `기타` filter가 active이고 text asset row가 숨겨져 linked-document action이 사라졌다.
- [ ] task033의 controller는 숨겨진 selection/detail을 의도적으로 clear한다.
- [ ] 제품 controller 동작은 안전하며 smoke workflow가 transient test filter를 정리하지 않은 것이 원인이다.
- [ ] package failure marker는 shell marker assertion으로 fail-closed 처리해야 한다.

## 3. Scope
### Included
- [ ] filter verification sequence의 마지막 상태를 `all`로 고정한다.
- [ ] filter sequence contract 단위 테스트를 먼저 추가한다.
- [ ] current embedded bundle/binary로 fresh initial 및 same-profile restart smoke를 재실행한다.
### Excluded
- [ ] 제품 filter persistence 정책을 변경하지 않는다.
- [ ] controller가 숨겨진 selection을 유지하도록 완화하지 않는다.
- [ ] 새 smoke script를 추가하지 않는다.

## 4. Functional Units
### Functional Unit 1. Deterministic filter cleanup
- [ ] 입력은 지원 filter 목록이며 출력 sequence는 각 filter를 한 번 이상 검증하고 마지막에 all을 둔다.
- [ ] unsupported filter나 hidden selection을 직접 조작하지 않는다.
- [ ] all 복원 완료를 aria-pressed와 surface filter label 양쪽으로 확인한다.

### Functional Unit 2. Document attachment route acceptance
- [ ] Assets의 resolved linked document action으로 exact document를 연다.
- [ ] attachments inspector tab에서 imported asset row와 detail action을 확인한다.
- [ ] external open과 unlink confirmation cancel을 수행하고 association을 유지한다.

### Functional Unit 3. Fail-closed package rerun
- [ ] current UI bundle 뒤 binary를 강제로 재링크한다.
- [ ] initial output의 passed marker가 없으면 restart를 실행하지 않는다.
- [ ] initial 통과 뒤 same profile restart marker와 attachment durable readback을 검증한다.

## 5. Architecture Notes
- [ ] 변경은 development smoke adapter에만 두고 domain/usecase/controller 규칙을 변경하지 않는다.
- [ ] UI action은 실제 callback/native command를 그대로 사용한다.
- [ ] internal identity는 selector payload에만 있고 stdout/visible label에 출력하지 않는다.

## 6. Configuration Rules
- [ ] 기존 immutable timeout/sample count를 사용한다.
- [ ] isolated profile을 process startup에만 전달한다.
- [ ] 환경 변수 mutation과 외부 config를 추가하지 않는다.

## 7. Logging Requirements
- [ ] 제품 로그를 추가하지 않는다.
- [ ] package stdout은 stable marker/count/error code만 유지한다.
- [ ] screenshot artifact에는 raw path를 overlay하지 않는다.

## 8. State Machine Requirements
- [ ] smoke state의 AssetActionsVerified -> DocumentAttachmentWorkflowVerified 순서를 유지한다.
- [ ] filter all restoration이 완료되기 전 AssetActionsVerified를 반환하지 않는다.
- [ ] initial failure 뒤 restart를 실행하지 않는다.

## 9. TDD Plan
- [x] filter verification sequence가 neutral all로 끝나야 한다는 실패 테스트를 먼저 작성한다.
- [x] 최소 sequence helper와 workflow 적용으로 테스트를 통과시킨다.
- [x] smoke unit/contract를 실행한다.
- [x] fresh package initial/restart를 marker assertion과 함께 실행한다.

## 10. Implementation Checklist
- [x] failing filter sequence test를 확인한다.
- [x] deterministic sequence와 all restoration wait를 구현한다.
- [x] bundle 및 binary를 현재 source로 생성한다.
- [x] fresh profile initial/restart smoke를 실행한다.
- [x] 결과를 기록한다.

## 11. Validation Checklist
- [x] filter sequence가 all, image, pdf, document, other를 모두 검증한다.
- [x] terminal filter가 all이다.
- [x] attachment row와 resolved linked-document action이 다시 나타난다.
- [x] Document attachment inspector workflow가 통과한다.
- [x] initial/restart marker가 passed이고 error count가 0이다.
- [x] p95가 300ms 이내다.

## 12. Completion Report
- [x] `packaged_ui_smoke_tests.ts`에 terminal `all` 계약을 먼저 추가했고 export 부재 실패를 확인한 뒤 `packaged_ui_smoke.ts`에 deterministic sequence와 상세 재선택을 구현했다.
- [x] smoke unit 22건, native contract 25건과 desktop bundle build가 통과했다.
- [x] fresh initial marker는 passed, action 122, durable readback 46, samples 200, p95 22ms, error 0이다.
- [x] same-profile restart marker는 passed이며 attachment와 Canvas restart readback이 true다.
- [x] Phase 6의 실제 package 첨부 왕복 및 재시작 게이트를 완료했다.

## 13. Next Task Decision Hook
- [x] Phase 6 `ASSET-001`~`ASSET-018`을 다시 평가했다.
- [x] 통과했으므로 Phase 7 Backup 첫 태스크를 생성한다.
- [x] 실패 stage 추가 분해는 필요하지 않다고 판단했다.
- [x] `task039.md`를 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] filter all 복원 후에도 linked document가 unresolved다.
- [ ] attachment workflow가 durable association을 잃는다.
- [ ] package GUI session을 실행할 수 없다.
