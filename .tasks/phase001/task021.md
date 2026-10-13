# Task 021. Durable local document operation journal

## 1. Task Purpose

- [x] document operation claim과 committed result를 process restart 뒤에도 보존하는 local journal adapter를 구현한다.
- [x] `.tasks/plan.md` Phase 2의 mutation idempotency record와 Phase 4 recovery 기반 목표에 기여한다.
- [x] 완료 후 동일 operation 재시도는 새 mutation을 만들지 않고 기존 claimed/committed record를 읽을 수 있어야 한다.

## 2. Current Context

- [x] task020에서 operation identity와 journal port의 claim/load/complete 계약을 완성했다.
- [x] 현재 구현체가 없어 모든 mutation 재시도는 process memory 밖에서 중복 여부를 알 수 없다.
- [x] local adapter에는 atomic text replacement와 serde dependency가 이미 있다.
- [x] 이번 태스크는 journal persistence만 구현하고 revision primary commit orchestration은 후속으로 분리한다.

## 3. Scope

### Included

- [x] operation별 schema-versioned journal record를 local filesystem에 저장하고 strict parse한다.
- [x] claim/load가 same identity Existing과 different identity conflict를 restart 뒤에도 구분한다.
- [x] claimed record만 committed result로 atomic 교체하고 terminal record 재완료를 거부한다.

### Excluded

- [x] DocumentRevisionCommitPort 구현과 mutation usecase 전환을 하지 않는다.
- [x] PrimaryCommitted 이후 projection recovery step을 저장하지 않는다.
- [x] stale lock 자동 삭제/관리 UI를 구현하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2개 단위로만 구성한다.

### Functional Unit 1

- [x] claim identity를 operation ID 기반 파일에 atomic하게 생성하고 load/duplicate를 strict mapping한다.
- [x] 입력은 DocumentOperationIdentity이고 출력은 Claimed/Existing 또는 typed error다.
- [x] restart 뒤 same identity Existing, different identity IdentityConflict이면 성공이다.
- [x] body/title/path/asset label을 journal에 저장하면 실패다.

### Functional Unit 2

- [x] claimed file을 committed result로 atomic 교체하고 restart 뒤 terminal result를 복원한다.
- [x] 입력은 operation ID와 commit result이고 출력은 unit 또는 NotClaimed/AlreadyCompleted/Corrupted error다.
- [x] claim 없이 complete가 실패하고 complete 재시도가 기존 result를 보존하면 성공이다.
- [x] parse 오류를 missing record로 숨기거나 terminal result를 덮어쓰면 실패다.

## 5. Architecture Notes

- [x] 변경 계층은 infrastructure adapter와 adapter contract tests다.
- [x] adapter DTO가 JSON schema와 domain/port value 사이 mapping을 담당한다.
- [x] domain/port/usecase에 serde/path/filesystem 타입을 추가하지 않는다.
- [x] filesystem 접근은 adapter 내부에만 둔다.
- [x] operation별 lock과 atomic replacement로 claim/complete 임계구역을 보호한다.
- [x] global singleton/mutable map을 사용하지 않는다.

## 6. Configuration Rules

- [x] journal root는 constructor 인자로 명시적으로 받는다.
- [x] schema version과 파일 확장자는 adapter 상수로 고정한다.
- [x] 외부 설정 파일/환경 변수를 추가하지 않는다.
- [x] process 중간에 root/schema 정책을 변경하지 않는다.
- [x] 테스트는 temp root를 직접 전달한다.
- [x] root 생성은 adapter가 첫 write 시 자동 수행한다.

## 7. Logging Requirements

### Product Log

- [x] adapter가 직접 로그를 남기지 않는다.
- [x] stable journal error code만 상위 경계가 mapping할 수 있게 한다.
- [x] operation ID/path/document ID 원문을 오류 문자열에 넣지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] journal JSON/identity/result 전체 dump를 금지한다.
- [x] 향후 진단은 state/mutation kind/count만 사용해야 한다.
- [x] 기본 비활성 정책을 유지한다.

### Development Log

- [x] adapter test assertion으로 persistence를 검증한다.
- [x] runtime print를 추가하지 않는다.
- [x] production 기본 경로에 개발 로그를 포함하지 않는다.

## 8. State Machine Requirements

- [x] persisted state는 Claimed와 Committed로 명시한다.
- [x] absent -> Claimed -> Committed 전이만 허용한다.
- [x] Committed -> Committed는 AlreadyCompleted로 거부한다.
- [x] malformed state/result 조합은 CorruptedJournal이다.
- [x] different identity가 기존 operation을 덮어쓰지 않는다.
- [x] boolean state flags를 serializer에 사용하지 않는다.
- [x] recovery-required 단계 확장은 후속 태스크에서 schema-additive로 수행한다.

