# Task 028. Claimed document revision operation recovery

## 1. Task Purpose

- [x] restart 후 Claimed 상태로 남은 단일 document revision operation을 prepared payload와 authoritative pointer로 재개한다.
- [x] `.tasks/plan.md` Phase 4의 primary commit 전/후 durable recovery와 동일 operation idempotency 목표에 기여한다.
- [x] 완료 후 Claimed operation은 명시적 recovery 실행으로 Committed, Failed, 또는 RecoveryRequired 중 하나로 판정되어야 한다.

## 2. Current Context

- [x] task027에서 terminal Committed/Failed replay는 증명했지만 Claimed 재요청은 common usecase가 RecoveryRequired로 중단한다.
- [x] guarded adapter는 current=expected에서 CAS를 재시도하고 current=next에서 publication을 재개할 수 있다.
- [x] recovery usecase가 journal identity와 prepared record를 concrete adapter에 안전하게 전달할 port가 없다.
- [x] startup 전체 scan/batch orchestration은 단일 operation recovery가 완성된 뒤 분리해야 한다.

## 3. Scope

### Included

- [x] identity로 prepared record를 복원해 guarded commit을 재개하는 recovery port 계약을 정의한다.
- [x] Claimed journal을 recovery port로 실행하고 success/failure를 terminal journal에 기록하는 usecase를 구현한다.
- [x] local restart에서 pre-primary Claimed와 already-primary-committed Claimed를 모두 복구 검증한다.

### Excluded

- [x] journal directory 전체 scan/startup batch worker를 구현하지 않는다.
- [x] projection repair를 실행하지 않는다.
- [x] desktop bootstrap에 recovery를 연결하지 않는다.

## 4. Functional Units

이번 태스크는 기능 3개 단위로만 구성한다.

### Functional Unit 1

- [x] `DocumentRevisionRecoveryPort::recover_revision(identity)` 계약을 정의한다.
- [x] guarded adapter는 operation의 prepared record를 읽고 commit request를 재구성한다.
- [x] prepared 누락/손상은 RecoveryRequired이며 payload identity mismatch는 IdentityMismatch다.
- [x] current expected/next 판정은 기존 guarded commit 경계를 재사용한다.

### Functional Unit 2

- [x] recovery usecase가 journal record를 load하고 상태별 outcome을 반환한다.
- [x] Committed는 AlreadyCommitted result, Failed는 TerminalFailure, Claimed는 recovery 실행 대상이다.
- [x] recovery success는 journal complete 후 Recovered result다.
- [x] journal 누락/저장 실패/complete 실패는 typed NotFound/JournalUnavailable/RecoveryRequired다.

### Functional Unit 3

- [x] recovery commit Conflict/IdentityMismatch는 Failed terminal로 기록한다.
- [x] StorageUnavailable/RecoveryRequired는 Claimed를 유지하고 RecoveryRequired를 반환한다.
- [x] pre-primary restart는 CAS+publish, post-primary restart는 publish만 수행해 같은 revision으로 수렴한다.
- [x] recovery 재실행은 AlreadyCommitted이며 revision/history를 중복 생성하지 않는다.

## 5. Architecture Notes

- [x] 변경 계층은 port, usecase, guarded adapter, local integration tests다.
- [x] usecase는 filesystem/current pointer/prepared schema를 알지 못한다.
- [x] guarded adapter만 preparation+pointer+publication을 조합한다.
- [x] journal terminalization은 usecase 책임으로 유지한다.
- [x] UI/bootstrap/worker는 이번 태스크에 포함하지 않는다.
- [x] external I/O는 injected ports 뒤에 둔다.

## 6. Configuration Rules

- [x] 외부 설정/환경 변수를 추가하지 않는다.
- [x] recovery 대상 operation ID와 ports를 명시적 인자로 전달한다.
- [x] retry/backoff를 숨겨 추가하지 않는다.
- [x] runtime 중간 설정 변경을 허용하지 않는다.
- [x] local test는 같은 root로 adapter를 재생성한다.
- [x] batch limit은 후속 startup scan 태스크에서 불변 policy로 정의한다.

## 7. Logging Requirements

### Product Log

- [x] 내부 logger를 추가하지 않는다.
- [x] outcome/error stable code로 상위 bootstrap이 recovery 결과를 기록할 수 있게 한다.
- [x] body/title/path/attachment 원문을 포함하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] 향후 state와 operation count만 허용한다.
- [x] prepared payload를 기록하지 않는다.
- [x] 기본 비활성 정책을 유지한다.

### Development Log

- [x] fake call order와 local restart assertion을 사용한다.
- [x] runtime print를 추가하지 않는다.
- [x] production 기본 경로에 개발 로그를 포함하지 않는다.

## 8. State Machine Requirements

- [x] Committed -> AlreadyCommitted, Failed -> TerminalFailure로 읽기 전용 반환한다.
- [x] Claimed -> Recovering -> Committed 또는 Failed를 허용한다.
- [x] Claimed -> Recovering -> RecoveryRequired는 Claimed를 유지한다.
- [x] current=expected는 primary commit 재시도, current=next는 publication 재개다.
- [x] 다른 current는 Conflict -> Failed다.
- [x] terminal state overwrite를 금지한다.
- [x] boolean recovery flags를 사용하지 않는다.

