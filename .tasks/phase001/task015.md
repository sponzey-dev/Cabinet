# Task 015. VersionSnapshot 첨부 상태 계약 연결

## 1. Task Purpose

- [x] body-only 이력 snapshot을 `LegacyUnknown`으로 안전하게 해석하는 port 계약을 만든다.
- [x] `.tasks/plan.md` Phase 2의 snapshot schema 확장과 legacy 호환 목표에 기여한다.
- [x] 완료 후 신규 경계는 명시적 Known 첨부 집합을 snapshot에 담고 기존 호출은 데이터 삭제를 유발하지 않는 unknown 상태를 유지해야 한다.

## 2. Current Context

- [x] task014에서 Known/LegacyUnknown과 canonical attachment set 도메인 값을 완성했다.
- [x] 현재 `VersionSnapshot`은 document ID, snapshot ref, body만 보존한다.
- [x] 기존 생성 호출이 다수이므로 즉시 시그니처를 제거하면 여러 계층 변경과 기능 변경이 섞인다.
- [x] 이번 태스크는 port DTO 계약만 확장하고 serializer/migration/usecase commit 연결은 후속으로 분리한다.

## 3. Scope

### Included

- [x] 기존 body-only `VersionSnapshot::new`를 `LegacyUnknown`으로 명시적으로 매핑한다.
- [x] 신규 snapshot이 validated Known attachment references를 저장하는 생성 경로를 제공한다.
- [x] `VersionRecord` round-trip에서 attachment state가 손실되지 않게 한다.

### Excluded

- [x] local version store 파일/sidecar 포맷을 변경하지 않는다.
- [x] 기존 create/update usecase를 Known 생성 경로로 전환하지 않는다.
- [x] revision number, commit port, journal port를 구현하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2개 단위로만 구성한다.

### Functional Unit 1

- [x] 기존 body-only 생성 입력을 LegacyUnknown state가 포함된 snapshot으로 변환한다.
- [x] 입력은 document ID, snapshot ref, body이고 출력은 attachment state가 unknown인 port DTO다.
- [x] 모든 기존 호출이 컴파일되고 accessor가 `None`을 반환하면 성공이다.
- [x] body-only 입력을 empty Known으로 자동 변환하면 실패다.

### Functional Unit 2

- [x] 명시적 Known references를 가진 snapshot 생성 및 VersionRecord 보존을 제공한다.
- [x] 입력은 기존 세 값과 validated domain state이고 출력은 immutable snapshot/record다.
- [x] empty Known과 populated Known이 모두 그대로 round-trip하고 canonical ordering이 보존되면 성공이다.
- [x] port가 asset bytes, metadata, filesystem schema를 포함하면 실패다.

## 5. Architecture Notes

- [x] 변경 계층은 port DTO와 port 계약 테스트로 제한한다.
- [x] port는 domain의 `AttachmentSnapshotState`를 사용하고 adapter 구체 타입에 의존하지 않는다.
- [x] domain 불변식을 port에서 다시 구현하지 않는다.
- [x] adapter serializer와 filesystem 접근은 이번 태스크에 포함하지 않는다.
- [x] 기존 생성자는 명시적인 legacy compatibility entry point로 위임한다.
- [x] 전역 상태, 숨겨진 I/O, 암묵적 설정 접근을 추가하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정 파일 의존을 추가하지 않는다.
- [x] 환경 값은 읽거나 전달하지 않는다.
- [x] snapshot state는 생성 시 확정하고 runtime 중간에 변경하지 않는다.
- [x] serializer version 설정은 후속 adapter 태스크로 넘긴다.
- [x] 테스트는 domain 값과 port DTO를 직접 생성한다.
- [x] 로컬 실행 bootstrap을 변경하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] DTO 생성 로그를 추가하지 않는다.
- [x] asset ID, label, body를 기록하지 않는다.
- [x] 이후 adapter가 corruption을 stable error code로 매핑할 수 있게 타입을 유지한다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] attachment 목록 원문 dump를 금지한다.
- [x] 후속 진단은 state와 count만 사용해야 한다.
- [x] 활성화/만료 정책을 변경하지 않는다.

### Development Log

- [x] 테스트 assertion으로 mapping과 round-trip을 검증한다.
- [x] runtime print를 추가하지 않는다.
- [x] production 기본 경로에 개발 로그를 포함하지 않는다.

## 8. State Machine Requirements

- [x] immutable snapshot DTO이므로 상태머신이 필요하지 않다.
- [x] Known/LegacyUnknown은 task014의 명시적 enum을 그대로 사용한다.
- [x] 생성 후 상태를 mutation하는 setter를 추가하지 않는다.
- [x] legacy unknown을 empty known으로 전이하지 않는다.
- [x] VersionRecord validation은 기존 identity guard를 유지한다.
- [x] migration 상태머신은 후속 adapter 태스크에서 다룬다.
- [x] 외부 side effect가 없다.

