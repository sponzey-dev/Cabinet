# Task 031. Idempotent create document revision usecase

## 1. Task Purpose

- [x] presentation이 version ID, snapshot reference, revision number, timestamp를 만들지 않는 create revision command를 제공한다.
- [x] `.tasks/plan.md` Phase 2의 create command 내부 metadata 생성, common commit/journal, 동일 operation 재시도 무중복 계약을 구현한다.
- [x] 완료 후 유효한 create 입력은 known-empty attachment snapshot으로 guarded commit에 제출되고 terminal retry는 metadata를 다시 생성하지 않아야 한다.

## 2. Current Context

- [x] task029에서 metadata generator/clock/allocator port와 usecase를 구현했다.
- [x] task030에서 mutation fingerprint를 journal identity에 추가해 같은 operation ID의 변경 payload를 구분한다.
- [x] 기존 `CreateDocumentUsecase`는 presentation에서 version ID와 snapshot ref를 받고 current record를 version보다 먼저 기록한다.
- [x] 새 usecase는 기존 API를 즉시 제거하지 않고 authoritative revision commit 경로를 먼저 제공해야 한다.

## 3. Scope

### Included

- [x] normalized create payload를 opaque fingerprint로 변환하는 port 계약을 정의한다.
- [x] operation/workspace/document/body/author/summary만 받는 create revision input과 usecase를 구현한다.
- [x] fresh commit, committed replay, changed-payload conflict, invalid input과 port failure를 fake로 검증한다.

### Excluded

- [x] 기존 `CreateDocumentUsecase`와 desktop transport를 제거하거나 교체하지 않는다.
- [x] current/title/path/search/link/graph projection을 갱신하지 않는다.
- [x] concrete SHA-256, UUID, clock, revision allocator adapter를 구현하지 않는다.

## 4. Functional Units

이번 태스크는 기능 3개 단위로만 구성한다.

### Functional Unit 1

- [x] fingerprint input은 mutation kind, workspace/document, expected-current, normalized body, author, summary, attachment snapshot state를 domain type으로 가진다.
- [x] fingerprint port는 opaque `DocumentMutationFingerprint`만 반환한다.
- [x] port error는 generation unavailable로 안정적인 code를 제공한다.
- [x] hash library나 serialization DTO를 port 밖 내부 계층에 노출하지 않는다.

### Functional Unit 2

- [x] create input은 operation/workspace/document/body/author/summary만 받으며 internal version metadata field가 없다.
- [x] body policy와 identity value를 먼저 검증하고 create expected-current를 `MustNotExist`로 고정한다.
- [x] fingerprint를 identity에 결합하고 existing journal record를 metadata 생성 전에 판별한다.
- [x] 같은 fingerprint의 Committed는 replay, Claimed는 recovery required, Failed는 terminal error, 다른 fingerprint는 operation conflict다.

### Functional Unit 3

- [x] fresh request는 metadata usecase를 호출해 version/snapshot/time/revision을 생성한다.
- [x] `VersionEntry`와 known-empty `VersionSnapshot`을 구성해 common commit usecase에 제출한다.
- [x] 출력은 Fresh/Replayed, version identity, user-facing revision number만 제공한다.
- [x] commit conflict/storage/recovery/journal 오류를 stable create-revision error로 mapping한다.

## 5. Architecture Notes

- [x] 변경 계층은 port, usecase, contract/usecase tests다.
- [x] domain 규칙과 version DTO 구성은 usecase에 두고 hash/storage/time/random I/O는 port 뒤에 둔다.
- [x] adapter concrete type과 filesystem은 이번 usecase에 import하지 않는다.
- [x] `CommitDocumentRevisionUsecase`와 `DocumentOperationJournalPort`를 재사용한다.
- [x] authoritative current pointer 변경은 guarded commit adapter가 담당한다.
- [x] projection은 commit 뒤 별도 후속 유스케이스가 담당한다.

## 6. Configuration Rules

- [x] body policy는 생성자 인자로 명시적으로 주입한다.
- [x] generator/fingerprint/clock/allocator/commit/journal은 execute 인자로 주입한다.
- [x] 외부 설정 파일이나 환경 변수를 추가하지 않는다.
- [x] runtime 중간에 body limit나 생성 정책을 변경하지 않는다.
- [x] 테스트는 deterministic fake config와 port를 사용한다.
- [x] global UUID/time/logger/repository를 사용하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] 이 slice에서는 logger 구현을 추가하지 않는다.
- [x] stable error code와 outcome만 후속 presentation/log boundary에 반환한다.
- [x] body, author, summary, fingerprint, internal version ID를 로그에 기록하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] 향후 journal state와 call duration bucket만 허용한다.
- [x] fingerprint 값과 문서 원문을 기록하지 않는다.
- [x] 기본 비활성 정책을 유지한다.

### Development Log

- [x] fake call trace로 순서와 short-circuit를 검증한다.
- [x] runtime print를 추가하지 않는다.
- [x] production 기본 경로에 개발 로그를 포함하지 않는다.

## 8. State Machine Requirements

- [x] Section 9.5 중 Requested -> Validating -> PreparingRevision -> Prepared -> PrimaryCommitted 결과를 usecase 경계로 표현한다.
- [x] existing Committed/Failed/Claimed를 명시적 enum 분기로 처리한다.
- [x] fresh request만 metadata 생성과 commit으로 진행한다.
- [x] conflict는 metadata/commit/projection을 실행하지 않는다.
- [x] post-primary failure는 `RecoveryRequired`로 보존한다.
- [x] boolean 조합으로 terminal/replay 상태를 표현하지 않는다.

