# Task 034. Attachment-preserving update document revision usecase

## 1. Task Purpose

- [x] expected-current immutable snapshot을 기준으로 본문만 변경하고 첨부 관계를 보존하는 update revision command를 제공한다.
- [x] `.tasks/plan.md` Phase 2의 update internal metadata 생성, expected-current guard, common commit/journal 멱등성을 구현한다.
- [x] 완료 후 update presentation input에서 version/snapshot/revision/timestamp 생성 책임이 제거된 대체 경계가 준비되어야 한다.

## 2. Current Context

- [x] create revision 경로는 local restart까지 검증됐다.
- [x] 기존 `UpdateDocumentUsecase`는 caller가 version/snapshot ID를 만들고 attachment state를 `LegacyUnknown`으로 기록한다.
- [x] `VersionStore` port는 expected version의 immutable body와 attachment state를 조회할 수 있다.
- [x] update는 stale expected current에서 어떤 metadata/commit도 실행하지 않아야 한다.

## 3. Scope

### Included

- [x] operation/workspace/document/expected-current/body/author/summary만 받는 update revision input을 정의한다.
- [x] expected snapshot을 조회하고 attachment state를 그대로 새 snapshot에 복사한다.
- [x] fresh/replay/claimed/changed-payload/stale/missing snapshot을 fake ports로 검증한다.

### Excluded

- [x] existing update API와 desktop transport를 제거하지 않는다.
- [x] title/path/search/link/graph/current record projection을 갱신하지 않는다.
- [x] local update runtime composition은 구현하지 않는다.

## 4. Functional Units

이번 태스크는 기능 3개 단위로만 구성한다.

### Functional Unit 1

- [x] update input은 expected current version을 opaque string token으로 받고 내부 metadata는 받지 않는다.
- [x] body/identity/author/summary를 domain type으로 검증한다.
- [x] `VersionStore`에서 workspace/document/expected version snapshot을 읽는다.
- [x] snapshot 없음은 NotFound, storage/corruption은 StorageUnavailable이다.

### Functional Unit 2

- [x] fingerprint는 Update kind, MustMatch expected, normalized new body, preserved attachment state를 포함한다.
- [x] existing Committed는 metadata 전에 replay하고 Claimed는 RecoveryRequired다.
- [x] 같은 operation의 body 또는 expected token 변경은 OperationConflict다.
- [x] journal terminal record를 덮어쓰지 않는다.

### Functional Unit 3

- [x] fresh update는 metadata를 내부 생성하고 expected snapshot의 attachment state를 새 snapshot에 복사한다.
- [x] known attachments와 LegacyUnknown을 각각 손실 없이 보존한다.
- [x] common commit이 expected pointer CAS와 durable publication을 담당한다.
- [x] 출력은 outcome, opaque version, user-facing revision만 반환한다.

## 5. Architecture Notes

- [x] 변경 계층은 usecase와 usecase tests다.
- [x] snapshot read는 `VersionStore` port를 통해 수행한다.
- [x] usecase는 filesystem/JSON/current pointer concrete adapter를 알지 못한다.
- [x] commit/journal/metadata/fingerprint port를 create와 동일하게 재사용한다.
- [x] attachment bytes는 읽거나 복제하지 않고 association references만 복사한다.
- [x] projection 책임은 별도 후속 usecase에 둔다.

## 6. Configuration Rules

- [x] body policy는 constructor에서 불변으로 받는다.
- [x] 모든 외부 dependency는 execute 인자로 명시적으로 전달한다.
- [x] 환경 변수와 외부 설정 파일을 추가하지 않는다.
- [x] runtime 중간 expected-current/body policy 변경을 허용하지 않는다.
- [x] 테스트는 fake snapshot store와 deterministic sources를 사용한다.
- [x] global repository/time/ID를 사용하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] 이 slice에 logger를 추가하지 않는다.
- [x] stable error/outcome만 상위 경계에 반환한다.
- [x] body/attachment label/fingerprint/internal ID를 기록하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] 향후 snapshot state kind와 reference count만 허용한다.
- [x] 기본 비활성 정책을 유지한다.
- [x] 사용자 데이터 원문을 기록하지 않는다.

### Development Log

- [x] fake call trace와 record assertion으로 검증한다.
- [x] runtime print를 추가하지 않는다.
- [x] production 기본 경로에 개발 로그를 포함하지 않는다.

## 8. State Machine Requirements

- [x] Section 9.5 generic mutation state를 재사용한다.
- [x] Requested -> Validating -> LoadingExpectedSnapshot -> PreparingRevision -> commit 결과를 명시한다.
- [x] missing snapshot은 pre-primary Failed/NotFound다.
- [x] Claimed retry는 RecoveryRequired, terminal result는 replay다.
- [x] stale pointer는 guarded commit의 Conflict로 종료한다.
- [x] boolean 조합으로 snapshot/replay 상태를 관리하지 않는다.