## 9. TDD Plan

- [x] recovery port contract 테스트를 먼저 작성한다.
- [x] usecase Committed/Failed/Claimed 상태 분기 테스트를 작성한다.
- [x] recovery success complete call order 테스트를 작성한다.
- [x] Conflict terminal fail과 RecoveryRequired Claimed 유지 테스트를 작성한다.
- [x] local pre-primary Claimed restart recovery 테스트를 작성한다.
- [x] local current=next/history-missing restart recovery 테스트를 작성한다.
- [x] repeated recovery no-duplicate 테스트를 작성한다.
- [x] fake/local ports로 외부 의존성을 대체한다.
- [x] RED 후 최소 계약/usecase/adapter 구현을 작성한다.
- [x] 통과 후 error mapping 중복을 정리한다.

## 10. Implementation Checklist

- [x] port/usecase/local 실패 테스트를 먼저 작성한다.
- [x] RED 결과를 기록한다.
- [x] recovery port와 guarded adapter impl을 작성한다.
- [x] recovery input/output/error usecase를 작성한다.
- [x] journal state 분기와 terminalization을 구현한다.
- [x] pre/post-primary local restart 복구를 구현한다.
- [x] repeated recovery idempotency를 검증한다.
- [x] bootstrap/batch scan을 변경하지 않는다.
- [x] rustfmt/boundary/diff check를 실행한다.
- [x] commit/journal/version 회귀를 실행한다.

## 11. Validation Checklist

- [x] Committed recovery가 write 없이 AlreadyCommitted다.
- [x] Failed recovery가 commit 없이 TerminalFailure다.
- [x] pre-primary Claimed가 revision을 commit한다.
- [x] current=next Claimed가 history publication을 완료한다.
- [x] stale current가 Failed Conflict로 수렴한다.
- [x] unknown partial failure가 Claimed를 유지한다.
- [x] recovery 반복이 history를 중복 생성하지 않는다.
- [x] restart 뒤 journal/result/current/history가 일치한다.
- [x] usecase에 filesystem/serde/환경 의존이 없다.
- [x] 관련 테스트와 diff 검증이 통과한다.

## 12. Completion Report

- [x] recovery 계약과 상태 전이를 요약한다.
- [x] 생성/수정 파일을 기록한다.
- [x] 최초/최종 테스트 결과를 기록한다.
- [x] pre/post-primary restart 증거를 기록한다.
- [x] startup scan/projection 잔여 위험을 기록한다.
- [x] 다음 태스크 범위를 기록한다.

완료 결과:

- `DocumentRevisionRecoveryPort`는 journal identity로 durable prepared record를 읽고 기존 guarded commit 경계를 재사용해 CAS/publication을 재개한다.
- `RecoverDocumentRevisionOperationUsecase`는 Committed를 `AlreadyCommitted`, Failed를 stable terminal error, Claimed success를 `Recovered`로 반환한다.
- Claimed recovery의 Conflict/IdentityMismatch는 durable Failed terminal로 기록하고, StorageUnavailable/RecoveryRequired는 Claimed를 유지한다.
- 실제 local restart에서 current가 expected인 pre-primary 중단은 CAS+publication을 수행했고, current가 next인 post-primary 중단은 publication을 재개했다.
- 두 local recovery 모두 history 한 건, pointer version 1, journal Committed로 수렴했으며 재실행은 `AlreadyCommitted`로 write 없이 종료됐다.
- 생성 파일: `crates/cabinet-usecases/src/document_revision_recovery.rs`, usecase recovery test, local recovery integration test.
- 수정 파일: document revision commit port, guarded commit adapter, usecase lib export.
- 최초 RED: recovery port와 usecase module 부재로 실패했다.
- 최종 검증: recovery usecase 4개, local pre/post-primary restart 1개(2 scenario), local flow 2개, guarded adapter 8개, local journal 7개, common commit 12개, port 5개 테스트와 boundary scan, rustfmt, `git diff --check`가 통과했다.
- 남은 위험: startup에서 Claimed operation ID를 bounded하게 발견하는 scan contract와 bootstrap 실행 연결, projection recovery는 아직 없다.
- 다음 범위: journal이 terminal record를 전체 payload 없이 bounded page로 열거하고 startup recovery runner가 Claimed만 제한된 batch로 처리하게 한다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표 도달 여부를 확인한다.
- [x] 도달했다면 추가 태스크를 생성하지 않는다.
- [x] 미달성이면 task028 결과에서 startup bounded recovery scan을 평가한다.
- [x] 다음 기능을 2~3개 단위로 제한한다.
- [x] bootstrap/restart 검증을 포함한다.
- [x] `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 파일명을 `task029.md`로 결정한다.
- [x] task028 완료 후 task029를 생성한다.
- [x] task029 생성 후 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] Claimed의 prepared identity를 복구할 수 없으면 중지한다.
- [ ] pre/post-primary 상태를 pointer로 판별할 수 없으면 중지한다.
- [ ] recovery가 terminal state를 덮어써야 하면 중지한다.
- [ ] 사용자 변경을 덮어써야 하면 중지한다.
- [ ] AGENTS 원칙과 충돌하면 중지한다.
- [ ] 외부 권한/비밀값/범위 밖 플랫폼 결정이 필요하면 중지한다.
