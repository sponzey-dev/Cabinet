# Task 007. 백그라운드 문서 diff operation 상태 계약

## 1. Task Purpose

- [x] 큰 문서 diff를 process-local background query로 실행하기 전에 순수 operation 상태 계약을 정의한다.
- [x] `.tasks/plan.md` Phase 1의 `Accepted -> Running -> Completed`와 `Cancelled/Expired/Failed` 목표에 기여한다.
- [x] 완료 후 실행 어댑터와 polling usecase가 boolean flag 없이 같은 상태 전이와 안정적인 오류 코드를 사용할 수 있어야 한다.

## 2. Current Context

- [x] task006에서 첫 물리 라인 제목 delta를 compare와 restore preview의 공통 diff 결과에 연결했다.
- [x] sequence diff, sync limit, title delta는 순수 계산 계약으로 검증됐지만 `TooLarge` 이후 사용할 background operation 상태 계약은 없다.
- [x] 기존 projection repair와 asset import는 도메인 상태머신 패턴을 제공하지만 diff query는 재시작 복구 대상이 아닌 process-local 작업이다.
- [x] 이번 태스크는 상태 계약만 정의하고 실행 thread, clock, result repository, desktop command 연결은 후속 태스크로 분리한다.

## 3. Scope

### Included

- [x] `DocumentDiffOperationId`의 공백/control/길이 검증과 안정적인 오류를 정의한다.
- [x] `Accepted`, `Running`, `Completed`, `Cancelled`, `Expired`, `Failed` 상태와 허용 이벤트 전이를 정의한다.
- [x] 전이 결과에 실행/취소 side-effect 요청과 민감 정보 없는 Product Log event 이름을 제공한다.

### Excluded

- [x] background thread/task 실행과 cancellation token 구현은 포함하지 않는다.
- [x] process-local repository, TTL clock, 결과 저장과 polling usecase는 포함하지 않는다.
- [x] desktop command, UI Accepted/Running surface는 후속 태스크로 넘긴다.

## 4. Functional Units

이번 태스크는 기능 2개 단위로만 구성한다.

### Functional Unit 1

- [x] operation ID를 trim한 1~128자의 control 문자가 없는 값 객체로 생성한다.
- [x] 입력은 adapter가 생성한 문자열이고 출력은 opaque `DocumentDiffOperationId` 또는 `document_diff_operation.invalid_operation_id` 오류다.
- [x] 유효한 ID는 동일성 비교와 `as_str` 조회가 가능하고 원문 문서/버전 ID를 포함하도록 강제하지 않으면 성공이다.
- [x] 빈 값, 128자 초과, control 문자를 허용하거나 ID를 자동 생성하는 외부 I/O가 domain에 들어오면 실패다.

### Functional Unit 2

- [x] 상태와 이벤트 조합을 순수 transition 함수로 평가하고 next state, side effect, Product Log event를 반환한다.
- [x] 입력은 현재 operation과 `Start/Complete/Cancel/Expire/Fail` 이벤트이고 출력은 새 immutable operation snapshot 또는 typed transition error다.
- [x] Accepted에서 시작/취소/만료/실패, Running에서 완료/취소/만료/실패가 명시되고 terminal 상태 재전이가 거부되면 성공이다.
- [x] boolean flag 조합, hidden clock, thread 실행, 로그 writer 호출이 domain에 들어오면 실패다.

## 5. Architecture Notes

- [x] 변경 계층은 순수 domain과 domain unit test로 제한한다.
- [x] domain은 상태, 이벤트, guard, side-effect request, log event mapping만 책임진다.
- [x] usecase/adapter/infrastructure는 이번 태스크에서 변경하지 않는다.
- [x] 실제 thread, clock, repository, logger 접근은 후속 바깥 계층에서 port 뒤에 둔다.
- [x] transition 결과는 외부 runtime 타입에 의존하지 않는 enum과 값 객체로 정의한다.
- [x] 전역 상태, 숨겨진 I/O, 암묵적 설정 접근을 추가하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정 파일과 환경 변수를 추가하지 않는다.
- [x] operation ID 최대 길이는 domain 불변식으로 고정한다.
- [x] TTL과 worker 수는 이번 태스크에 포함하지 않는다.
- [x] 최초 수신 이후 설정을 전역에서 조회하는 코드를 추가하지 않는다.
- [x] runtime 중간 설정 변경 API를 추가하지 않는다.
- [x] 후속 TTL policy는 composition root에서 주입할 불변 객체로 설계해야 한다.