## 9. TDD Plan

- [x] internal metadata field 없는 input contract와 fresh commit 테스트를 먼저 작성한다.
- [x] normalized body, known-empty attachment state, timestamp/revision record assertion을 작성한다.
- [x] committed replay가 metadata/commit을 호출하지 않는 테스트를 작성한다.
- [x] changed fingerprint와 Claimed state가 각각 conflict/recovery로 short-circuit되는 테스트를 작성한다.
- [x] invalid input이 fingerprint/journal/metadata를 호출하지 않는 테스트를 작성한다.
- [x] fingerprint/metadata/journal/commit 오류 mapping을 테스트한다.
- [x] 모든 외부 의존성을 fake port로 대체한다.
- [x] RED 후 최소 port/usecase 구현을 작성한다.
- [x] 관련 commit/metadata/journal 회귀를 실행한다.
- [x] source boundary와 diff 검증을 실행한다.

## 10. Implementation Checklist

- [x] port와 create revision usecase 테스트를 먼저 작성한다.
- [x] RED 결과를 기록한다.
- [x] fingerprint input/port/error를 구현한다.
- [x] create revision input/output/error를 구현한다.
- [x] validation과 identity/fingerprint 구성을 구현한다.
- [x] journal preflight와 replay/conflict/recovery 분기를 구현한다.
- [x] metadata와 version record 구성을 구현한다.
- [x] common commit 호출과 error mapping을 구현한다.
- [x] rustfmt/경계/회귀 테스트를 실행한다.
- [x] completion evidence를 기록한다.

## 11. Validation Checklist

- [x] create input에 version/snapshot/revision/timestamp field가 없다.
- [x] create identity는 MustNotExist이며 fingerprint를 가진다.
- [x] body는 policy에 따라 정규화·검증된다.
- [x] attachment snapshot은 `Known(empty)`다.
- [x] fresh commit record에 timestamp와 revision이 지정된다.
- [x] committed retry는 metadata와 commit을 재실행하지 않는다.
- [x] changed payload retry는 operation conflict다.
- [x] invalid input은 외부 port를 호출하지 않는다.
- [x] usecase에 filesystem/hash/time/random concrete 접근이 없다.
- [x] 관련 테스트와 diff 검증이 통과한다.

## 12. Completion Report

- [x] 구현한 create revision 흐름을 요약한다.
  - 입력 검증 -> canonical fingerprint -> journal preflight -> internal metadata -> known-empty snapshot -> common commit 순서를 구현했다.
  - create input은 operation/workspace/document/body/author/summary만 받는다.
- [x] 생성/수정 파일을 기록한다.
  - 생성: `crates/cabinet-ports/src/document_mutation_fingerprint.rs`, `crates/cabinet-usecases/src/create_document_revision.rs`, usecase test.
  - 수정: 두 crate module export와 `.tasks/task031.md`.
- [x] RED/GREEN과 회귀 결과를 기록한다.
  - RED: fingerprint port와 create revision module 부재로 compile failure했다.
  - GREEN: create revision 4 passed.
  - 회귀: commit/metadata/recovery 포함 usecase 24 passed, local journal/guarded/local flow/recovery 19 passed.
  - 엄격한 workspace clippy는 이번 변경과 무관한 기존 64개 lint 때문에 실패했으며 해당 파일을 수정하지 않았다.
- [x] replay/conflict/recovery short-circuit 증거를 기록한다.
  - Committed는 `fingerprint -> journal.load` 뒤 replay하고 metadata/commit을 호출하지 않는다.
  - Claimed는 같은 지점에서 `RecoveryRequired`, 변경 fingerprint는 `OperationConflict`를 반환한다.
- [x] concrete adapter/projection/transport 잔여 위험을 기록한다.
  - SHA-256, collision-safe version/snapshot ID, clock, revision allocator의 local 구현이 없다.
  - current/title/path/search/link/graph projection과 desktop transport는 아직 기존 create API를 사용한다.
- [x] 후속 태스크 범위를 기록한다.
  - task032는 deterministic canonical fingerprint와 local version/snapshot/time source를 구현하고 restart contract를 검증한다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표 도달 여부를 확인한다.
- [x] 미달성이면 local fingerprint/metadata adapter와 revision allocator를 평가한다.
- [x] 다음 기능을 2~3개 단위로 제한한다.
- [x] restart와 deterministic canonicalization 테스트를 포함한다.
- [x] current/history를 읽는 I/O는 adapter에만 둔다.
- [x] `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 파일명을 `task032.md`로 결정한다.
- [x] task031 완료 후 task032를 생성한다.
- [x] task032 생성 후 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] committed retry가 metadata 생성 없이 replay될 수 없으면 중지한다.
- [ ] create payload 원문을 journal에 저장해야 하면 중지한다.
- [ ] known-empty attachment state를 만들 수 없으면 중지한다.
- [ ] 사용자 변경을 덮어써야 하면 중지한다.
- [ ] AGENTS 원칙과 충돌하면 중지한다.
- [ ] 외부 권한/비밀값/범위 밖 플랫폼 결정이 필요하면 중지한다.
