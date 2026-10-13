# Task 024. Idempotent prepared version publication

## 1. Task Purpose

- [x] primary commit 이후 prepared version을 committed snapshot과 일반 history에 멱등 공개하는 port와 local adapter를 구현한다.
- [x] `.tasks/plan.md` Section 3.4의 `publish_history_and_projections` 중 authoritative snapshot/history publication 선행 단계를 완성한다.
- [x] 완료 후 publication 중단 뒤 재시도에서도 같은 revision 하나만 history에 나타나고 prepared recovery source는 유지되어야 한다.

## 2. Current Context

- [x] task023에서 operation별 prepared record의 durable 저장, restart readback, conflict, discard가 완성됐다.
- [x] prepared record는 현재 일반 snapshot/history에 노출되지 않으며 pointer CAS와 publication은 아직 없다.
- [x] 기존 append는 신규 publication recovery를 표현하지 못하므로 별도 port가 필요하다.
- [x] task022 공통 usecase와 concrete commit adapter를 연결하려면 publication이 중복 history를 만들지 않아야 한다.

## 3. Scope

### Included

- [x] prepared operation을 committed snapshot directory와 history에 publish하는 port 계약을 정의한다.
- [x] local publication을 restart-safe/idempotent하게 구현하고 version/revision 결과를 반환한다.
- [x] revision 순서, existing snapshot/history 일치, conflict/corruption을 검증한다.

### Excluded

- [x] current pointer CAS를 수행하지 않는다.
- [x] publication 성공 후 prepared record를 자동 삭제하지 않는다.
- [x] document/search/link/graph/attachment projection을 갱신하지 않는다.

## 4. Functional Units

이번 태스크는 기능 3개 단위로만 구성한다.

### Functional Unit 1

- [x] `publish_prepared(workspace, operation)` 계약과 version/revision result를 정의한다.
- [x] 입력은 prepared operation identity이고 출력은 immutable version ID와 revision number다.
- [x] prepared payload가 committed snapshot으로 materialize되고 history에 한 번 추가되면 성공이다.
- [x] prepared record가 없거나 손상됐으면 NotPrepared/CorruptedPrepared로 실패한다.

### Functional Unit 2

- [x] 동일 publication 재시도와 process restart 재시도를 기존 terminal publication으로 판정한다.
- [x] 동일 final snapshot과 history entry가 있으면 파일/history를 중복 생성하지 않고 같은 result를 반환한다.
- [x] final snapshot만 존재하고 history가 빠진 중간 상태에서는 동일 payload 검증 후 history publication을 재개한다.
- [x] history에 같은 version이 중복되거나 final payload가 다르면 Corrupted/Conflict로 실패한다.

### Functional Unit 3

- [x] revision monotonicity와 일반 history 가시성을 보장한다.
- [x] prepared revision이 현재 history의 next revision과 같을 때만 신규 publication을 허용한다.
- [x] mismatch에서 final snapshot/history를 변경하지 않고 prepared record를 유지하면 성공이다.
- [x] publication 완료 후 normal snapshot/history readback이 prepared record와 같아야 한다.

## 5. Architecture Notes

- [x] 변경 계층은 port와 local infrastructure adapter 및 tests다.
- [x] publication port는 filesystem/path/serde 타입을 노출하지 않는다.
- [x] local adapter만 prepared/final directory와 history file을 접근한다.
- [x] current pointer 선형화 결정은 후속 commit adapter에 두고 publication adapter에 guard 규칙을 복제하지 않는다.
- [x] prepared payload는 journal complete 실패 복구를 위해 publication 후에도 남긴다.
- [x] 기존 VersionStore append/read/history 계약을 유지한다.

## 6. Configuration Rules

- [x] 외부 설정과 환경 변수를 추가하지 않는다.
- [x] 기존 version store root와 body policy를 명시적으로 재사용한다.
- [x] runtime 중간 path/policy 변경을 허용하지 않는다.
- [x] retry 횟수와 cleanup policy를 숨겨 추가하지 않는다.
- [x] 테스트는 명시적 temp root를 주입한다.
- [x] publication recovery는 같은 operation 입력 재호출로 수행한다.

## 7. Logging Requirements

### Product Log

- [x] adapter에 직접 Product Log를 추가하지 않는다.
- [x] 상위 경계가 publication result/error code만 기록할 수 있게 stable error를 반환한다.
- [x] 문서 본문, 제목, attachment label/path를 포함하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] 향후 publication 단계는 prepared/snapshot/history 같은 enum step으로만 노출한다.
- [x] 민감 원문을 기록하지 않는다.
- [x] 기본 비활성 정책을 유지한다.

### Development Log

- [x] runtime print 대신 파일 수와 history entry assertion을 사용한다.
- [x] 임시 로그를 추가하지 않는다.
- [x] production 기본 동작에 개발 로그를 포함하지 않는다.

## 8. State Machine Requirements

- [x] lifecycle은 Prepared -> SnapshotPublished -> HistoryPublished로 정의한다.
- [x] HistoryPublished 재호출은 같은 terminal result를 반환한다.
- [x] SnapshotPublished 재호출은 payload 검증 후 HistoryPublished로 진행한다.
- [x] revision mismatch/final payload mismatch는 Conflict이며 history를 변경하지 않는다.
- [x] malformed/duplicate history는 CorruptedPublication이다.
- [x] prepared record는 recovery source로 유지한다.
- [x] pointer state는 이번 상태머신에 포함하지 않는다.

