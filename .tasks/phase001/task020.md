# Task 020. 공통 document revision commit과 journal port 계약

## 1. Task Purpose

- [x] create/update/attachment/restore가 공유할 revision commit과 idempotency journal 경계를 정의한다.
- [x] `.tasks/plan.md` Phase 2의 `DocumentRevisionCommitPort`와 `DocumentOperationJournalPort` 목표에 기여한다.
- [x] 완료 후 mutation은 operation identity와 expected current guard를 명시하지 않고 commit할 수 없어야 한다.

## 2. Current Context

- [x] task019에서 local append revision allocation과 desktop startup migration을 완성했다.
- [x] 현재 create/update/restore는 VersionStore, current repository, pointer를 직접 조합하고 operation journal이 없다.
- [x] attach/link/unlink까지 같은 패턴을 복제하면 partial success와 duplicate revision 위험이 커진다.
- [x] 이번 태스크는 domain/port 계약만 정의하고 local transaction 구현과 usecase 전환은 후속으로 분리한다.

## 3. Scope

### Included

- [x] validated operation ID, mutation kind, expected-current guard 값을 정의한다.
- [x] immutable commit request/result와 typed commit error를 가진 `DocumentRevisionCommitPort`를 정의한다.
- [x] claim/load/complete idempotency 계약과 typed journal error를 가진 `DocumentOperationJournalPort`를 정의한다.

### Excluded

- [x] filesystem commit/journal adapter를 구현하지 않는다.
- [x] create/update/attach/link/unlink/restore usecase를 새 port로 전환하지 않는다.
- [x] recovery worker와 projection state machine을 구현하지 않는다.

## 4. Functional Units

이번 태스크는 기능 3개 단위로만 구성한다.

### Functional Unit 1

- [x] operation ID와 mutation kind, `MustNotExist/MustMatch` current guard를 타입으로 표현한다.
- [x] 입력은 validated strings/domain IDs이고 출력은 immutable operation identity다.
- [x] create는 MustNotExist, 나머지는 MustMatch만 허용되면 성공이다.
- [x] 빈 operation ID나 Option expected-current로 규칙을 숨기면 실패다.

### Functional Unit 2

- [x] commit request가 workspace/document/operation/kind/expected-current/version record를 명시한다.
- [x] 출력은 committed version ID와 revision number 또는 Conflict/Storage/Recovery error다.
- [x] request identity와 VersionRecord document가 다르면 생성 단계에서 거부되면 성공이다.
- [x] concrete filesystem/pointer type을 port에 노출하면 실패다.

### Functional Unit 3

- [x] journal은 operation claim, existing lookup, committed result completion을 명시한다.
- [x] 입력은 operation identity/result이고 출력은 Claimed/Existing 또는 typed error다.
- [x] 동일 operation ID가 같은 identity면 existing을 반환하고 다른 identity면 conflict면 성공이다.
- [x] duplicate operation을 새 commit으로 조용히 처리하면 실패다.

## 5. Architecture Notes

- [x] domain은 operation identity와 mutation/guard 불변식을 소유한다.
- [x] port는 domain 값과 기존 VersionRecord만 사용한다.
- [x] usecase가 port를 소비하고 infrastructure가 구현하도록 의존 방향을 유지한다.
- [x] DB/filesystem/pointer/CAS 구현 타입을 계약에 넣지 않는다.
- [x] interface는 소비 계층 가까운 ports crate에 둔다.
- [x] 전역 journal/singleton/hidden I/O를 추가하지 않는다.

## 6. Configuration Rules

- [x] operation ID 최대 길이와 validation은 domain invariant로 고정한다.
- [x] 외부 설정/환경 변수를 추가하지 않는다.
- [x] runtime 중간에 mutation/guard 정책을 바꾸지 않는다.
- [x] timeout/retry policy는 이번 계약에 포함하지 않는다.
- [x] 테스트는 fake port와 명시적 값 객체를 사용한다.
- [x] composition root를 변경하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] port/domain에서 로그를 직접 남기지 않는다.
- [x] stable error code만 상위 usecase가 mapping할 수 있게 한다.
- [x] body/title/path/attachment label을 계약에 포함하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] commit request/record 전체 dump를 금지한다.
- [x] 향후 진단은 mutation kind/state/count만 사용해야 한다.
- [x] 기본 비활성 정책을 유지한다.

### Development Log

- [x] fake port assertion으로 호출 계약을 검증한다.
- [x] runtime print를 추가하지 않는다.
- [x] production 기본 경로에 개발 로그를 포함하지 않는다.

## 8. State Machine Requirements

- [x] 이번 journal 최소 상태는 Claimed와 Committed로 명시한다.
- [x] claim 없이 complete하는 구현은 port contract violation이다.
- [x] same identity duplicate claim은 Existing, 다른 identity duplicate는 Conflict다.
- [x] recovery 세부 상태는 Phase 4 태스크에서 확장한다.
- [x] boolean committed/idempotent flag를 사용하지 않는다.
- [x] commit result는 immutable terminal journal payload다.
- [x] 상태 전이 구현은 후속 adapter/usecase 테스트에서 검증한다.

