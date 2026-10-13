# Task 025. Durable terminal failure journal semantics

## 1. Task Purpose

- [x] primary commit 이전에 확정된 Conflict/InvalidRequest를 durable terminal failure로 기록하고 동일 operation 재시도에서 같은 오류를 replay한다.
- [x] `.tasks/plan.md` Phase 2의 mutation idempotency와 Phase 4의 Conflict/RecoveryRequired 구분을 concrete commit adapter 구현 전에 완성한다.
- [x] 완료 후 확정적 pre-primary failure가 영구 Claimed 상태로 남아 사용자에게 잘못된 RecoveryRequired로 바뀌지 않아야 한다.

## 2. Current Context

- [x] task021 journal은 Claimed/Committed만 저장하고 task022 usecase는 Existing Claimed를 RecoveryRequired로 반환한다.
- [x] task024까지 prepare/publication은 완성됐지만 pointer CAS Conflict를 현재 journal에 terminal로 기록할 방법이 없다.
- [x] 확정 Conflict 뒤 같은 operation을 다시 실행하면 commit을 재호출하지 않고 같은 Conflict를 반환해야 한다.
- [x] storage/unknown partial failure는 terminal failure로 오인하지 않고 RecoveryRequired 경로에 남겨야 한다.

## 3. Scope

### Included

- [x] journal domain/port record에 Failed terminal state와 제한된 failure kind를 추가한다.
- [x] local journal이 failed state를 strict schema로 저장하고 restart 후 복원하게 한다.
- [x] common commit usecase가 Conflict/InvalidRequest를 fail 기록하고 Existing Failed를 replay하게 한다.

### Excluded

- [x] concrete pointer CAS commit adapter를 구현하지 않는다.
- [x] StorageUnavailable/RecoveryRequired를 terminal failed로 기록하지 않는다.
- [x] startup recovery worker를 구현하지 않는다.

## 4. Functional Units

이번 태스크는 기능 3개 단위로만 구성한다.

### Functional Unit 1

- [x] `DocumentOperationTerminalFailure::{Conflict, InvalidRequest}`와 journal `Failed` state를 정의한다.
- [x] Claimed record만 fail/complete할 수 있고 terminal record는 다른 terminal 결과로 변경할 수 없어야 한다.
- [x] terminal failed record는 result 없이 failure만 가지며 invariant가 깨지면 오류다.
- [x] stable failure mapping이 payload 문자열이나 adapter error를 저장하면 실패다.

### Functional Unit 2

- [x] `fail_operation` port와 local adapter persistence를 구현한다.
- [x] restart 후 Failed state/failure kind/identity가 동일해야 한다.
- [x] fail-before-claim은 NotClaimed, repeated/complete-after-fail은 AlreadyCompleted다.
- [x] legacy claimed/committed schema readback을 유지한다.

### Functional Unit 3

- [x] commit usecase가 commit Conflict/IdentityMismatch 뒤 fail journal을 호출하고 typed error를 반환한다.
- [x] Existing Failed operation은 commit을 호출하지 않고 기존 terminal failure를 replay한다.
- [x] fail journal write 실패는 JournalUnavailable이며 commit Conflict 자체를 성공이나 RecoveryRequired로 오인하지 않는다.
- [x] StorageUnavailable/RecoveryRequired commit error에는 fail journal을 호출하지 않는다.

## 5. Architecture Notes

- [x] 변경 계층은 port value/contract, usecase orchestration, local journal adapter다.
- [x] terminal failure kind는 안정적인 내부 enum이며 자유 텍스트/infrastructure error를 포함하지 않는다.
- [x] local adapter만 serde/filesystem/lock을 사용한다.
- [x] usecase는 injected journal/commit port에만 의존한다.
- [x] pointer/prepare/publication 규칙을 journal에 복제하지 않는다.
- [x] 기존 Claimed/Committed API 호환성을 유지한다.

## 6. Configuration Rules

- [x] 외부 설정/환경 변수를 추가하지 않는다.
- [x] 기존 journal root와 lock 정책을 사용한다.
- [x] runtime 중간 journal policy 변경을 허용하지 않는다.
- [x] failure kind mapping은 compile-time enum으로 고정한다.
- [x] 테스트는 fake port와 temp root를 명시적으로 주입한다.
- [x] retry/backoff를 추가하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] journal/usecase 내부 logger를 추가하지 않는다.
- [x] 상위 경계가 stable Conflict/InvalidRequest code만 기록할 수 있게 한다.
- [x] body/title/path/attachment payload를 journal이나 오류에 포함하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] 향후 state/failure kind만 진단 정보로 허용한다.
- [x] 원문 error/message를 저장하지 않는다.
- [x] 기본 비활성 정책을 유지한다.

### Development Log

- [x] fake call sequence와 persisted JSON assertion으로 검증한다.
- [x] runtime print를 추가하지 않는다.
- [x] production 기본 경로에 개발 로그를 포함하지 않는다.

## 8. State Machine Requirements

- [x] Claimed -> Committed와 Claimed -> Failed만 허용한다.
- [x] Committed/Failed는 terminal state다.
- [x] terminal state에서 complete/fail은 AlreadyCompleted다.
- [x] Existing Failed는 replay terminal output이다.
- [x] StorageUnavailable/RecoveryRequired는 Claimed를 유지하고 recovery 판단으로 넘긴다.
- [x] result/failure Option 조합 invariant를 명시적으로 검증한다.
- [x] boolean failed/completed 조합을 사용하지 않는다.

