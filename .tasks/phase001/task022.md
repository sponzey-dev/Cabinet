# Task 022. Idempotent document revision commit usecase

## 1. Task Purpose

- [x] operation journal과 revision commit port를 일관된 순서로 조합하는 공통 usecase를 구현한다.
- [x] `.tasks/plan.md` Phase 2의 동일 operation 재시도 중복 방지와 Phase 4 recovery-required 기반 목표에 기여한다.
- [x] 완료 후 모든 mutation은 claim 없이 commit하거나 primary commit 뒤 journal 실패를 일반 실패로 반환할 수 없어야 한다.

## 2. Current Context

- [x] task020에서 commit/journal port 계약을 정의했고 task021에서 durable local journal adapter를 완성했다.
- [x] 현재 두 port를 조합하는 usecase가 없어 mutation별 순서와 idempotency 처리가 분산될 수 있다.
- [x] Claimed duplicate와 Committed duplicate는 서로 다른 처리 의미를 가진다.
- [x] 이번 태스크는 usecase orchestration만 구현하고 concrete local commit adapter와 기존 mutation 전환은 후속으로 분리한다.

## 3. Scope

### Included

- [x] claim -> commit -> journal complete 성공 순서를 구현한다.
- [x] Existing Committed는 기존 result를 반환하고 Existing Claimed는 RecoveryRequired로 반환한다.
- [x] commit success 후 journal complete failure를 RecoveryRequired로 분류하고 typed error/result를 제공한다.

### Excluded

- [x] LocalDocumentRevisionCommitPort 구현을 하지 않는다.
- [x] create/update/attach/link/unlink/restore 입력 DTO를 변경하지 않는다.
- [x] startup recovery worker를 구현하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2개 단위로만 구성한다.

### Functional Unit 1

- [x] 신규 operation을 claim하고 commit한 뒤 terminal result를 journal에 기록한다.
- [x] 입력은 DocumentRevisionCommitRequest이고 출력은 committed result와 Fresh 상태다.
- [x] 호출 순서가 claim, commit, complete이고 각각 한 번이면 성공이다.
- [x] journal claim 실패 뒤 commit을 호출하거나 complete를 먼저 호출하면 실패다.

### Functional Unit 2

- [x] duplicate/부분 성공을 idempotent 결과 또는 recovery-required로 분류한다.
- [x] 입력은 Existing journal record 또는 port failure이고 출력은 Replayed result/typed failure다.
- [x] Committed duplicate가 commit을 호출하지 않고 기존 result를 반환하면 성공이다.
- [x] Claimed duplicate나 commit 후 complete 실패에서 새 commit 재시도 또는 일반 Storage 실패를 반환하면 실패다.

## 5. Architecture Notes

- [x] 변경 계층은 usecase와 fake-port tests다.
- [x] usecase는 domain/port DTO에만 의존한다.
- [x] filesystem/pointer/serializer를 직접 접근하지 않는다.
- [x] commit 구현과 journal 구현은 trait object가 아닌 generic injected port로 교체 가능하게 한다.
- [x] ordering/idempotency 결정은 adapter가 아니라 usecase에 둔다.
- [x] 전역 상태/singleton/hidden I/O를 추가하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정/환경 변수를 추가하지 않는다.
- [x] retry/backoff를 usecase 내부에 숨겨 넣지 않는다.
- [x] ports는 함수 인자로 명시적으로 전달한다.
- [x] runtime 중간 정책 변경을 허용하지 않는다.
- [x] 테스트는 fake ports 상태를 직접 구성한다.
- [x] recovery policy는 후속 Phase 4 태스크로 넘긴다.

## 7. Logging Requirements

### Product Log

- [x] 이번 usecase에서 logger를 추가하지 않는다.
- [x] output/error는 상위 경계가 Fresh/Replayed/RecoveryRequired를 stable code로 기록할 수 있게 한다.
- [x] request record/body/identity 원문을 로그 payload로 만들지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] fake call trace는 테스트 메모리에만 둔다.
- [x] 향후 진단은 step/result kind만 사용해야 한다.
- [x] 기본 비활성 정책을 유지한다.

### Development Log

- [x] fake call sequence assertion으로 orchestration을 검증한다.
- [x] runtime print를 추가하지 않는다.
- [x] production 기본 경로에 개발 로그를 포함하지 않는다.

## 8. State Machine Requirements

- [x] 흐름은 Absent -> Claimed -> Committed로 진행한다.
- [x] Existing Committed는 Replayed terminal output이다.
- [x] Existing Claimed는 RecoveryRequired terminal failure다.
- [x] commit success/complete failure는 RecoveryRequired다.
- [x] claim/commit pre-primary failure는 typed Failed이며 commit error를 보존한다.
- [x] boolean duplicate/success flags를 사용하지 않는다.
- [x] full recovery transition은 Phase 4에서 확장한다.

## 9. TDD Plan

