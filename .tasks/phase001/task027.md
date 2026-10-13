# Task 027. Local document revision commit end-to-end flow

## 1. Task Purpose

- [x] common commit usecase, local journal, guarded commit adapter, local version lifecycle/current pointer를 실제 디스크 경계에서 통합 검증한다.
- [x] `.tasks/plan.md` Phase 2의 create/update 동일 operation idempotency와 Phase 4의 stale conflict 무변경 조건을 증명한다.
- [x] 완료 후 process restart와 같은 operation 재시도에서도 revision/history/current가 중복되거나 어긋나지 않아야 한다.

## 2. Current Context

- [x] task022~026에서 각 port/usecase/adapter의 단위 및 contract 테스트는 통과했다.
- [x] 아직 네 concrete 경계를 함께 실행한 restart 통합 테스트가 없어 path/schema/borrow 조립 오류가 숨어 있을 수 있다.
- [x] success prepared payload는 recovery source로 남고 journal terminal result가 replay를 차단해야 한다.
- [x] stale conflict는 prepared cleanup과 durable Failed journal을 남겨야 한다.

## 3. Scope

### Included

- [x] local create fresh/replay/restart 흐름을 통합 검증한다.
- [x] local update fresh/restart와 monotonic revision/history/current를 검증한다.
- [x] stale update conflict의 pointer/history/snapshot 무변경과 terminal failure replay를 검증한다.

### Excluded

- [x] desktop create/update command를 전환하지 않는다.
- [x] primary commit 후 publication failure recovery worker를 구현하지 않는다.
- [x] 파생 projection을 갱신하지 않는다.

## 4. Functional Units

이번 태스크는 기능 3개 단위로만 구성한다.

### Functional Unit 1

- [x] create operation을 common usecase로 실행하고 Fresh result/revision 1/current/history를 검증한다.
- [x] 같은 operation 같은 request의 즉시/restart 재시도는 Replayed이며 history 한 건을 유지해야 한다.
- [x] journal은 Committed terminal result를 restart 뒤 보존해야 한다.
- [x] duplicate create가 새 prepared/snapshot/history를 만들면 실패다.

### Functional Unit 2

- [x] current version을 expected로 한 update가 revision 2를 commit하고 history `[1,2]`를 유지한다.
- [x] update restart readback에서 body/current/result가 동일해야 한다.
- [x] version snapshot과 history entry revision이 일치해야 한다.
- [x] current query가 history 전체 스캔 없이 pointer로 version을 식별해야 한다.

### Functional Unit 3

- [x] stale expected update는 Conflict terminal failure로 끝나야 한다.
- [x] stale operation prepared payload는 cleanup되고 version 3 snapshot/history/current는 생성/변경되지 않아야 한다.
- [x] 같은 stale operation 재시도는 commit adapter를 재실행하지 않고 Conflict를 replay해야 한다.
- [x] restart 뒤 Failed journal state/failure kind가 유지되어야 한다.

## 5. Architecture Notes

- [x] 변경은 adapter integration tests와 실제 결손이 발견된 최소 구현으로 제한한다.
- [x] composition은 명시적 LocalVersionStore, LocalCurrentDocumentVersionPointer, LocalDocumentOperationJournal 주입으로 구성한다.
- [x] common usecase는 concrete local type을 알지 못한다.
- [x] filesystem 검증은 adapter integration test에서만 수행한다.
- [x] domain/port/usecase에 path 또는 serde 타입을 추가하지 않는다.
- [x] projection/UI 책임을 포함하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정/환경 변수 없이 격리 temp root를 사용한다.
- [x] version/pointer/journal root는 test composition에서 명시적으로 전달한다.
- [x] process restart는 같은 root로 새 adapter instance를 생성해 표현한다.
- [x] runtime 중간 config mutation을 수행하지 않는다.
- [x] clock/revision/timestamp는 request fixture에 명시한다.
- [x] 테스트 외 production 기본값을 변경하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] 새 logger를 추가하지 않는다.
- [x] journal terminal state와 stable error/result로 운영 경계를 검증한다.
- [x] body/title/path를 로그로 출력하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] filesystem assertion을 진단 로그로 대체하지 않는다.
- [x] 민감 원문을 기록하지 않는다.
- [x] 기본 비활성 정책을 유지한다.

### Development Log

- [x] test assertion만 사용하고 runtime print를 추가하지 않는다.
- [x] 실패 시 stable enum/code를 비교한다.
- [x] production 경로에 개발 로그를 포함하지 않는다.

## 8. State Machine Requirements

- [x] create/update success는 Absent -> Claimed -> PrimaryCommitted -> Committed다.
- [x] duplicate success는 Existing Committed -> Replayed다.
- [x] stale update는 Absent -> Claimed -> Conflict -> Failed terminal이다.
- [x] duplicate stale는 Existing Failed -> Conflict replay다.
- [x] terminal state가 restart 뒤 유지되어야 한다.
- [x] primary commit 후 recovery 상태는 이번 태스크에서 생성하지 않는다.
- [x] state는 journal record enum으로 검증한다.

## 9. TDD Plan

