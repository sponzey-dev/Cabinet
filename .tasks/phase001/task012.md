# Task 012. 백그라운드 문서 diff worker와 결과 상태

## 1. Task Purpose

- [x] Accepted operation을 typed executor로 계산해 Completed result 또는 Failed code로 원자적으로 교체하는 worker 계약을 구현한다.
- [x] `.tasks/plan.md` Phase 1의 `Accepted -> Running -> Completed/Failed`와 polling 결과 계약에 기여한다.
- [x] 완료 후 process-local adapter는 이 worker를 별도 실행 단위에서 호출하고 status는 완료 diff를 반환할 수 있어야 한다.

## 2. Current Context

- [x] task009/010에서 start/status/cancel registry 계약을 구현했다.
- [x] task011에서 typed target snapshot load와 diff 계산 executor를 추출했다.
- [x] registry entry는 operation/target만 보존해 Completed result와 Failed code를 표현할 수 없다.
- [x] 이번 태스크는 worker usecase만 구현하고 실제 thread, mutex registry, TTL clock은 후속 adapter로 분리한다.

## 3. Scope

### Included

- [x] registry entry payload를 `Pending`, `Completed(diff)`, `Failed(error_code)` enum으로 정의하고 상태 일관성을 검증한다.
- [x] worker가 Accepted를 Running으로 CAS한 뒤 typed executor를 실행하고 Completed/Failed entry로 CAS한다.
- [x] status output이 Completed diff 또는 Failed code를 typed accessor로 반환한다.

### Excluded

- [x] thread spawn, mutex/channel/cancellation token 구현을 포함하지 않는다.
- [x] TTL clock과 registry capacity/eviction을 포함하지 않는다.
- [x] desktop command, presenter, UI를 포함하지 않는다.

## 4. Functional Units

이번 태스크는 기능 3개 단위로만 구성한다.

### Functional Unit 1

- [x] entry payload가 operation state와 일치하는 Pending/Completed/Failed만 허용한다.
- [x] 입력은 operation, target, optional result/error이고 출력은 valid entry 또는 typed invariant error다.
- [x] status가 Completed에서만 diff, Failed에서만 error code를 제공하면 성공이다.
- [x] bool+nullable 조합이나 Completed인데 결과가 없는 entry를 허용하면 실패다.

### Functional Unit 2

- [x] worker가 Accepted entry를 Running으로 CAS하고 executor Complete 결과를 Completed payload로 CAS한다.
- [x] 입력은 operation token, explicit diff service, registry/document/version ports이고 출력은 Completed state/event다.
- [x] result와 Completed state가 한 registry replace에 함께 저장되고 status에서 동일 diff가 조회되면 성공이다.
- [x] result를 전역/cache에 별도 저장하거나 expected state 없이 덮어쓰면 실패다.

### Functional Unit 3

- [x] executor NotFound/StorageUnavailable/TooLarge를 stable failure code를 가진 Failed entry로 CAS한다.
- [x] initial/final CAS conflict와 missing/cancelled/terminal 상태를 typed 결과/오류로 구분한다.
- [x] final conflict에서 Completed result가 저장되지 않고 cancellation 상태를 덮어쓰지 않으면 성공이다.
- [x] failure를 빈 diff로 저장하거나 conflict를 성공으로 처리하면 실패다.

## 5. Architecture Notes

- [x] domain state machine이 Running/Complete/Fail 전이를 결정한다.
- [x] usecase worker는 registry, typed executor, document/version ports만 조합한다.
- [x] registry replace가 operation state와 payload를 하나의 entry로 원자 교체한다.
- [x] 실제 concurrency/runtime은 outer adapter에 남긴다.
- [x] diff service policy는 worker 생성 시 명시적으로 주입한다.
- [x] 전역 result map, singleton, hidden I/O를 추가하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정과 환경 변수를 추가하지 않는다.
- [x] worker는 explicit `DocumentLineDiffService` 또는 executor를 생성자 인자로 받는다.
- [x] background limit 값을 runtime 환경에서 재조회하지 않는다.
- [x] default unbounded policy를 만들지 않는다.
- [x] 테스트는 작은 immutable policy 객체를 직접 생성한다.
- [x] worker/thread 수와 TTL은 후속 composition policy로 넘긴다.

## 7. Logging Requirements

### Product Log

- [x] Running/Completed/Failed stable event name만 output으로 제공한다.
- [x] 실패는 stable error code만 제공한다.
- [x] raw ID/body/title/diff line을 포함하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] 후속 adapter에서 scope/expiry가 있을 때 state와 size bucket만 기록한다.
- [x] result/target dump를 금지한다.
- [x] token 원문을 기록하지 않는다.

### Development Log

- [x] fake registry replace 순서와 payload assertion으로 검증한다.
- [x] runtime print를 추가하지 않는다.
- [x] production 기본 경로에 Development Log를 포함하지 않는다.

## 8. State Machine Requirements

