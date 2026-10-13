# Task 038. Direct committed version record reader

## 1. Task Purpose

- [x] commit 결과의 version ID로 entry, body, attachment state를 포함한 full `VersionRecord`를 직접 읽는 port를 정의한다.
- [x] runtime projection이 history 전체 pagination이나 private filesystem 경로에 의존하지 않게 한다.
- [x] 완료 후 create/update runtime은 committed record를 읽어 current projection usecase에 전달할 수 있어야 한다.

## 2. Current Context

- [x] task037은 local current projection writer의 stale/restart/legacy 계약을 검증했다.
- [x] revision create/update 출력은 version ID와 revision number만 제공한다.
- [x] 기존 `VersionStore`는 snapshot direct read와 history page를 제공하지만 full record direct read 계약은 없다.
- [x] projection에 body와 assigned revision이 모두 필요하므로 history scan으로 조립하면 성능과 일관성이 나빠진다.

## 3. Scope

### Included

- [x] full committed record direct reader port와 stable error를 정의한다.
- [x] `LocalVersionStore`가 published record를 entry/snapshot 일치 검증 후 반환하게 구현한다.
- [x] missing, restart, attachment state, corrupt entry/body/sidecar 경로를 테스트한다.

### Excluded

- [x] create/update runtime projection 호출은 후속 태스크로 넘긴다.
- [x] 기존 `VersionStore` trait의 모든 구현체를 변경하지 않는다.
- [x] prepared/unpublished record를 reader 결과에 포함하지 않는다.

## 4. Functional Units

이번 태스크는 기능 3개 단위로만 구성한다.

### Functional Unit 1

- [x] reader input은 workspace, document, version의 typed identity다.
- [x] output은 `Option<VersionRecord>`이며 missing은 오류와 구분한다.
- [x] error는 storage unavailable과 corrupted record를 구분하고 stable code를 제공한다.
- [x] history pagination 없이 version directory를 직접 읽는다.

### Functional Unit 2

- [x] local reader는 entry, body, attachment sidecar를 한 record로 조립한다.
- [x] entry document/version/snapshot identity가 요청 및 snapshot과 다르면 corruption으로 거부한다.
- [x] assigned revision과 created-at이 없는 published record는 corruption으로 거부한다.
- [x] prepared directory는 조회하지 않는다.

### Functional Unit 3

- [x] create runtime으로 생성한 committed record가 restart reader에서 동일하게 조회된다.
- [x] known attachment references와 body/revision이 보존된다.
- [x] missing version은 `None`이다.
- [x] entry/body/attachment corruption은 raw payload를 노출하지 않는 typed error다.

## 5. Architecture Notes

- [x] port는 usecase가 소비하는 경계 가까이에 둔다.
- [x] local filesystem I/O는 `LocalVersionStore` 구현 내부에만 둔다.
- [x] existing `VersionStore`를 확장하지 않아 unrelated fake implementations의 변경을 피한다.
- [x] Domain 규칙을 adapter에 복제하지 않고 existing value constructors와 `VersionRecord::new`를 사용한다.
- [x] reader는 projection 결정을 하지 않는다.
- [x] 의존 방향은 adapter가 port를 구현하는 방향을 유지한다.

## 6. Configuration Rules

- [x] existing immutable body policy를 재사용한다.
- [x] environment와 외부 config file을 읽지 않는다.
- [x] root는 constructor에서 명시적으로 주입된 기존 store root다.
- [x] runtime 중 설정 변경을 추가하지 않는다.
- [x] 테스트는 temp root와 명시적 body policy를 사용한다.
- [x] 외부 service를 요구하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] reader 내부 로그를 추가하지 않는다.
- [x] typed error만 상위 runtime에 반환한다.
- [x] body/attachment/path/version 원문을 출력하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] 향후 masked identity와 failure category만 허용한다.
- [x] 기본 비활성 정책을 유지한다.
- [x] raw filesystem path를 금지한다.

### Development Log

- [x] test assertion으로 read 결과를 검증한다.
- [x] 임시 print를 추가하지 않는다.
- [x] production 기본 경로에 개발 로그를 포함하지 않는다.

## 8. State Machine Requirements

- [x] 단일 read query이므로 상태머신은 불필요하다.
- [x] 결과를 `Found`, `Missing`, `StorageUnavailable`, `CorruptedRecord`로 명시한다.
- [x] 같은 immutable record 재조회는 같은 결과를 반환한다.
- [x] prepared/published 상태 구분은 기존 version publication layout을 사용한다.
- [x] side effect가 없다.
- [x] boolean progress flag를 추가하지 않는다.