## 9. TDD Plan

- [x] internal metadata 없는 input과 known attachment preservation 테스트를 먼저 작성한다.
- [x] LegacyUnknown preservation 테스트를 작성한다.
- [x] missing snapshot/storage failure가 metadata 전 short-circuit되는 테스트를 작성한다.
- [x] Committed/Claimed/changed payload journal 분기 테스트를 작성한다.
- [x] stale commit conflict error mapping을 테스트한다.
- [x] fake VersionStore와 generator/commit/journal로 외부 I/O를 대체한다.
- [x] RED 후 최소 update usecase를 구현한다.
- [x] create/commit/metadata 회귀를 실행한다.
- [x] source boundary와 diff 검증을 실행한다.
- [x] 통과 후 create/update 공통화 후보를 기록하되 동작 변경과 섞지 않는다.

## 10. Implementation Checklist

- [x] update revision tests를 먼저 작성한다.
- [x] RED 결과를 기록한다.
- [x] input/output/error/usecase를 구현한다.
- [x] expected snapshot read/error mapping을 구현한다.
- [x] attachment state preservation을 구현한다.
- [x] fingerprint/journal preflight를 구현한다.
- [x] metadata/version record/common commit을 구현한다.
- [x] replay/recovery/conflict를 구현한다.
- [x] rustfmt/회귀/diff 검증을 실행한다.
- [x] completion evidence를 기록한다.

## 11. Validation Checklist

- [x] update input에 generated metadata field가 없다.
- [x] expected snapshot을 정확한 version으로 조회한다.
- [x] Known attachments가 정렬된 동일 references로 보존된다.
- [x] LegacyUnknown이 Known(empty)로 변환되지 않는다.
- [x] missing/storage failure가 write 전에 종료된다.
- [x] committed retry가 metadata/commit을 재실행하지 않는다.
- [x] changed payload가 operation conflict다.
- [x] stale pointer conflict가 typed error다.
- [x] concrete I/O가 usecase에 없다.
- [x] 관련 테스트가 모두 통과한다.

## 12. Completion Report

- [x] 구현한 update revision 흐름을 요약한다.
  - input 검증 -> exact expected snapshot read -> attachment preservation -> fingerprint -> journal preflight -> metadata -> common commit을 구현했다.
- [x] 생성/수정 파일을 기록한다.
  - 생성: `crates/cabinet-usecases/src/update_document_revision.rs`, usecase tests.
  - 수정: usecase module export와 `.tasks/task034.md`.
- [x] RED/GREEN과 회귀 결과를 기록한다.
  - RED: update revision module 부재로 compile failure했다.
  - GREEN: update revision 4 passed.
  - 회귀: create/update/commit/metadata usecase 24 passed, local create/flow/recovery 5 passed.
- [x] attachment preservation/replay/conflict 증거를 기록한다.
  - Known reference와 LegacyUnknown이 새 snapshot에 동일 상태로 기록됐다.
  - Committed는 metadata 전 replay, Claimed는 recovery, changed body는 operation conflict다.
  - guarded commit conflict는 terminal Conflict로 journal에 기록됐다.
- [x] local runtime/projection/transport 잔여 위험을 기록한다.
  - actual local update composition과 restart attachment readback이 아직 없다.
  - current/title/search/link/graph projection과 desktop transport는 기존 update API를 사용한다.
- [x] 후속 태스크 범위를 기록한다.
  - task035는 create runtime과 storage root를 공유하는 local update runtime 및 restart/stale E2E를 구현한다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표 도달 여부를 확인한다.
- [x] 미달성이면 local update runtime과 restart/stale E2E를 평가한다.
- [x] 다음 기능을 2~3개 단위로 제한한다.
- [x] known/legacy attachment와 restart retry를 포함한다.
- [x] projection 변경 전 authoritative commit을 검증한다.
- [x] `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 파일명을 `task035.md`로 결정한다.
- [x] task034 완료 후 task035를 생성한다.
- [x] task035 생성 후 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] expected snapshot 없이 attachment를 안전하게 보존할 수 없으면 중지한다.
- [ ] update retry가 terminal result를 재사용할 수 없으면 중지한다.
- [ ] stale conflict가 current/history를 변경하면 중지한다.
- [ ] 사용자 변경을 덮어써야 하면 중지한다.
- [ ] AGENTS 원칙과 충돌하면 중지한다.
- [ ] 외부 권한/비밀값/범위 밖 플랫폼 결정이 필요하면 중지한다.
