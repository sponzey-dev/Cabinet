# Task 010. 문서 diff operation 상태 조회와 취소

## 1. Task Purpose

- [x] process-local diff operation의 현재 상태를 polling하고 Accepted/Running 작업을 안전하게 취소하는 유스케이스를 구현한다.
- [x] `.tasks/plan.md` Phase 1의 `GetDiffOperationStatus`, cancellation, restart 후 `Expired` 계약에 기여한다.
- [x] 완료 후 UI/desktop adapter가 boolean flag 없이 typed state와 side-effect request를 소비할 수 있어야 한다.

## 2. Current Context

- [x] task009에서 typed target과 Accepted operation을 registry에 생성하는 start 계약을 구현했다.
- [x] registry는 create만 제공해 operation 조회와 compare-and-set 상태 교체를 수행할 수 없다.
- [x] task007 상태머신은 Accepted/Running 취소와 terminal guard를 이미 검증했다.
- [x] 이번 태스크는 status/cancel만 구현하고 worker 실행, completed diff result, TTL clock adapter는 후속으로 분리한다.

## 3. Scope

### Included

- [x] registry port에 `get`과 expected-state `replace`를 추가하고 conflict/unavailable 오류를 구분한다.
- [x] status query가 현재 state를 반환하며 유효하지만 registry에 없는 process-local token을 `Expired`로 반환한다.
- [x] cancel command가 Accepted/Running을 Cancelled로 전이하고 running이면 `RequestCancellation` side-effect를 반환한다.

### Excluded

- [x] 실제 cancellation token 신호와 worker/thread를 구현하지 않는다.
- [x] Completed diff payload와 failure detail 조회를 포함하지 않는다.
- [x] desktop command, presenter, UI polling을 포함하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2개 단위로만 구성한다.

### Functional Unit 1

- [x] status query가 opaque operation ID를 검증하고 registry state 또는 synthetic Expired를 반환한다.
- [x] 입력은 operation token이고 출력은 typed state와 필요한 경우 expiry Product Log event다.
- [x] missing valid token이 NotFound가 아니라 Expired이고 invalid token/registry unavailable가 구분되면 성공이다.
- [x] status가 raw target/body/diff를 노출하거나 registry를 변경하면 실패다.

### Functional Unit 2

- [x] cancel command가 현재 entry를 조회하고 domain `Cancel` 전이를 적용한 뒤 expected-state replace를 호출한다.
- [x] 입력은 operation token이고 출력은 Cancelled/Expired state, optional cancellation side effect와 stable event다.
- [x] Cancelled는 idempotent, missing/Expired는 Expired, Completed/Failed는 CancellationTooLate, replace race는 Conflict면 성공이다.
- [x] 직접 state field를 변경하거나 boolean cancellation flag를 추가하면 실패다.

## 5. Architecture Notes

- [x] domain은 허용 전이와 side-effect request를 결정한다.
- [x] usecase는 registry 조회, domain transition, compare-and-set replace를 조합한다.
- [x] registry 구현과 실제 cancellation 실행은 outer adapter가 책임진다.
- [x] target은 entry에 보존하되 status/cancel output에 노출하지 않는다.
- [x] external I/O는 registry port 뒤에만 존재한다.
- [x] 전역 registry, singleton, hidden clock/environment 조회를 추가하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정 파일과 환경 변수를 추가하지 않는다.
- [x] registry는 execute 인자로 명시적으로 전달한다.
- [x] missing token의 Expired mapping은 고정된 usecase 계약으로 처리한다.
- [x] TTL duration과 clock은 이번 태스크에 포함하지 않는다.
- [x] runtime 중간 설정 변경/재조회를 추가하지 않는다.
- [x] 테스트는 fake registry를 직접 생성한다.

## 7. Logging Requirements

### Product Log

- [x] 정상 status polling에는 Product Log event를 반환하지 않는다.
- [x] cancel/expired 전이에만 stable event name을 출력 계약으로 제공한다.
- [x] raw operation/document/version ID와 diff content를 포함하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] 후속 adapter는 scope/expiry가 있는 경우 state 이름만 기록해야 한다.
- [x] registry entry와 target dump를 금지한다.
- [x] token 원문을 기록하지 않는다.

### Development Log

- [x] fake get/replace 호출 assertion으로 검증한다.
- [x] runtime print를 추가하지 않는다.
- [x] production 기본 경로에 Development Log를 포함하지 않는다.

## 8. State Machine Requirements

- [x] status는 operation state를 변경하지 않는다.
- [x] missing valid token은 synthetic `Expired` terminal state로 표현한다.
- [x] Accepted/Running의 Cancel은 task007 transition을 사용한다.
- [x] Running cancel은 `RequestCancellation` side-effect를 반환한다.
- [x] Cancelled cancel은 상태를 바꾸지 않는 idempotent 결과다.
- [x] Completed/Failed cancel은 `CancellationTooLate` 오류다.
- [x] expected-state replace conflict가 새 state를 덮어쓰지 않도록 한다.

