# Task 013. Bounded process-local 문서 diff registry adapter

## 1. Task Purpose

- [x] document diff operation entry를 한 프로세스 안에서 동시 접근 가능하게 보관하는 bounded registry adapter를 구현한다.
- [x] `.tasks/plan.md` Phase 1의 process-local background query와 restart 후 Expired 기반을 제공한다.
- [x] 완료 후 start/status/cancel/worker가 같은 clone 가능한 registry instance를 사용하고 expected-state CAS로 경합을 감지해야 한다.

## 2. Current Context

- [x] task012에서 registry port와 atomic entry payload/worker 계약을 구현했다.
- [x] 아직 concrete registry 구현이 없어 desktop composition에서 background operation을 실제 공유할 수 없다.
- [x] process-local registry는 앱 재시작 복구 대상이 아니며 새 instance는 비어 있어 status usecase가 old token을 Expired로 mapping한다.
- [x] 이번 태스크는 registry adapter만 구현하고 ID generator, thread spawn, TTL eviction은 후속으로 분리한다.

## 3. Scope

### Included

- [x] 명시적 최대 entry 수를 받는 immutable registry capacity policy를 정의한다.
- [x] clone 가능한 process-local create/get을 구현하고 duplicate/capacity/unavailable를 구분한다.
- [x] expected-state replace를 하나의 lock 범위에서 수행해 concurrent conflict를 반환한다.

### Excluded

- [x] disk persistence와 restart recovery를 구현하지 않는다.
- [x] TTL clock/eviction과 worker thread spawn을 구현하지 않는다.
- [x] desktop command/UI를 변경하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2개 단위로만 구성한다.

### Functional Unit 1

- [x] registry가 explicit non-zero capacity로 생성되고 operation ID key로 entry를 create/get한다.
- [x] 입력은 typed entry이고 출력은 Created/AlreadyExists/CapacityExceeded/Unavailable다.
- [x] clone들이 같은 process-local store를 공유하고 새 registry instance는 비어 있으면 성공이다.
- [x] 환경 변수, 외부 설정 파일, disk I/O, unbounded map을 사용하면 실패다.

### Functional Unit 2

- [x] replace가 lock 내부에서 현재 state와 expected state를 비교한 뒤 entry 전체를 원자 교체한다.
- [x] 입력은 새 entry와 expected state이고 출력은 success/Conflict/Unavailable다.
- [x] 두 clone이 같은 expected state로 교체할 때 하나만 성공하고 result payload가 partial write되지 않으면 성공이다.
- [x] read-check-write를 서로 다른 lock 범위에서 수행하거나 conflict에서 overwrite하면 실패다.

## 5. Architecture Notes

- [x] adapter crate가 usecase 소비 port를 구현하며 의존 방향은 Adapter -> UseCase/Domain이다.
- [x] usecase/domain은 adapter와 synchronization primitive를 import하지 않는다.
- [x] map/mutex/poison 처리는 adapter 내부에 숨긴다.
- [x] entry의 state/payload 불변식은 usecase 계약을 그대로 보존한다.
- [x] filesystem/network/environment 접근을 추가하지 않는다.
- [x] global static registry나 singleton을 사용하지 않는다.

## 6. Configuration Rules

- [x] capacity는 생성자 인자로 최초 한 번 받는다.
- [x] zero capacity를 typed configuration error로 거부한다.
- [x] 환경 변수와 설정 파일을 직접 읽지 않는다.
- [x] 생성 이후 capacity를 변경하지 않는다.
- [x] runtime 중간 registry 교체/재설정 API를 만들지 않는다.
- [x] 후속 composition이 기본 capacity를 명시적으로 전달한다.

## 7. Logging Requirements

### Product Log

- [x] registry 정상 create/get/replace 로그를 추가하지 않는다.
- [x] adapter가 logger를 직접 호출하지 않는다.
- [x] operation ID/target/result/content를 기록하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] 후속 diagnostic은 scope/expiry 하에서 count bucket만 노출해야 한다.
- [x] entry/map dump를 금지한다.
- [x] lock poison 세부를 원문으로 기록하지 않는다.

### Development Log

- [x] adapter 테스트 assertion으로 concurrency를 검증한다.
- [x] runtime print를 추가하지 않는다.
- [x] production 기본 경로에 Development Log를 포함하지 않는다.

## 8. State Machine Requirements

- [x] adapter는 domain/usecase state를 해석하거나 새 전이를 만들지 않는다.
- [x] replace는 expected state equality만 guard로 사용한다.
- [x] conflict에서 현재 state/payload를 변경하지 않는다.
- [x] Completed/Failed payload 불변식을 재작성하지 않는다.
- [x] restart는 persistence가 아니라 empty instance로 표현한다.
- [x] capacity는 operation 상태와 별도 typed error다.
- [x] boolean operation flags를 저장하지 않는다.

## 9. TDD Plan