- [x] Accepted에서 Start로 Running 전이한다.
- [x] Running에서 Complete 또는 Fail로 terminal 전이한다.
- [x] Cancelled/Expired/Completed/Failed는 worker가 재실행하지 않는다.
- [x] Running worker 중 cancel race는 final replace Conflict로 감지한다.
- [x] Failed payload error code와 operation Failed state가 일치한다.
- [x] Completed payload diff와 operation Completed state가 일치한다.
- [x] 허용되지 않은 payload/state 조합을 typed invariant error로 거부한다.

## 9. TDD Plan

- [x] entry payload/state invariant 실패 테스트를 먼저 작성한다.
- [x] worker Accepted->Running->Completed replace 순서 테스트를 작성한다.
- [x] status Completed result accessor 테스트를 작성한다.
- [x] executor missing/storage/TooLarge Failed code 테스트를 작성한다.
- [x] initial/final replace conflict와 registry unavailable 테스트를 작성한다.
- [x] Cancelled/Expired/Completed/Failed idempotency 또는 skip 테스트를 작성한다.
- [x] fake ports로 registry/document/version을 대체한다.
- [x] explicit policy 전달과 환경 조회 부재를 검증한다.
- [x] 실패 테스트 확인 후 최소 payload/worker를 구현한다.
- [x] 통과 후 failure mapping과 output 중복을 정리한다.

## 10. Implementation Checklist

- [x] worker/result tests를 먼저 작성한다.
- [x] API 부재로 실패하는지 확인한다.
- [x] typed payload와 entry invariant 생성자를 구현한다.
- [x] status result/error accessor를 연결한다.
- [x] worker Start/Complete CAS 경로를 구현한다.
- [x] worker Fail/CAS conflict 경로를 구현한다.
- [x] concrete runtime/thread/clock을 추가하지 않는다.
- [x] raw ID/content 로그를 추가하지 않는다.
- [x] targeted rustfmt와 boundary scan을 실행한다.
- [x] focused operation/executor/compare 회귀를 실행한다.

## 11. Validation Checklist

- [x] invalid payload/state 조합이 생성되지 않는다.
- [x] Completed state와 diff result가 원자 entry에 함께 저장된다.
- [x] Failed state와 stable code가 원자 entry에 함께 저장된다.
- [x] final conflict가 cancellation/다른 terminal state를 덮어쓰지 않는다.
- [x] status는 Completed에서만 result를 제공한다.
- [x] explicit diff policy가 주입된다.
- [x] concrete runtime/environment/global state가 없다.
- [x] Product Log output에 raw content/ID가 없다.
- [x] 기능이 payload/worker 범위로 제한됐다.
- [x] 관련 테스트와 `git diff --check`가 통과한다.

## 12. Completion Report

- [x] registry entry payload를 `Pending/Completed(diff)/Failed(error_code)` enum으로 만들고 operation state와의 불일치 및 invalid failure code를 거부했다.
- [x] status output은 Completed에서만 result, Failed에서만 failure code를 제공한다.
- [x] worker는 explicit diff service를 받아 Accepted->Running CAS 후 Complete/Fail entry를 Running expected-state로 CAS한다.
- [x] TooLarge는 `document.diff.background_limit_exceeded`, typed executor 오류는 기존 stable code를 Failed payload에 저장한다.
- [x] final CAS conflict test에서 cancellation 상태가 유지되고 Completed result가 저장되지 않음을 검증했다.
- [x] 수정 파일은 usecase operation module과 status fixture이며 worker 테스트 파일을 생성했다.
- [x] API 부재 컴파일 실패를 먼저 확인한 뒤 worker 5개, status/cancel 5개, start 5개, executor 4개 테스트를 통과시켰다.
- [x] usecase lib compile check, targeted rustfmt, boundary scan, `git diff --check`를 통과시켰다.
- [x] concrete thread/clock/environment/global result map이 없고 Product Log output에 raw ID/content가 없음을 확인했다.
- [x] 다음 태스크는 이 registry port의 bounded process-local concurrent adapter와 CAS를 구현한다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표는 아직 미달성임을 확인했다.
- [x] Phase 1 process-local adapter/host/integration과 이후 Phase 2~8 목표가 남아 있으므로 루프를 계속한다.
- [x] 실제 concurrent CAS를 제공하는 bounded process-local registry adapter를 다음 우선 작업으로 선택했다.
- [x] 다음 태스크를 bounded create/get과 expected-state replace의 기능 2개로 제한한다.
- [x] duplicate/capacity/concurrent conflict/restart-empty 테스트를 포함한다.
- [x] `AGENTS.md` 원칙과 충돌하지 않음을 확인했다.
- [x] 다음 파일명을 `task013.md`로 결정했다.
- [x] task012 완료 후 task013을 생성한다.
- [x] task013 생성 후 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] atomic result/state를 registry port로 표현할 수 없으면 중지한다.
- [ ] focused 테스트를 실행할 수 없으면 중지한다.
- [ ] worker가 concrete runtime에 의존해야만 구현 가능하면 중지한다.
- [ ] AGENTS 원칙과 충돌하면 중지한다.
- [ ] 사용자 기존 변경을 보존할 수 없으면 중지한다.
- [ ] 외부 권한/비밀값/범위 밖 플랫폼 결정이 필요하면 중지한다.