## 7. Logging Requirements

### Product Log

- [x] accepted/completed/cancelled/expired/failed의 안정적인 event name만 transition 결과로 제공한다.
- [x] operation ID, 문서 본문, 제목, version ID, diff line을 domain log event에 포함하지 않는다.
- [x] domain에서 logger를 직접 호출하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 이번 태스크에서 추가하지 않는다.
- [x] 후속 adapter는 명시적 만료형 diagnostic scope에서 상태 이름과 size bucket만 기록해야 한다.
- [x] 원문 ID와 diff content 마스킹 정책을 변경하지 않는다.
- [x] 활성화 범위와 만료 없는 debug path를 만들지 않는다.

### Development Log

- [x] transition assertion으로 상태를 검증하고 runtime print를 추가하지 않는다.
- [x] 프로덕션 기본 경로에 development logger를 추가하지 않는다.
- [x] 테스트 결과를 로그 구현 대신 assertion으로 확인한다.

## 8. State Machine Requirements

- [x] 상태는 `Accepted`, `Running`, `Completed`, `Cancelled`, `Expired`, `Failed`로 정의한다.
- [x] 이벤트는 `Start`, `Complete`, `Cancel`, `Expire`, `Fail`로 정의한다.
- [x] `Accepted -> Running -> Completed` 정상 전이를 정의한다.
- [x] Accepted/Running에서 Cancelled, Expired, Failed로 가는 종료 전이를 정의한다.
- [x] terminal 상태의 모든 추가 전이를 안정적인 `TerminalState` 오류로 거부한다.
- [x] 허용되지 않은 비종료 전이는 `InvalidTransition`으로 구분한다.
- [x] side effect는 `RunDiff`와 `RequestCancellation` 요청으로만 표현하고 domain에서 실행하지 않는다.

## 9. TDD Plan

- [x] 유효/빈/control/129자 operation ID 실패 테스트를 먼저 작성한다.
- [x] 정상 `Accepted -> Running -> Completed` 전이 실패 테스트를 먼저 작성한다.
- [x] Accepted/Running의 cancel/expire/fail table test를 작성한다.
- [x] terminal 재전이와 Running의 Start 같은 invalid transition 테스트를 작성한다.
- [x] side-effect request와 stable Product Log event mapping을 assertion한다.
- [x] 같은 입력과 이벤트가 같은 결과를 반환하는 결정성 테스트를 작성한다.
- [x] 외부 의존성은 존재하지 않으므로 test double이 필요 없음을 확인한다.
- [x] 환경 조회와 raw content logging 부재를 source scan으로 검증한다.
- [x] 실패 테스트를 확인한 뒤 최소 state machine을 구현한다.
- [x] 테스트 통과 후 중복 transition 조합을 작은 helper로만 정리한다.

## 10. Implementation Checklist

- [x] domain operation 테스트 파일을 먼저 작성한다.
- [x] module과 타입 부재로 테스트가 실패하는지 확인한다.
- [x] operation ID 값 객체와 오류 코드를 최소 구현한다.
- [x] 상태, 이벤트, side effect, transition result를 구현한다.
- [x] terminal guard와 invalid transition을 분리한다.
- [x] domain module export를 추가한다.
- [x] logger, clock, repository, thread 접근을 추가하지 않는다.
- [x] Product Log event에 민감 정보를 포함하지 않는다.
- [x] targeted rustfmt와 source boundary scan을 실행한다.
- [x] focused domain 테스트와 domain 전체 테스트를 실행한다.

