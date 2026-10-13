# Task 026. Guarded document revision commit adapter

## 1. Task Purpose

- [x] prepared version, expected-current pointer CAS, history publication을 하나의 `DocumentRevisionCommitPort` 구현으로 조합한다.
- [x] `.tasks/plan.md` Section 3.4와 Phase 4의 primary commit 선형화 지점을 current pointer CAS 성공으로 고정한다.
- [x] 완료 후 CAS 전 확정 conflict는 무변경 Conflict이고 CAS 후 publication 실패는 RecoveryRequired로 구분되어야 한다.

## 2. Current Context

- [x] task023은 durable prepare, task024는 idempotent publication, task025는 deterministic terminal failure journal을 완성했다.
- [x] current pointer port는 compare-and-set과 current load를 제공하지만 세 경계를 조합하는 concrete commit port가 없다.
- [x] common commit usecase는 concrete port의 Conflict를 terminal fail로, RecoveryRequired를 claimed recovery 상태로 처리한다.
- [x] 기존 authoring은 version append 후 pointer를 바꾸므로 아직 새 commit port로 전환되지 않았다.

## 3. Scope

### Included

- [x] injected version lifecycle(preparation+publication)과 current pointer를 조합하는 guarded commit adapter를 구현한다.
- [x] create MustNotExist와 update 계열 MustMatch guard를 pointer CAS expected 값으로 정확히 변환한다.
- [x] CAS conflict/error와 publication failure를 Conflict/StorageUnavailable/RecoveryRequired로 분류하고 retry recovery를 지원한다.

### Excluded

- [x] operation journal을 adapter 내부에서 직접 접근하지 않는다.
- [x] document/search/link/graph/attachment projection을 갱신하지 않는다.
- [x] create/update/attach/link/unlink/restore composition root를 전환하지 않는다.

## 4. Functional Units

이번 태스크는 기능 3개 단위로만 구성한다.

### Functional Unit 1

- [x] request record를 operation별 prepared storage에 저장하고 expected current를 CAS에 전달한다.
- [x] 입력은 `DocumentRevisionCommitRequest`, 출력은 version/revision commit result다.
- [x] 호출 순서가 prepare -> pointer CAS -> publish이고 identity/record가 일치하면 성공이다.
- [x] prepare invalid/conflict/storage 오류는 pointer를 호출하지 않고 typed pre-primary error로 반환한다.

### Functional Unit 2

- [x] pointer CAS Conflict 뒤 authoritative current를 읽어 stale conflict와 already-primary-committed recovery를 구분한다.
- [x] current가 next version이면 publication을 재개하고, 다른 version/없음이면 prepared cleanup을 시도한 뒤 Conflict다.
- [x] pointer storage error 뒤 current가 expected 그대로임을 확인하면 StorageUnavailable, next면 publication recovery다.
- [x] current readback도 실패하거나 expected/next 이외이면 RecoveryRequired다.

### Functional Unit 3

- [x] CAS 성공 또는 already-next 판정 후 publication을 실행하고 결과 invariant를 검증한다.
- [x] publication error나 version/revision mismatch는 RecoveryRequired다.
- [x] 성공 result는 request record의 immutable version/revision과 같아야 한다.
- [x] primary commit 이후 prepared payload를 삭제하지 않고 journal/recovery 완료까지 유지한다.

## 5. Architecture Notes

- [x] 변경 계층은 infrastructure adapter와 fake-port integration tests다.
- [x] adapter는 `VersionPreparationPort + VersionPublicationPort`와 `CurrentDocumentVersionPointerPort` trait에만 의존한다.
- [x] operation journal orchestration은 common usecase 책임으로 유지한다.
- [x] filesystem/serde/UI/domain mutation 규칙을 adapter에 추가하지 않는다.
- [x] adapter는 주입된 mutable references를 사용해 composition root가 port 수명을 관리하게 한다.
- [x] expected-current 정책은 domain enum을 pointer의 Option expected로만 mapping한다.

## 6. Configuration Rules

- [x] 외부 설정/환경 변수를 추가하지 않는다.
- [x] version lifecycle과 pointer는 constructor 인자로 명시적으로 주입한다.
- [x] retry/backoff/cleanup 설정을 숨겨 추가하지 않는다.
- [x] runtime 중간 adapter 교체나 global lookup을 허용하지 않는다.
- [x] 테스트는 deterministic fake port 상태를 직접 구성한다.
- [x] local concrete storage path는 이 adapter가 알지 못한다.

## 7. Logging Requirements

### Product Log

- [x] adapter 내부 logger를 추가하지 않는다.
- [x] 상위 usecase가 Conflict/RecoveryRequired stable code를 기록하게 한다.
- [x] identity/body/title/path/attachment 원문을 포함하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] fake call trace는 테스트 메모리에만 둔다.
- [x] 향후 step 정보는 Prepared/CAS/Published enum으로 제한한다.
- [x] 기본 비활성 정책을 유지한다.

### Development Log

- [x] call order와 failure injection assertion으로 검증한다.
- [x] runtime print를 추가하지 않는다.
- [x] production 기본 경로에 개발 로그를 포함하지 않는다.

## 8. State Machine Requirements

- [x] 흐름은 Requested -> Prepared -> PrimaryCommitted -> Published다.
- [x] prepare failure는 pre-primary Failed/Conflict다.
- [x] CAS stale mismatch는 Conflict이며 pointer/history를 변경하지 않는다.
- [x] CAS current=next는 PrimaryCommitted recovery state다.
- [x] PrimaryCommitted 이후 publication failure/mismatch는 RecoveryRequired다.
- [x] pointer error 후 authoritative state를 판별할 수 없으면 RecoveryRequired다.
- [x] 상태를 boolean 조합으로 저장하지 않고 call result/current comparison으로 결정한다.