## 9. TDD Plan

- [x] body-only constructor가 LegacyUnknown을 반환하는 실패 테스트를 먼저 작성한다.
- [x] explicit Known empty 생성 테스트를 작성한다.
- [x] populated Known label/order 보존 테스트를 작성한다.
- [x] VersionRecord round-trip 테스트를 작성한다.
- [x] mismatched VersionRecord 기존 오류 회귀를 유지한다.
- [x] 외부 dependency/test double이 필요 없음을 확인한다.
- [x] asset bytes/metadata/schema 타입 부재를 source scan으로 검증한다.
- [x] 환경/로그/state machine 부재를 검증한다.
- [x] 실패 확인 후 최소 필드/생성자/accessor를 구현한다.
- [x] 통과 후 constructor 위임 중복을 정리한다.

## 10. Implementation Checklist

- [x] port contract 테스트를 먼저 작성한다.
- [x] attachment accessor/constructor 부재로 실패하는지 확인한다.
- [x] `VersionSnapshot`에 immutable attachment state를 추가한다.
- [x] body-only 생성자를 LegacyUnknown으로 매핑한다.
- [x] explicit state 생성자와 accessor를 제공한다.
- [x] VersionRecord가 snapshot state를 그대로 보존하게 한다.
- [x] local adapter와 usecase 구현은 변경하지 않는다.
- [x] raw body/reference 로그를 추가하지 않는다.
- [x] targeted rustfmt와 boundary scan을 실행한다.
- [x] port contract와 관련 adapter/usecase 회귀를 실행한다.

## 11. Validation Checklist

- [x] body-only snapshot이 LegacyUnknown이다.
- [x] explicit Known empty가 LegacyUnknown과 구분된다.
- [x] Known references와 label/order가 보존된다.
- [x] VersionRecord round-trip이 attachment state를 보존한다.
- [x] 기존 VersionRecord identity guard가 유지된다.
- [x] asset bytes/metadata/filesystem schema가 port DTO에 없다.
- [x] 기존 `VersionSnapshot::new` 호출이 컴파일된다.
- [x] 환경/global mutable state/raw log가 없다.
- [x] 기능이 port DTO 계약 범위로 제한됐다.
- [x] 관련 테스트와 `git diff --check`가 통과한다.

## 12. Completion Report

- [x] 기존 `VersionSnapshot::new`는 시그니처를 유지하면서 `AttachmentSnapshotState::LegacyUnknown`을 주입하도록 명시했다.
- [x] 신규 `with_attachment_state` 생성자는 Known empty/populated 상태를 immutable DTO에 보존하고 accessor로 읽게 했다.
- [x] `VersionRecord`의 기존 document/snapshot identity guard를 유지하면서 attachment state round-trip을 검증했다.
- [x] `crates/cabinet-ports/src/version_store.rs`와 `crates/cabinet-ports/tests/version_store_contract_tests.rs`를 수정했다.
- [x] accessor/constructor 부재로 실패하는 6개 컴파일 오류를 먼저 확인한 뒤 port contract 7개 테스트를 통과시켰다.
- [x] local version store 5개, get version 3개, compare 7개 회귀 테스트와 3개 crate compile check를 통과시켰다.
- [x] boundary scan과 `git diff --check`를 통과해 asset bytes/metadata, filesystem schema, 환경, 로그가 port DTO에 없음을 확인했다.
- [x] local store는 아직 body만 기록하므로 Known state를 재시작 뒤 보존하지 못한다. 다음 태스크는 additive sidecar serializer와 legacy fallback을 구현한다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표는 Phase 2의 persistence/migration과 이후 단계가 남아 있어 미달성임을 확인했다.
- [x] 목표 미달성이므로 루프를 계속한다.
- [x] Known state가 현재 process memory에서만 존재하는 데이터 손실 위험을 다음 우선 작업으로 선택했다.
- [x] 다음 태스크를 additive attachment sidecar write/read와 missing-sidecar legacy fallback의 기능 2개로 제한한다.
- [x] clean Known round-trip, Known empty, legacy fixture, corruption 테스트를 포함한다.
- [x] filesystem 접근을 local adapter에만 두므로 `AGENTS.md` 원칙과 충돌하지 않음을 확인했다.
- [x] 다음 파일명을 `task016.md`로 결정했다.
- [x] task015 완료 후 task016을 생성한다.
- [x] task016 생성 후 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] 기존 snapshot 호출 호환을 보존할 수 없으면 중지한다.
- [ ] port contract 테스트를 실행할 수 없으면 중지한다.
- [ ] port DTO가 infrastructure schema를 알아야만 구현 가능하면 중지하고 재설계한다.
- [ ] AGENTS 원칙과 충돌하면 중지한다.
- [ ] 사용자 기존 변경을 보존할 수 없으면 중지한다.
- [ ] 외부 권한/비밀값/범위 밖 플랫폼 결정이 필요하면 중지한다.