## 11. Validation Checklist

- [x] operation ID 불변식과 error code가 테스트로 고정됐다.
- [x] 정상, 취소, 만료, 실패 전이가 모두 명시됐다.
- [x] terminal과 invalid transition 오류가 구분된다.
- [x] 같은 상태와 이벤트에 같은 결과가 반환된다.
- [x] side-effect 요청이 domain 밖에서 실행되도록 값으로만 반환된다.
- [x] log event에 원문 ID와 diff content가 없다.
- [x] domain이 framework, filesystem, network, environment, logger에 의존하지 않는다.
- [x] runtime 설정과 전역 mutable state가 없다.
- [x] 기능 변경 범위가 domain 상태 계약으로 제한됐다.
- [x] 관련 테스트와 `git diff --check`가 통과한다.

## 12. Completion Report

- [x] `DocumentDiffOperationId`를 trim된 1~128자 opaque 값 객체로 만들고 빈 값, control 문자, 초과 길이를 안정적인 오류로 거부했다.
- [x] `Accepted/Running/Completed/Cancelled/Expired/Failed`와 `Start/Complete/Cancel/Expire/Fail`의 순수 전이를 구현했다.
- [x] `RunDiff`와 `RequestCancellation`을 side-effect request로만 반환하고 domain에서 실행하지 않게 했다.
- [x] 생성 파일은 `crates/cabinet-domain/src/document_diff_operation.rs`, `crates/cabinet-domain/tests/document_diff_operation_tests.rs`이고 `src/lib.rs`에 module export를 추가했다.
- [x] module/type 부재 컴파일 실패를 먼저 확인한 뒤 focused 테스트 5개를 모두 통과시켰다.
- [x] domain doc-test, targeted rustfmt, boundary source scan, `git diff --check`를 통과시켰다.
- [x] 전체 domain suite는 실행했으나 여러 기존 test binary가 assertion 결과 출력 전후로 종료하지 않아 완료 판정을 할 수 없었고, 이 태스크에서 시작한 잔류 프로세스는 종료했다. 새 focused suite에는 이 현상이 없다.
- [x] 외부 runtime/logger/repository/clock/environment 의존과 raw ID/content 로그가 없음을 확인했다.
- [x] port 경계 검토에서 기존 비교 입력이 usecase 전용 문자열 DTO라 adapter가 재사용할 검증된 query target이 없음을 확인했다. 다음 태스크는 동작 변경 없이 안쪽 query target을 추출한다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표는 아직 미달성임을 확인했다.
- [x] Phase 1의 background execution/query contract와 이후 Phase 2~8 목표가 남아 있으므로 루프를 계속한다.
- [x] task007 이후 port 설계 결과를 바탕으로 검증된 diff query target 추출을 선행 Tidy First 작업으로 선택했다.
- [x] 다음 태스크를 target 값 객체와 기존 compare 로딩 경로 위임의 기능 2개로 제한한다.
- [x] domain 불변식 테스트와 기존 compare 회귀 검증을 포함한다.
- [x] `AGENTS.md` 계층/설정/로그/상태 원칙과 충돌하지 않음을 확인했다.
- [x] 다음 파일명을 `task008.md`로 결정했다.
- [x] task007 완료 후 task008을 생성한다.
- [x] task008 생성 후 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] process-local operation의 재시작 의미가 계획과 충돌하면 중지한다.
- [ ] domain 테스트 환경을 실행할 수 없으면 중지한다.
- [ ] 상태 전이가 외부 runtime 타입 없이는 표현 불가능하면 중지하고 재설계한다.
- [ ] AGENTS의 계층/설정/로그 원칙과 충돌하면 중지한다.
- [ ] 사용자 기존 변경을 보존할 수 없으면 중지한다.
- [ ] 외부 권한, 비밀값 또는 현재 범위 밖 플랫폼 결정이 필요하면 중지한다.