## 9. TDD Plan

- [x] success call order prepare/CAS/publish 테스트를 먼저 작성한다.
- [x] prepare failure no-pointer 테스트를 작성한다.
- [x] stale CAS conflict cleanup/no-publication 테스트를 작성한다.
- [x] CAS conflict + current next publication recovery 테스트를 작성한다.
- [x] pointer storage error + current expected/next/unknown 분류 테스트를 작성한다.
- [x] publication failure RecoveryRequired 테스트를 작성한다.
- [x] publication result mismatch RecoveryRequired 테스트를 작성한다.
- [x] create/update expected guard mapping 테스트를 작성한다.
- [x] RED 후 최소 generic adapter/error mapping을 구현한다.
- [x] 통과 후 pointer recovery 판정 중복을 정리한다.

## 10. Implementation Checklist

- [x] fake lifecycle/pointer 기반 실패 테스트를 먼저 작성한다.
- [x] module/type 부재 RED를 기록한다.
- [x] guarded commit adapter constructor와 trait impl을 작성한다.
- [x] prepare error mapping을 구현한다.
- [x] expected-current CAS mapping을 구현한다.
- [x] conflict/error current readback recovery 판정을 구현한다.
- [x] publication 실행/result invariant를 구현한다.
- [x] journal/filesystem/UI dependency를 추가하지 않는다.
- [x] rustfmt/boundary/diff check를 실행한다.
- [x] commit/preparation/publication/pointer 회귀를 실행한다.

## 11. Validation Checklist

- [x] fresh success 순서가 prepare -> CAS -> publish다.
- [x] create는 expected None, update 계열은 expected version을 CAS에 전달한다.
- [x] prepare failure가 pointer/publication을 호출하지 않는다.
- [x] stale conflict가 publication을 호출하지 않는다.
- [x] already-next state가 publication을 재개한다.
- [x] primary commit 후 failure가 RecoveryRequired다.
- [x] publication mismatch가 성공으로 반환되지 않는다.
- [x] adapter가 journal/filesystem/환경 변수에 의존하지 않는다.
- [x] fake ports로 모든 외부 의존성을 대체한다.
- [x] 관련 테스트와 diff 검증이 통과한다.

## 12. Completion Report

- [x] commit 순서와 선형화 지점을 요약한다.
- [x] 생성/수정 파일을 기록한다.
- [x] 최초 실패와 최종 테스트 결과를 기록한다.
- [x] pre/post-primary 오류 경계를 기록한다.
- [x] recovery/composition 전환 잔여 위험을 기록한다.
- [x] 다음 태스크 범위를 기록한다.

완료 결과:

- `GuardedDocumentRevisionCommit`은 injected version lifecycle과 current pointer를 `prepare -> pointer CAS -> publish` 순서로 호출한다.
- `MustNotExist`는 pointer expected `None`, `MustMatch(version)`은 해당 version을 expected 값으로 전달한다. CAS 성공이 primary commit 선형화 지점이다.
- prepare InvalidRecord/Conflict/Storage는 pre-primary typed error로 반환하고 pointer/publication을 호출하지 않는다.
- CAS Conflict 뒤 current가 next이면 이미 primary commit된 recovery로 판단해 publication을 재개한다. 다른 current이면 prepared cleanup을 시도하고 Conflict를 반환한다.
- pointer 오류 뒤 current가 expected 그대로면 StorageUnavailable, next이면 publication recovery, expected/next 이외이거나 readback 불가면 RecoveryRequired다.
- CAS 성공 이후 publication 오류 또는 version/revision result mismatch는 항상 RecoveryRequired이며 prepared payload를 유지한다.
- 생성 파일: `crates/cabinet-adapters/src/guarded_document_revision_commit.rs`, failure-injection adapter test.
- 수정 파일: `crates/cabinet-adapters/src/lib.rs`.
- 최초 RED: guarded adapter module/type 부재로 테스트가 실패했다.
- 최종 검증: guarded adapter 8개, local pointer 4개, preparation 6개, publication 6개, common usecase 12개, port 5개 테스트와 boundary scan, rustfmt, `git diff --check`가 통과했다.
- 남은 위험: 실제 local journal/store/pointer 조합의 restart/idempotency 통합 증거와 Claimed RecoveryRequired operation을 자동 재개하는 startup recovery가 아직 없다.
- 다음 범위: common commit usecase + local journal + guarded adapter + local version/pointer를 통합해 create/update/retry/stale conflict/restart를 검증한다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표 도달 여부를 확인한다.
- [x] 도달했다면 추가 태스크를 생성하지 않는다.
- [x] 미달성이면 task026 실제 결과에서 end-to-end journal commit 검증을 평가한다.
- [x] 다음 기능을 2~3개 단위로 제한한다.
- [x] local restart/failure injection을 포함한다.
- [x] `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 파일명을 `task027.md`로 결정한다.
- [x] task026 완료 후 task027을 생성한다.
- [x] task027 생성 후 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] pointer CAS 선형화 지점을 명확히 판별할 수 없으면 중지한다.
- [ ] CAS 후 publication failure를 RecoveryRequired로 구분할 수 없으면 중지한다.
- [ ] common usecase와 journal 책임을 분리할 수 없으면 중지한다.
- [ ] 사용자 변경을 덮어써야 하면 중지한다.
- [ ] AGENTS 원칙과 충돌하면 중지한다.
- [ ] 외부 권한/비밀값/범위 밖 플랫폼 결정이 필요하면 중지한다.