- [x] valid/zero capacity 생성 실패 테스트를 먼저 작성한다.
- [x] create/get와 duplicate 테스트를 작성한다.
- [x] capacity exceeded가 existing entry를 변경하지 않는 테스트를 작성한다.
- [x] clone 공유와 independent new instance empty 테스트를 작성한다.
- [x] expected-state replace success/conflict 테스트를 작성한다.
- [x] 두 thread/clone CAS 경합에서 하나만 성공하는 테스트를 작성한다.
- [x] fake가 아닌 public port 계약으로 테스트한다.
- [x] environment/filesystem/logging 부재를 source scan으로 검증한다.
- [x] 실패 확인 후 최소 Arc/Mutex map adapter를 구현한다.
- [x] 통과 후 lock helper 중복을 정리한다.

## 10. Implementation Checklist

- [x] adapter registry 테스트를 먼저 작성한다.
- [x] module/type/dependency 부재로 실패하는지 확인한다.
- [x] capacity policy와 configuration error를 구현한다.
- [x] create/get adapter를 구현한다.
- [x] expected-state replace CAS를 구현한다.
- [x] adapter crate에 inward usecase dependency와 module export를 추가한다.
- [x] disk/network/environment/logger를 추가하지 않는다.
- [x] global singleton/unbounded map을 추가하지 않는다.
- [x] targeted rustfmt와 boundary scan을 실행한다.
- [x] focused adapter와 usecase operation 회귀를 실행한다.

## 11. Validation Checklist

- [x] capacity 0이 거부되고 생성 후 불변이다.
- [x] duplicate와 capacity exceeded가 구분된다.
- [x] clone은 store를 공유하고 new instance는 empty다.
- [x] get은 entry를 변경하지 않는다.
- [x] expected-state CAS conflict가 overwrite하지 않는다.
- [x] concurrent CAS에서 하나만 성공한다.
- [x] adapter 외부에 mutex/map 타입이 노출되지 않는다.
- [x] 환경/global mutable state/disk I/O/raw log가 없다.
- [x] 기능이 registry adapter 범위로 제한됐다.
- [x] 관련 테스트와 `git diff --check`가 통과한다.

## 12. Completion Report

- [x] adapter crate가 usecase registry port에 inward 의존하도록 명시하고 `ProcessLocalDocumentDiffOperationRegistry`를 추가했다.
- [x] non-zero immutable capacity를 생성자에서 검증하고 duplicate/capacity exceeded/unavailable를 구분했다.
- [x] clone은 Arc/Mutex store를 공유하고 새 instance는 비어 있어 restart 후 old token Expired mapping 기반을 제공한다.
- [x] create/get/replace의 모든 판정을 하나의 mutex 임계구역에서 수행하고 expected-state conflict에서 overwrite하지 않는다.
- [x] concurrent CAS 테스트에서 Running/Cancelled 후보 중 정확히 하나만 성공함을 검증했다.
- [x] 생성 파일은 adapter registry module과 테스트이며 adapter Cargo dependency와 lib boundary smoke를 수정했다.
- [x] module/dependency 부재 컴파일 실패를 먼저 확인한 뒤 adapter 5개, start/status/worker 15개, adapter boundary 1개 테스트를 통과시켰다.
- [x] adapter/usecase lib compile check, targeted rustfmt, boundary scan, `git diff --check`를 통과시켰다.
- [x] disk/network/environment/logger/global singleton이 없고 capacity가 명시적으로 전달됨을 확인했다.
- [x] Phase 1의 diff/operation contract 기반이 갖춰졌으며 다음 태스크는 Phase 2 attachment snapshot domain state를 시작한다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표는 아직 미달성임을 확인했다.
- [x] Phase 2~8 목표가 남아 있으므로 루프를 계속한다.
- [x] 계획 순서에 따라 Phase 2의 attachment snapshot 상태를 다음 우선 작업으로 선택했다.
- [x] 다음 태스크를 Known/LegacyUnknown 상태와 deterministic reference set의 기능 2개로 제한한다.
- [x] empty-known/unknown 구분, 정렬, duplicate 테스트를 포함한다.
- [x] `AGENTS.md` 원칙과 충돌하지 않음을 확인했다.
- [x] 다음 파일명을 `task014.md`로 결정했다.
- [x] task013 완료 후 task014를 생성한다.
- [x] task014 생성 후 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] adapter -> usecase 의존이 순환을 만들면 중지한다.
- [ ] concurrency 테스트를 실행할 수 없으면 중지한다.
- [ ] process-local 요구가 persistence를 필요로 하면 중지하고 계획을 재검토한다.
- [ ] AGENTS 원칙과 충돌하면 중지한다.
- [ ] 사용자 기존 변경을 보존할 수 없으면 중지한다.
- [ ] 외부 권한/비밀값/범위 밖 플랫폼 결정이 필요하면 중지한다.