## 9. TDD Plan

- [x] publication port contract와 stable error code 테스트를 먼저 작성한다.
- [x] first publication snapshot/history readback 테스트를 작성한다.
- [x] same-process와 restart duplicate publication no-duplicate 테스트를 작성한다.
- [x] missing prepared 테스트를 작성한다.
- [x] revision mismatch 무변경 테스트를 작성한다.
- [x] existing final/history payload conflict 테스트를 작성한다.
- [x] snapshot-only 중간 상태 recovery 테스트를 작성한다.
- [x] filesystem은 adapter integration test로 제한한다.
- [x] RED 확인 뒤 최소 port/adapter 구현을 작성한다.
- [x] 통과 후 record read/write와 history validation 중복을 정리한다.

## 10. Implementation Checklist

- [x] port/adapter 실패 테스트를 먼저 작성한다.
- [x] RED 결과를 기록한다.
- [x] publication result/error/port 계약을 구현한다.
- [x] committed snapshot atomic directory publication을 구현한다.
- [x] history membership/duplicate/revision validation을 구현한다.
- [x] idempotent retry와 snapshot-only resume을 구현한다.
- [x] conflict에서 prepared와 기존 final/history 무변경을 보장한다.
- [x] 기존 append와 migration을 변경하지 않는다.
- [x] rustfmt, boundary scan, diff check를 실행한다.
- [x] preparation/version store/usecase 회귀를 실행한다.

## 11. Validation Checklist

- [x] first publication이 snapshot과 history를 공개한다.
- [x] publication result의 version/revision이 prepared entry와 같다.
- [x] 반복/restart publication이 history entry를 하나만 유지한다.
- [x] snapshot-only 중단 상태가 재시도로 완료된다.
- [x] revision mismatch가 어떤 committed write도 만들지 않는다.
- [x] final payload mismatch가 기존 데이터를 덮어쓰지 않는다.
- [x] publication 후 prepared record가 남아 있다.
- [x] port에 infrastructure type이 없다.
- [x] 오류에 민감 payload가 없다.
- [x] 관련 테스트와 diff 검증이 통과한다.

## 12. Completion Report

- [x] publication 계약과 저장 순서를 요약한다.
- [x] 생성/수정 파일을 기록한다.
- [x] 최초 실패와 최종 테스트 결과를 기록한다.
- [x] retry/restart/conflict 경계를 기록한다.
- [x] pointer CAS/commit adapter/recovery 잔여 위험을 기록한다.
- [x] 다음 태스크 범위를 기록한다.

완료 결과:

- `VersionPublicationPort`는 prepared operation을 publish하고 immutable `PublishedVersion(version_id, revision_number)`을 반환한다.
- local publication은 history를 먼저 strict 검증하고, committed snapshot payload를 임시 directory에서 완성한 뒤 rename으로 공개한 다음 history를 append한다.
- 동일 process와 restart 재시도는 final payload, history 위치, revision을 검증하고 같은 result를 반환하며 history를 중복 append하지 않는다.
- snapshot directory만 공개되고 history append 전에 중단된 상태는 같은 payload임을 확인한 뒤 history publication을 재개한다.
- revision mismatch와 existing final payload mismatch는 `Conflict`이며 prepared/final/history를 덮어쓰지 않는다. malformed/duplicate history는 `CorruptedPublication`이다.
- publication 후 prepared payload는 journal completion/recovery를 위해 유지한다.
- 생성 파일: `crates/cabinet-ports/src/version_publication.rs`, publication port contract test, local publication adapter test.
- 수정 파일: `crates/cabinet-ports/src/lib.rs`, `crates/cabinet-adapters/src/local_version_store.rs`.
- 최초 RED: port 모듈 부재와 LocalVersionStore publication 구현 부재로 실패했고, payload mismatch 오류 분류 테스트가 한 차례 실패한 뒤 Conflict 계약으로 수정했다.
- 최종 검증: publication 6개, preparation 6개, 기존 local version store 14개, port 계약 각 2개 테스트, boundary scan, rustfmt, `git diff --check`가 통과했다.
- 남은 위험: pointer CAS가 아직 publication 앞에 결합되지 않았고, primary commit 뒤 publication 실패를 durable journal step으로 남기는 concrete commit/recovery adapter가 없다.
- 다음 범위: prepare -> expected-current pointer CAS -> publish 순서를 구현하는 concrete `DocumentRevisionCommitPort`를 조립하고 각 failure 지점의 Conflict/RecoveryRequired 분류를 검증한다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표 도달 여부를 확인한다.
- [x] 도달했다면 추가 태스크를 생성하지 않는다.
- [x] 미달성이면 task024 결과에서 guarded commit adapter 선행 조건을 평가한다.
- [x] 다음 기능을 2~3개 단위로 제한한다.
- [x] failure injection과 restart 검증을 포함한다.
- [x] `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 파일명을 `task025.md`로 결정한다.
- [x] task024 완료 후 task025를 생성한다.
- [x] task025 생성 후 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] history 중복 없이 publication을 재개할 수 없으면 중지하고 재설계한다.
- [ ] existing final payload 동일성을 검증할 수 없으면 중지한다.
- [ ] 기존 version store 호환성을 보존할 수 없으면 중지한다.
- [ ] 사용자 변경을 덮어써야 하면 중지한다.
- [ ] AGENTS 원칙과 충돌하면 중지한다.
- [ ] 외부 권한/비밀값/범위 밖 플랫폼 결정이 필요하면 중지한다.