## 9. TDD Plan

- [x] reader port/module 부재 RED 테스트를 먼저 작성한다.
- [x] committed record direct read 정상 테스트를 작성한다.
- [x] restart와 known attachment 보존 테스트를 작성한다.
- [x] missing version `None` 테스트를 작성한다.
- [x] corrupt entry/body/attachment sidecar typed error 테스트를 작성한다.
- [x] actual local store publication 경로를 사용한다.
- [x] 새 설정 전달과 logger는 없음을 source boundary로 확인한다.
- [x] 상태 전이가 없으므로 별도 state test를 추가하지 않는다.
- [x] local version store 및 create/update runtime 회귀를 실행한다.
- [x] rustfmt와 diff 검증을 실행한다.
- [x] direct path가 history scan을 호출하지 않음을 코드 리뷰로 확인한다.

## 10. Implementation Checklist

- [x] adapter integration test를 먼저 작성한다.
- [x] RED compile failure를 확인한다.
- [x] `CommittedVersionRecordReader` port와 error를 추가한다.
- [x] `LocalVersionStore` 구현을 추가한다.
- [x] identity/assigned metadata 검증을 구현한다.
- [x] missing/corruption mapping을 구현한다.
- [x] port module을 export한다.
- [x] targeted tests를 통과시킨다.
- [x] 관련 회귀와 source boundary를 검증한다.
- [x] completion evidence를 기록한다.

## 11. Validation Checklist

- [x] published full record를 직접 조회한다.
- [x] entry/snapshot identity가 일치한다.
- [x] assigned revision과 created-at을 보존한다.
- [x] known attachment references가 보존된다.
- [x] missing은 오류가 아닌 `None`이다.
- [x] corrupt payload는 typed error다.
- [x] history scan에 의존하지 않는다.
- [x] filesystem I/O가 adapter에만 있다.
- [x] 환경/global/log 정책 위반이 없다.
- [x] 관련 테스트가 모두 통과한다.

## 12. Completion Report

- [x] full published `VersionRecord`를 workspace/document/version identity로 직접 읽는 별도 port와 `LocalVersionStore` 구현을 추가했다.
- [x] `crates/cabinet-ports/src/committed_version_record_reader.rs`, ports export, `crates/cabinet-adapters/src/local_version_store.rs`, `crates/cabinet-adapters/tests/local_committed_version_record_reader_tests.rs`를 생성·수정했다.
- [x] RED는 port와 method 부재 compile failure로 확인했다. GREEN targeted 3개, local version store 14개, preparation/publication 12개가 통과했고 ports/adapters library check와 diff check도 통과했다.
- [x] restart reader가 assigned revision, timestamp, body와 known attachment label을 보존하고 missing version은 `None`을 반환함을 확인했다.
- [x] 요청 identity는 `read_entry_by_version`과 `VersionRecord::new`로 검증하며 entry/body/attachment 각각의 손상이 `committed_version_record.corrupted_record`로 매핑됨을 확인했다.
- [x] 잔여 범위는 create/update runtime이 commit replay를 포함해 이 reader와 task037 projection writer를 호출하고 post-primary 실패를 `RecoveryRequired`로 반환하는 것이다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표에 아직 도달하지 않았음을 확인했다.
- [x] create runtime commit 후 current projection 연결을 선택했다.
- [x] 다음 기능을 deterministic hidden path, post-commit projection, replay recovery의 3개 단위로 제한했다.
- [x] create path는 document ID hash로 내부 생성하고 projection 실패는 post-primary `RecoveryRequired`로 명시한다.
- [x] update runtime 연결과 섞지 않고 create부터 검증한다.
- [x] `AGENTS.md` 원칙과 충돌하지 않음을 확인했다.
- [x] 다음 파일명을 `task039.md`로 결정했다.
- [x] task038 완료 후에만 task039를 생성했다.
- [x] task039 생성 후 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] published record identity를 안전하게 검증할 수 없으면 중지한다.
- [ ] direct read가 history 전체 scan을 요구하면 중지한다.
- [ ] existing version data를 변경해야만 읽을 수 있으면 중지한다.
- [ ] 사용자 변경을 덮어써야 하면 중지한다.
- [ ] AGENTS 원칙과 충돌하면 중지한다.
- [ ] 외부 권한/비밀값/범위 밖 플랫폼 결정이 필요하면 중지한다.