## 9. TDD Plan

- [x] claim/restart/load failure test를 먼저 작성한다.
- [x] same identity Existing과 different identity conflict 테스트를 작성한다.
- [x] complete-before-claim과 complete-twice 테스트를 작성한다.
- [x] committed result restart round-trip 테스트를 작성한다.
- [x] malformed JSON/schema/state/identity/result 테스트를 작성한다.
- [x] journal 파일에 민감 payload field가 없는 테스트를 작성한다.
- [x] actual temp filesystem adapter를 사용한다.
- [x] environment/log/global state 부재를 source scan으로 검증한다.
- [x] 실패 확인 후 최소 DTO/mapper/locking을 구현한다.
- [x] 통과 후 lock cleanup/read mapping 중복을 정리한다.

## 10. Implementation Checklist

- [x] adapter tests를 먼저 작성한다.
- [x] adapter module/type 부재로 실패하는지 확인한다.
- [x] schema DTO와 strict serializer/parser를 구현한다.
- [x] operation path encoding과 root auto-create를 구현한다.
- [x] claim/load identity 비교를 구현한다.
- [x] claimed->committed atomic replacement를 구현한다.
- [x] corruption/stable error mapping을 구현한다.
- [x] raw payload/log를 추가하지 않는다.
- [x] targeted rustfmt와 boundary scan을 실행한다.
- [x] port/domain/adapter 회귀를 실행한다.

## 11. Validation Checklist

- [x] claim이 restart 뒤 복원된다.
- [x] same/different identity duplicate가 구분된다.
- [x] claim 없는 complete가 거부된다.
- [x] committed result가 restart 뒤 복원된다.
- [x] terminal result가 덮어써지지 않는다.
- [x] malformed schema/state/result가 거부된다.
- [x] journal에 body/title/path/attachment label이 없다.
- [x] filesystem/serde가 adapter 밖으로 새지 않는다.
- [x] 기능이 durable journal adapter 범위로 제한됐다.
- [x] 관련 테스트와 `git diff --check`가 통과한다.

## 12. Completion Report

- [x] `LocalDocumentOperationJournal`이 schema version 1 JSON으로 identity, guard, Claimed/Committed state, commit result만 저장하도록 구현했다.
- [x] operation별 lock 파일과 bounded transient-lock retry로 claim/complete 임계구역을 보호하고 record는 atomic replacement로 기록한다.
- [x] load는 NotFound만 missing으로 처리하고 malformed schema/state/identity/result는 CorruptedJournal로 거부한다.
- [x] same identity duplicate는 Existing, different identity는 IdentityConflict이며 terminal result는 AlreadyCompleted로 보호한다.
- [x] adapter module/export와 integration test를 생성했다.
- [x] adapter module 부재와 concurrent claim StorageUnavailable 실패를 먼저 확인한 뒤 최소 구현과 lock retry를 추가했다.
- [x] journal adapter 5개, port contract 4개, domain operation 3개, adapter boundary 1개 테스트를 통과시켰다.
- [x] restart claimed/committed round-trip, concurrent one-Claimed/one-Existing, corruption, payload field 비노출을 검증했다.
- [x] source boundary scan과 `git diff --check`를 통과해 serde/filesystem/thread가 adapter 밖으로 새지 않음을 확인했다.
- [x] stale lock recovery, PrimaryCommitted recovery step과 actual commit orchestration은 후속 태스크로 남아 있다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표는 commit orchestration/usecase 전환과 이후 단계가 남아 있어 미달성임을 확인했다.
- [x] 목표 미달성이므로 루프를 계속한다.
- [x] journal과 commit port를 idempotent하게 조합하는 usecase가 없는 실제 간극을 다음 우선 작업으로 선택했다.
- [x] 다음 태스크를 claim/commit/complete 성공 경로와 duplicate/recovery-required 실패 경로의 기능 2개로 제한한다.
- [x] completed duplicate no-commit, claimed duplicate no-commit, commit success+journal failure 테스트를 포함한다.
- [x] usecase가 두 port만 소비하므로 `AGENTS.md` 의존 방향과 충돌하지 않음을 확인했다.
- [x] 다음 파일명을 `task022.md`로 결정했다.
- [x] task021 완료 후 task022를 생성한다.
- [x] task022 생성 후 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] atomic claim/complete를 local adapter에서 보장할 수 없으면 중지한다.
- [ ] restart persistence를 테스트할 수 없으면 중지한다.
- [ ] journal에 raw document payload가 필요하면 중지하고 재설계한다.
- [ ] AGENTS 원칙과 충돌하면 중지한다.
- [ ] 사용자 기존 변경을 보존할 수 없으면 중지한다.
- [ ] 외부 권한/비밀값/범위 밖 플랫폼 결정이 필요하면 중지한다.