- [x] local create fresh/replay/restart 통합 테스트를 먼저 작성한다.
- [x] local update revision/current/history 통합 테스트를 작성한다.
- [x] stale conflict 무변경/cleanup/replay/restart 테스트를 작성한다.
- [x] version body readback과 journal terminal state를 검증한다.
- [x] history duplicate와 revision order를 검증한다.
- [x] tests가 실패하면 가장 안쪽 결손부터 최소 수정한다.
- [x] 외부 dependency는 local temp filesystem 외 모두 실제 내부 adapter를 사용한다.
- [x] 환경 변수/글로벌 상태를 사용하지 않는다.
- [x] 통과 후 fixture 중복만 정리한다.
- [x] 관련 단위/contract 회귀를 다시 실행한다.

## 10. Implementation Checklist

- [x] end-to-end 테스트를 먼저 작성한다.
- [x] 최초 실행 결과를 기록한다.
- [x] create fresh/replay/restart를 검증한다.
- [x] update fresh/revision 2/current를 검증한다.
- [x] stale conflict 무변경을 검증한다.
- [x] terminal journal restart를 검증한다.
- [x] 발견된 결손만 최소 구현한다.
- [x] production command/UI를 변경하지 않는다.
- [x] rustfmt/boundary/diff check를 실행한다.
- [x] 관련 adapter/usecase/port 회귀를 실행한다.

## 11. Validation Checklist

- [x] create duplicate/restart history가 한 건이다.
- [x] update 후 history revision이 `[1,2]`다.
- [x] current pointer가 최신 version을 가리킨다.
- [x] committed snapshot body가 request와 같다.
- [x] stale conflict가 pointer/history를 바꾸지 않는다.
- [x] stale version snapshot이 일반 조회에 없다.
- [x] stale prepared payload가 cleanup된다.
- [x] committed/failed journal이 restart 뒤 동일하다.
- [x] 같은 terminal operation이 commit을 재실행하지 않는다.
- [x] 관련 테스트와 diff 검증이 통과한다.

## 12. Completion Report

- [x] 통합 흐름과 디스크 invariant를 요약한다.
- [x] 생성/수정 파일을 기록한다.
- [x] 최초/최종 테스트 결과를 기록한다.
- [x] restart/idempotency/conflict 증거를 기록한다.
- [x] recovery/command 전환 잔여 위험을 기록한다.
- [x] 다음 태스크 범위를 기록한다.

완료 결과:

- 실제 `CommitDocumentRevisionUsecase + LocalDocumentOperationJournal + GuardedDocumentRevisionCommit + LocalVersionStore + LocalCurrentDocumentVersionPointer` 조합을 temp filesystem에서 실행했다.
- create는 Fresh revision 1을 만들고 같은 process 및 adapter 전체 restart 뒤 동일 operation을 Replayed로 반환했으며 history는 한 건을 유지했다.
- update는 expected version 1에서 revision 2를 만들고 pointer, snapshot body, history `[1,2]`를 일치시켰다.
- stale update는 prepared payload를 cleanup하고 pointer/version 2/history `[1,2]`를 변경하지 않은 채 terminal Conflict를 저장했다. 같은 operation 재시도는 commit을 재실행하지 않고 Conflict를 replay했다.
- update와 Failed journal 모두 adapter 전체 restart 뒤 같은 상태로 readback됐다.
- 생성 파일: `crates/cabinet-adapters/tests/local_document_revision_commit_flow_tests.rs`.
- production 수정은 필요하지 않았다. 최초 통합 테스트 2개가 기존 계약만으로 통과했다.
- 최종 검증: local flow 2개, guarded adapter 8개, local journal 7개, common usecase 12개 테스트와 rustfmt, `git diff --check`가 통과했다.
- 남은 위험: journal Claimed 상태에서 process가 종료된 경우 common usecase 재요청은 안전을 위해 RecoveryRequired만 반환하며 자동으로 prepare/pointer/publication 상태를 판별해 재개하지 않는다.
- 다음 범위: 단일 Claimed operation을 durable prepared record와 pointer 상태로 복구해 publish/journal completion 또는 terminal conflict로 수렴시키는 recovery port/usecase를 구현한다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표 도달 여부를 확인한다.
- [x] 도달했다면 추가 태스크를 생성하지 않는다.
- [x] 미달성이면 task027 결과로 startup recovery 필요성을 평가한다.
- [x] 다음 기능을 2~3개 단위로 제한한다.
- [x] primary commit 후 failure/restart 검증을 포함한다.
- [x] `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 파일명을 `task028.md`로 결정한다.
- [x] task027 완료 후 task028을 생성한다.
- [x] task028 생성 후 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] local adapters를 같은 usecase에 안전하게 주입할 수 없으면 중지하고 재설계한다.
- [ ] restart 후 terminal result를 판별할 수 없으면 중지한다.
- [ ] stale conflict가 committed state를 변경하면 중지한다.
- [ ] 사용자 변경을 덮어써야 하면 중지한다.
- [ ] AGENTS 원칙과 충돌하면 중지한다.
- [ ] 외부 권한/비밀값/범위 밖 플랫폼 결정이 필요하면 중지한다.