## 9. TDD Plan

- [x] port record fail transition 테스트를 먼저 작성한다.
- [x] local failed restart round-trip 테스트를 작성한다.
- [x] fail-before-claim/terminal overwrite 거부 테스트를 작성한다.
- [x] legacy claimed/committed 회귀 테스트를 유지한다.
- [x] commit Conflict call order `claim, commit, fail` 테스트를 작성한다.
- [x] Existing Failed no-commit replay 테스트를 작성한다.
- [x] fail journal write failure mapping 테스트를 작성한다.
- [x] StorageUnavailable/RecoveryRequired no-fail 테스트를 유지/확장한다.
- [x] RED 후 최소 enum/port/adapter/usecase 변경을 구현한다.
- [x] 통과 후 terminal outcome mapping 중복을 정리한다.

## 10. Implementation Checklist

- [x] port/usecase/adapter 실패 테스트를 먼저 작성한다.
- [x] RED 결과를 기록한다.
- [x] terminal failure enum/state/record transition을 구현한다.
- [x] `fail_operation` port를 추가하고 모든 fake/local 구현을 갱신한다.
- [x] local schema serialize/deserialize invariant를 구현한다.
- [x] usecase pre-primary deterministic failure 기록을 구현한다.
- [x] Existing Failed replay를 구현한다.
- [x] unknown partial failure는 기존 recovery 경계를 유지한다.
- [x] rustfmt/boundary/diff check를 실행한다.
- [x] journal/usecase/port 회귀를 실행한다.

## 11. Validation Checklist

- [x] failed record가 restart 뒤 동일하다.
- [x] fail-before-claim이 write를 만들지 않는다.
- [x] Committed/Failed terminal overwrite가 거부된다.
- [x] Conflict retry가 commit을 재호출하지 않는다.
- [x] InvalidRequest retry가 commit을 재호출하지 않는다.
- [x] fail persistence 실패가 JournalUnavailable다.
- [x] StorageUnavailable/RecoveryRequired는 fail terminal로 기록되지 않는다.
- [x] legacy journal fixture가 계속 읽힌다.
- [x] journal schema에 민감 payload가 없다.
- [x] 관련 테스트와 diff 검증이 통과한다.

## 12. Completion Report

- [x] terminal failure 계약과 상태 전이를 요약한다.
- [x] 생성/수정 파일을 기록한다.
- [x] 최초 실패와 최종 테스트 결과를 기록한다.
- [x] replay/unknown partial failure 경계를 기록한다.
- [x] concrete commit/recovery 잔여 위험을 기록한다.
- [x] 다음 태스크 범위를 기록한다.

완료 결과:

- journal record에 `DocumentOperationJournalState::Failed`와 제한된 `DocumentOperationTerminalFailure::{Conflict, InvalidRequest}`를 추가했다.
- 허용 전이는 `Claimed -> Committed` 또는 `Claimed -> Failed`이며 두 terminal state의 complete/fail 덮어쓰기는 `AlreadyCompleted`로 거부한다.
- `LocalDocumentOperationJournal`은 `state=failed`, `failure_code`를 strict JSON으로 저장하고 restart 후 복원한다. `failure_code` 필드가 없는 기존 schema 1 record도 계속 읽는다.
- common commit usecase는 deterministic Conflict/IdentityMismatch에서 `claim -> commit -> fail`을 수행하고, Existing Failed 재시도에서는 commit을 호출하지 않고 같은 typed error를 replay한다.
- terminal failure 저장 자체가 실패하면 `JournalUnavailable`이며, StorageUnavailable/RecoveryRequired commit error는 unknown partial 상태일 수 있어 fail terminal로 기록하지 않는다.
- 수정 파일: document revision commit port/contract, common commit usecase/tests, local operation journal/tests.
- 최초 RED: failure enum/state/record method/port method 부재로 port contract가 실패했다.
- 최종 검증: port 5개, usecase 12개, local journal 7개, publication 6개, preparation 6개 테스트와 boundary scan, rustfmt, `git diff --check`가 통과했다.
- 남은 위험: concrete commit adapter가 prepare와 pointer CAS, publication을 아직 조합하지 않아 실제 primary commit 전후 오류 분류와 restart recovery는 미완성이다.
- 다음 범위: injected preparation/current-pointer/publication ports를 사용하는 guarded `DocumentRevisionCommitPort`를 구현하고 CAS 전 Conflict와 CAS 후 RecoveryRequired를 failure injection으로 검증한다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표 도달 여부를 확인한다.
- [x] 도달했다면 추가 태스크를 생성하지 않는다.
- [x] 미달성이면 task025 결과로 concrete guarded commit 범위를 평가한다.
- [x] 다음 기능을 2~3개 단위로 제한한다.
- [x] pointer CAS 전후 failure injection을 포함한다.
- [x] `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 파일명을 `task026.md`로 결정한다.
- [x] task025 완료 후 task026을 생성한다.
- [x] task026 생성 후 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] terminal pre-primary failure와 unknown partial failure를 구분할 수 없으면 중지한다.
- [ ] legacy journal 호환성을 유지할 수 없으면 중지한다.
- [ ] terminal result invariant를 타입/serializer에서 검증할 수 없으면 중지한다.
- [ ] 사용자 변경을 덮어써야 하면 중지한다.
- [ ] AGENTS 원칙과 충돌하면 중지한다.
- [ ] 외부 권한/비밀값/범위 밖 플랫폼 결정이 필요하면 중지한다.
