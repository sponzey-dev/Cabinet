# Task 023. Durable prepared version staging boundary

## 1. Task Purpose

- [x] 일반 history 공개 전에 immutable document version을 operation 단위로 durable하게 준비하는 port와 local adapter를 구현한다.
- [x] `.tasks/plan.md` Section 3.4와 Phase 4의 `prepare -> pointer CAS -> publish` commit 경계 중 prepare 단계를 완성한다.
- [x] 완료 후 prepared record는 재시작 뒤 복구할 수 있고 current/history/snapshot 일반 조회에는 나타나지 않아야 한다.

## 2. Current Context

- [x] task022에서 journal claim과 commit orchestration은 완성됐지만 concrete commit port는 아직 없다.
- [x] `LocalVersionStore::append_version`은 snapshot 파일 작성 직후 history에 version ID를 추가하므로 primary commit 이전 비공개 준비에 사용할 수 없다.
- [x] current pointer adapter는 expected-current CAS를 이미 제공하므로 prepared storage가 완성되면 후속 태스크에서 선형화 commit adapter를 구성할 수 있다.
- [x] 기존 append/read/history와 revision migration 호환성을 깨뜨리지 않아야 한다.

## 3. Scope

### Included

- [x] operation ID와 workspace로 식별되는 prepared version port 계약을 정의한다.
- [x] local store가 prepared record를 원자적 파일 쓰기로 저장하고 재시작 후 동일하게 읽게 한다.
- [x] 동일 operation의 idempotent prepare, 충돌 감지, 명시적 discard와 일반 history 비노출을 구현한다.

### Excluded

- [x] current pointer CAS를 수행하지 않는다.
- [x] prepared record를 committed history로 publish하지 않는다.
- [x] create/update/attach/link/unlink/restore usecase를 전환하지 않는다.

## 4. Functional Units

이번 태스크는 기능 3개 단위로만 구성한다.

### Functional Unit 1

- [x] `prepare_version(workspace, operation, record)` 계약과 Prepared/Existing 결과를 정의한다.
- [x] 입력은 명시적 workspace, operation ID, 완전한 revision/timestamp를 가진 VersionRecord이고 출력은 durable prepared record다.
- [x] 같은 operation과 같은 record 재시도가 Existing을 반환하면 성공이다.
- [x] 같은 operation에 다른 record를 전달하거나 필수 immutable metadata가 없으면 typed conflict/invalid error를 반환한다.

### Functional Unit 2

- [x] `load_prepared`가 process restart 이후 entry/body/attachment state를 무손실로 반환한다.
- [x] 입력은 workspace와 operation ID이고 출력은 optional prepared record다.
- [x] strict schema와 domain invariant를 만족한 record만 반환하면 성공이다.
- [x] 파일 누락, unknown field, malformed ID/body/attachment/revision은 CorruptedPrepared로 실패한다.

### Functional Unit 3

- [x] `discard_prepared`가 primary commit 전 staging record를 idempotent하게 제거한다.
- [x] prepared version은 `VersionStore::get_version_snapshot`과 `list_history`에서 보이지 않아야 한다.
- [x] 없는 operation discard가 성공하고 다른 operation/workspace record를 건드리지 않으면 성공이다.
- [x] raw body, 문서 제목, 파일 경로를 로그나 오류에 포함하면 실패다.

## 5. Architecture Notes

- [x] 변경 계층은 port 계약과 local infrastructure adapter 및 contract tests다.
- [x] port는 domain operation ID와 내부 VersionRecord DTO에만 의존한다.
- [x] filesystem/serde/path 결정은 local adapter 내부에 둔다.
- [x] existing VersionStore read/history 계약은 prepared storage를 알지 못하게 유지한다.
- [x] prepared record serializer는 entry/body/attachment를 명시적으로 저장하고 외부 라이브러리 타입을 port에 노출하지 않는다.
- [x] 전역 store/singleton/hidden I/O를 추가하지 않는다.

## 6. Configuration Rules

- [x] 새 환경 변수나 설정 파일을 추가하지 않는다.
- [x] prepared root는 bootstrap에서 주입된 기존 version store root 아래에서 결정한다.
- [x] path는 adapter 생성자 값에서만 파생하고 runtime 중간에 변경하지 않는다.
- [x] body policy와 clock은 기존 명시적 LocalVersionStore 구성 값을 사용한다.
- [x] 테스트는 격리된 temp root와 명시적 fixture를 사용한다.
- [x] cleanup 주기와 retry 정책은 이번 태스크에서 숨겨진 기본값으로 추가하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] storage adapter에 Product Log를 직접 추가하지 않는다.
- [x] stable error code만 상위 경계에 반환한다.
- [x] body/title/attachment label/path를 오류 문자열에 포함하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] 향후 진단용 정보는 operation 상태와 record count로 제한한다.
- [x] 민감 원문을 기록하지 않는다.
- [x] 기본 비활성 정책을 유지한다.

### Development Log

- [x] runtime 출력 대신 filesystem assertion과 adapter result로 검증한다.
- [x] 임시 print를 추가하지 않는다.
- [x] production 기본 경로에 개발 로그를 포함하지 않는다.

## 8. State Machine Requirements

- [x] prepared lifecycle은 Absent -> Prepared -> Discarded로 정의한다.
- [x] 같은 identity/record의 Prepare 재시도는 Prepared 유지와 Existing 결과를 반환한다.
- [x] 다른 record의 Prepare는 Conflict이며 기존 Prepared를 변경하지 않는다.
- [x] Discard 재시도는 Discarded 유지로 idempotent하다.
- [x] history publication/PrimaryCommitted 상태는 후속 태스크에서 확장한다.
- [x] 상태를 여러 boolean 파일로 판정하지 않고 단일 manifest 존재와 검증된 payload로 판정한다.
- [x] filesystem 오류는 stable adapter error로 변환한다.