## 9. TDD Plan

- [x] existing/missing/invalid status query 실패 테스트를 먼저 작성한다.
- [x] registry unavailable status 테스트를 작성한다.
- [x] Accepted와 Running cancel 전이 테스트를 작성한다.
- [x] Cancelled idempotency와 missing/Expired mapping 테스트를 작성한다.
- [x] Completed/Failed cancellation-too-late 테스트를 작성한다.
- [x] replace conflict/unavailable 오류 mapping 테스트를 작성한다.
- [x] fake registry로 외부 의존성을 대체하고 get/replace 호출 수를 검증한다.
- [x] Product Log event에 raw ID/content가 없는지 assertion한다.
- [x] 실패 테스트 확인 후 최소 trait 확장과 usecase를 구현한다.
- [x] 통과 후 status output과 error mapping 중복을 정리한다.

## 10. Implementation Checklist

- [x] status/cancel usecase 테스트를 먼저 작성한다.
- [x] API 부재로 실패하는지 확인한다.
- [x] registry `get/replace`와 오류 variant를 추가한다.
- [x] status input/output/error와 missing Expired mapping을 구현한다.
- [x] cancel input/output/error와 domain transition을 구현한다.
- [x] expected-state compare-and-set 호출을 연결한다.
- [x] concrete cancellation/thread/clock을 추가하지 않는다.
- [x] raw ID/content 로그를 추가하지 않는다.
- [x] targeted rustfmt와 boundary scan을 실행한다.
- [x] focused usecase/domain 회귀 테스트를 실행한다.

## 11. Validation Checklist

- [x] status는 registry를 변경하지 않는다.
- [x] missing valid token은 Expired로 반환된다.
- [x] invalid token과 registry unavailable가 구분된다.
- [x] Accepted/Running cancel이 domain 전이를 사용한다.
- [x] Running cancel만 RequestCancellation을 반환한다.
- [x] terminal/idempotent/conflict 정책이 테스트로 고정됐다.
- [x] target/raw ID/diff content가 output/log에 노출되지 않는다.
- [x] 환경/global mutable state와 concrete runtime 의존이 없다.
- [x] 기능이 status/cancel 범위로 제한됐다.
- [x] 관련 테스트와 `git diff --check`가 통과한다.

## 12. Completion Report

- [x] registry port에 read-only `get`과 expected-state `replace`를 추가하고 conflict/unavailable를 구분했다.
- [x] status query는 기존 상태를 변경 없이 반환하고 valid missing token을 synthetic `Expired`로 반환한다.
- [x] cancel은 Accepted/Running에 domain Cancel 전이를 적용하고 Running에서만 `RequestCancellation`을 반환한다.
- [x] Cancelled는 idempotent, missing/Expired는 Expired, Completed/Failed는 CancellationTooLate로 고정했다.
- [x] 수정 파일은 usecase operation module과 start fake이며 status/cancel 테스트 파일을 생성했다.
- [x] API 부재 컴파일 실패를 먼저 확인한 뒤 status/cancel 5개, start 5개, domain operation 5개 테스트를 통과시켰다.
- [x] usecase lib compile check, targeted rustfmt, boundary scan, `git diff --check`를 통과시켰다.
- [x] status polling에는 Product Log event가 없고 cancel/new expiry만 stable event를 제공하며 raw target/token/content를 포함하지 않는다.
- [x] 다음 worker 구현 전 typed target snapshot load와 diff 계산을 기존 synchronous compare에서 동작 변경 없이 추출해야 함을 확인했다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표는 아직 미달성임을 확인했다.
- [x] Phase 1 worker/result/adapter와 이후 Phase 2~8 목표가 남아 있으므로 루프를 계속한다.
- [x] worker의 snapshot load 중복을 막기 위해 typed-target diff executor 추출을 다음 Tidy First 작업으로 선택했다.
- [x] 다음 태스크를 typed executor와 기존 compare 위임의 기능 2개로 제한한다.
- [x] fake repository/version store의 호출 계약과 결과 동일성 테스트를 포함한다.
- [x] `AGENTS.md` 계층/설정/로그/상태 원칙과 충돌하지 않음을 확인했다.
- [x] 다음 파일명을 `task011.md`로 결정했다.
- [x] task010 완료 후 task011을 생성한다.
- [x] task011 생성 후 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] status/cancel이 concrete runtime 없이는 테스트 불가능하면 중지한다.
- [ ] focused 테스트 환경을 실행할 수 없으면 중지한다.
- [ ] missing token Expired 정책이 계획과 충돌하면 중지하고 재설계한다.
- [ ] AGENTS의 계층/설정/로그 원칙과 충돌하면 중지한다.
- [ ] 사용자 기존 변경을 보존할 수 없으면 중지한다.
- [ ] 외부 권한, 비밀값 또는 현재 범위 밖 플랫폼 결정이 필요하면 중지한다.