- [x] fresh success call order 실패 테스트를 먼저 작성한다.
- [x] committed duplicate no-commit replay 테스트를 작성한다.
- [x] claimed duplicate no-commit recovery-required 테스트를 작성한다.
- [x] identity conflict claim failure no-commit 테스트를 작성한다.
- [x] commit conflict/storage/recovery error mapping 테스트를 작성한다.
- [x] commit success 후 complete failure recovery-required 테스트를 작성한다.
- [x] fake commit/journal ports를 사용한다.
- [x] environment/filesystem/log dependency 부재를 source scan으로 검증한다.
- [x] 실패 확인 후 최소 usecase/output/error를 구현한다.
- [x] 통과 후 error mapping/call sequencing 중복을 정리한다.

## 10. Implementation Checklist

- [x] usecase tests를 먼저 작성한다.
- [x] usecase module/type 부재로 실패하는지 확인한다.
- [x] Fresh/Replayed output kind를 구현한다.
- [x] claim/commit/complete orchestration을 구현한다.
- [x] Existing record 분기와 invariant validation을 구현한다.
- [x] port error mapping과 stable code를 구현한다.
- [x] primary commit 후 failure를 RecoveryRequired로 구현한다.
- [x] concrete adapter/composition root를 변경하지 않는다.
- [x] targeted rustfmt와 boundary scan을 실행한다.
- [x] usecase/port/domain 회귀를 실행한다.

## 11. Validation Checklist

- [x] fresh 호출 순서가 claim->commit->complete다.
- [x] fresh에서 각 port mutation이 한 번이다.
- [x] committed duplicate가 기존 result를 replay한다.
- [x] claimed duplicate가 commit을 호출하지 않는다.
- [x] claim failure가 commit을 호출하지 않는다.
- [x] commit success/complete failure가 RecoveryRequired다.
- [x] fake ports로 외부 의존성을 대체할 수 있다.
- [x] filesystem/environment/global/log 의존이 없다.
- [x] 기능이 common commit usecase 범위로 제한됐다.
- [x] 관련 테스트와 `git diff --check`가 통과한다.

## 12. Completion Report

- [x] orchestration/output/error 계약을 요약한다.
- [x] 생성/수정 파일을 기록한다.
- [x] 최초 실패와 최종 테스트 결과를 기록한다.
- [x] fresh/replay/claimed/partial-success 경계를 기록한다.
- [x] local commit/recovery/usecase 전환 잔여 위험을 기록한다.
- [x] 다음 태스크 범위를 기록한다.

완료 결과:

- `CommitDocumentRevisionUsecase`가 신규 operation을 `claim -> commit -> complete` 순서로 처리하고 `Fresh` 결과를 반환한다.
- 완료된 동일 operation은 commit port를 재호출하지 않고 journal의 terminal result를 `Replayed`로 반환한다.
- claim만 남은 operation, primary commit port가 반환한 recovery 상태, primary commit 후 journal complete 실패는 모두 `document_revision.recovery_required`로 분류한다.
- 생성 파일: `crates/cabinet-usecases/src/document_revision_commit.rs`, `crates/cabinet-usecases/tests/commit_document_revision_tests.rs`.
- 수정 파일: `crates/cabinet-usecases/src/lib.rs`.
- 최초 RED: `cargo test -p cabinet-usecases --test commit_document_revision_tests`가 모듈 부재로 실패했다.
- 최종 검증: 유스케이스 9개, port 계약 4개, domain operation 3개 테스트와 usecase lib 회귀, rustfmt, boundary source scan, `git diff --check`가 통과했다.
- 남은 위험: concrete local commit adapter가 아직 없고 기존 create/update/attach/link/unlink/restore가 이 공통 경계를 사용하지 않는다. prepared snapshot과 pointer CAS 선형화도 아직 구현되지 않았다.
- 다음 범위: 일반 history에 노출되지 않는 prepared snapshot을 저장·조회·폐기하는 version staging port와 local adapter를 먼저 정의한다. pointer CAS와 mutation 전환은 후속 태스크로 분리한다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표 도달 여부를 확인한다.
- [x] 도달하면 추가 태스크를 생성하지 않는다.
- [x] 미달성이면 task022 실제 결과에서 Phase 2 잔여 목표를 평가한다.
- [x] 다음 기능을 2~3개 단위로 제한한다.
- [x] 실패 테스트와 검증을 포함한다.
- [x] `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 파일명을 `task023.md`로 결정한다.
- [x] task022 완료 후 task023을 생성한다.
- [x] task023 생성 후 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] primary commit 후 failure를 구분할 수 없으면 중지한다.
- [ ] fake ports로 call order를 검증할 수 없으면 중지한다.
- [ ] usecase가 concrete filesystem/journal을 요구하면 중지하고 재설계한다.
- [ ] AGENTS 원칙과 충돌하면 중지한다.
- [ ] 사용자 기존 변경을 보존할 수 없으면 중지한다.
- [ ] 외부 권한/비밀값/범위 밖 플랫폼 결정이 필요하면 중지한다.