## 9. TDD Plan

- [x] port contract compile test를 먼저 작성한다.
- [x] first prepare와 same-record Existing 테스트를 작성한다.
- [x] same-operation different-record conflict 무변경 테스트를 작성한다.
- [x] restart round-trip body/attachment/revision/timestamp 테스트를 작성한다.
- [x] prepared record의 history/snapshot 비노출 테스트를 작성한다.
- [x] discard 및 repeated discard 격리 테스트를 작성한다.
- [x] malformed/missing prepared payload corruption 테스트를 작성한다.
- [x] filesystem은 local adapter integration test에서만 사용하고 port test는 fake로 대체 가능하게 한다.
- [x] 모듈/trait 부재로 RED를 확인한 뒤 최소 계약과 구현을 작성한다.
- [x] 통과 후 serializer/path/error mapping 중복을 정리한다.

## 10. Implementation Checklist

- [x] port와 adapter 실패 테스트를 먼저 작성한다.
- [x] RED 결과를 기록한다.
- [x] prepared record/outcome/error/port 계약을 구현한다.
- [x] local staging path와 strict manifest를 구현한다.
- [x] entry/body/attachment atomic persistence와 readback을 구현한다.
- [x] idempotent same-record prepare와 conflict를 구현한다.
- [x] idempotent discard와 일반 조회 비노출을 구현한다.
- [x] 기존 append/history/migration 동작을 변경하지 않는다.
- [x] rustfmt, boundary scan, `git diff --check`를 실행한다.
- [x] local version store와 port/domain 회귀를 실행한다.

## 11. Validation Checklist

- [x] prepared record가 restart 뒤 동일하다.
- [x] Known/LegacyUnknown attachment state가 보존된다.
- [x] revision number와 created timestamp가 보존된다.
- [x] 같은 operation 재시도가 중복 directory/version을 만들지 않는다.
- [x] conflicting retry가 기존 record를 변경하지 않는다.
- [x] prepared record가 history와 normal snapshot query에 노출되지 않는다.
- [x] discard가 다른 workspace/operation을 삭제하지 않는다.
- [x] malformed payload가 typed corruption으로 실패한다.
- [x] port가 filesystem/serde 타입을 노출하지 않는다.
- [x] 관련 테스트와 diff 검증이 통과한다.

## 12. Completion Report

- [x] 구현한 staging 계약과 저장 구조를 요약한다.
- [x] 생성/수정 파일을 기록한다.
- [x] 최초 실패와 최종 테스트 결과를 기록한다.
- [x] idempotency/conflict/corruption 경계를 기록한다.
- [x] publish/CAS/recovery 잔여 위험을 기록한다.
- [x] 다음 태스크 범위를 기록한다.

완료 결과:

- `VersionPreparationPort`는 operation별 `PreparedVersion`, `Prepared/Existing` outcome, `InvalidRecord/Conflict/StorageUnavailable/CorruptedPrepared` stable error를 제공한다.
- `LocalVersionStore`는 `<root>/<workspace>/prepared/<operation>` 아래 entry/body/attachment/strict manifest를 임시 directory에 완성한 뒤 directory rename으로 공개한다.
- revision number와 created timestamp가 없는 신규 prepared record는 거부한다. 동일 operation과 동일 record는 `Existing`, 다른 record는 `Conflict`이며 기존 payload를 변경하지 않는다.
- prepared record는 restart 후 복원되고 Known/LegacyUnknown attachment state를 보존하지만 일반 `get_version_snapshot`과 `list_history`에는 노출되지 않는다.
- 생성 파일: `crates/cabinet-ports/src/version_preparation.rs`, port contract test, local preparation adapter test.
- 수정 파일: `crates/cabinet-ports/src/lib.rs`, `crates/cabinet-adapters/src/local_version_store.rs`.
- 최초 RED: port test는 모듈 부재, adapter test는 LocalVersionStore trait 구현 부재로 실패했다.
- 최종 검증: local preparation 6개, port contract 2개, 기존 local version store 14개, version store contract 8개, adapter lib와 task022 usecase 9개 테스트, boundary scan, rustfmt, `git diff --check`가 통과했다.
- 남은 위험: prepared record의 committed snapshot/history publication과 pointer CAS 조합, publication 중단 후 restart recovery, stale prepared cleanup은 아직 없다.
- 다음 범위: prepared payload를 committed snapshot/history로 idempotent하게 publish하는 별도 port와 local adapter를 구현한다. pointer CAS orchestration은 그 결과가 검증된 다음 태스크로 유지한다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표 도달 여부를 확인한다.
- [x] 도달했다면 추가 태스크를 생성하지 않는다.
- [x] 미달성이면 task023 실제 결과에서 commit adapter 선행 조건을 평가한다.
- [x] 다음 기능을 2~3개 단위로 제한한다.
- [x] 테스트와 failure injection을 포함한다.
- [x] `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 파일명을 `task024.md`로 결정한다.
- [x] task023 완료 후 task024를 생성한다.
- [x] task024 생성 후 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] prepared record를 history와 분리할 수 없으면 중지하고 재설계한다.
- [ ] idempotent retry에서 같은 record를 판별할 수 없으면 중지한다.
- [ ] 기존 append/history 호환성을 보존할 수 없으면 중지한다.
- [ ] 사용자 변경을 덮어써야 하면 중지한다.
- [ ] AGENTS 원칙과 충돌하면 중지한다.
- [ ] 외부 권한/비밀값/범위 밖 플랫폼 결정이 필요하면 중지한다.