## 9. TDD Plan

- [x] invalid/empty/too-long operation ID 실패 테스트를 먼저 작성한다.
- [x] mutation kind별 expected-current guard validation 테스트를 작성한다.
- [x] mismatched request document identity 실패 테스트를 작성한다.
- [x] commit result가 version/revision을 보존하는 테스트를 작성한다.
- [x] fake commit port success/conflict 호출 계약 테스트를 작성한다.
- [x] fake journal claim/existing/identity-conflict/complete 테스트를 작성한다.
- [x] external dependency를 fake로 대체할 수 있음을 검증한다.
- [x] filesystem/environment/log type 부재를 source scan으로 검증한다.
- [x] 실패 확인 후 최소 domain/port types를 구현한다.
- [x] 통과 후 identity validation 중복을 정리한다.

## 10. Implementation Checklist

- [x] domain/port contract 테스트를 먼저 작성한다.
- [x] operation/port 타입 부재로 실패하는지 확인한다.
- [x] operation ID/kind/guard/identity를 구현한다.
- [x] commit request/result/error/trait를 구현한다.
- [x] journal claim/record/error/trait를 구현한다.
- [x] stable error code를 구현한다.
- [x] fake implementation으로 대체 가능성을 검증한다.
- [x] concrete infrastructure/usecase를 변경하지 않는다.
- [x] targeted rustfmt와 boundary scan을 실행한다.
- [x] domain/port 기존 회귀를 실행한다.

## 11. Validation Checklist

- [x] invalid operation ID가 거부된다.
- [x] create/update/attachment/restore guard 조합이 검증된다.
- [x] commit request identity mismatch가 거부된다.
- [x] result가 non-zero revision을 보존한다.
- [x] journal duplicate same/different identity가 구분된다.
- [x] claim 없이 complete할 수 없는 계약 오류가 있다.
- [x] fake로 두 port를 대체할 수 있다.
- [x] filesystem/environment/global/log 의존이 없다.
- [x] 기능이 domain/port 계약 범위로 제한됐다.
- [x] 관련 테스트와 `git diff --check`가 통과한다.

## 12. Completion Report

- [x] domain에 bounded `DocumentOperationId`, mutation kind, MustNotExist/MustMatch guard, immutable operation identity를 추가했다.
- [x] Create는 MustNotExist만, Update/Attach/Link/Unlink/Restore는 MustMatch만 허용하도록 타입 생성 단계에서 검증한다.
- [x] ports에 identity/record mismatch를 거부하는 commit request와 version/revision result, typed commit error/trait를 추가했다.
- [x] journal record는 Claimed/Committed 상태와 immutable terminal result를 가지며 claim/load/complete trait를 제공한다.
- [x] 같은 operation identity duplicate와 다른 identity conflict, not-claimed/already-completed를 구분한다.
- [x] domain/port module과 exports, contract tests를 생성/수정했다.
- [x] domain module 부재와 port module 부재 실패를 순서대로 확인한 뒤 domain 3개, port 4개 테스트를 통과시켰다.
- [x] version domain 6개, version port 8개 회귀와 boundary scan, `git diff --check`를 통과시켰다.
- [x] filesystem/environment/logger/concrete pointer 타입이 계약에 없고 fake port로 교체 가능함을 검증했다.
- [x] durable journal, local commit adapter, recovery 상태 확장, usecase 전환은 후속 태스크로 남아 있다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표는 durable journal/commit/usecase 전환과 이후 단계가 남아 있어 미달성임을 확인했다.
- [x] 목표 미달성이므로 루프를 계속한다.
- [x] process restart 뒤 idempotency를 보장할 durable local journal adapter를 다음 우선 작업으로 선택했다.
- [x] 다음 태스크를 atomic claim/load persistence와 terminal complete/restart round-trip의 기능 2개로 제한한다.
- [x] same/different identity, claim-before-complete, corruption, restart 테스트를 포함한다.
- [x] filesystem/serde를 adapter에만 두므로 `AGENTS.md` 원칙과 충돌하지 않음을 확인했다.
- [x] 다음 파일명을 `task021.md`로 결정했다.
- [x] task020 완료 후 task021을 생성한다.
- [x] task021 생성 후 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] create와 update guard를 타입으로 구분할 수 없으면 중지한다.
- [ ] fake port contract를 테스트할 수 없으면 중지한다.
- [ ] port가 concrete filesystem/pointer를 요구하면 중지하고 재설계한다.
- [ ] AGENTS 원칙과 충돌하면 중지한다.
- [ ] 사용자 기존 변경을 보존할 수 없으면 중지한다.
- [ ] 외부 권한/비밀값/범위 밖 플랫폼 결정이 필요하면 중지한다.
