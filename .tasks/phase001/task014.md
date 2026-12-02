# Task 014. 문서 첨부 snapshot 도메인 상태

## 1. Task Purpose

- [x] 문서 version의 첨부 관계가 알려진 상태와 legacy 미확인 상태를 타입 수준에서 구분한다.
- [x] `.tasks/plan.md` Phase 2의 `AttachmentSnapshotState::Known/LegacyUnknown`과 데이터 손실 방지 목표에 기여한다.
- [x] 완료 후 empty known attachment와 legacy unknown을 혼동하지 않는 deterministic snapshot 값을 사용할 수 있어야 한다.

## 2. Current Context

- [x] Phase 1에서 sequence diff와 background operation contract 기반을 완성했다.
- [x] 현재 `VersionSnapshot`은 body만 보존하고 과거 첨부 관계가 알려졌는지 표현하지 못한다.
- [x] 기존 body-only snapshot을 빈 첨부로 해석하면 restore 시 현재 attachment가 삭제될 수 있다.
- [x] 이번 태스크는 순수 domain 값만 정의하고 version port/schema/serializer/migration 연결은 후속으로 분리한다.

## 3. Scope

### Included

- [x] `AttachmentSnapshotState::Known`과 `LegacyUnknown`을 명시적으로 정의한다.
- [x] Known state가 정렬된 immutable asset reference/label 목록을 보존한다.
- [x] 같은 asset ID의 중복 reference를 typed error로 거부하고 empty Known을 허용한다.

### Excluded

- [x] `VersionSnapshot` port와 local sidecar schema를 변경하지 않는다.
- [x] legacy file parsing/migration/restore 동작을 구현하지 않는다.
- [x] attachment mutation/commit/journal usecase를 구현하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2개 단위로만 구성한다.

### Functional Unit 1

- [x] Known(empty 포함)과 LegacyUnknown이 서로 다른 enum variant로 비교된다.
- [x] 입력은 validated asset references 또는 legacy marker이고 출력은 immutable state다.
- [x] empty Known의 reference count 0과 LegacyUnknown의 unknown 의미가 구분되면 성공이다.
- [x] Option/빈 Vec/null로 unknown을 암묵적으로 표현하면 실패다.

### Functional Unit 2

- [x] Known attachment set이 asset ID, label 순서로 결정적 정렬되고 duplicate asset ID를 거부한다.
- [x] 입력은 순서가 임의인 `AssetReference` 목록이고 출력은 canonical reference slice다.
- [x] 같은 집합의 입력 순서가 달라도 같은 snapshot이고 label이 보존되면 성공이다.
- [x] asset bytes/metadata 전체를 version에 복제하거나 duplicate를 조용히 제거하면 실패다.

## 5. Architecture Notes

- [x] domain은 attachment snapshot 의미와 canonical ordering 불변식만 소유한다.
- [x] 기존 `AssetId`와 `AssetReference` 값 객체를 재사용한다.
- [x] port/adapter/usecase는 이번 태스크에서 변경하지 않는다.
- [x] serializer 포맷과 filesystem path를 domain에 넣지 않는다.
- [x] asset object bytes는 snapshot 값에 포함하지 않는다.
- [x] 전역 상태와 숨겨진 I/O를 추가하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정과 환경 변수를 추가하지 않는다.
- [x] 정렬/중복 규칙은 domain 불변식으로 고정한다.
- [x] runtime 중간 규칙 변경을 허용하지 않는다.
- [x] 최대 attachment 수 policy는 이번 태스크에 포함하지 않는다.
- [x] 테스트는 값 객체를 직접 생성한다.
- [x] 로컬 설치/실행 설정을 변경하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] domain snapshot 생성 로그를 추가하지 않는다.
- [x] asset ID/label/filename을 기록하지 않는다.
- [x] typed error만 호출 경계가 mapping할 수 있게 한다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] reference 목록 dump를 금지한다.
- [x] 후속 진단은 count/missing count만 사용해야 한다.
- [x] 활성화 scope/expiry 정책을 변경하지 않는다.

### Development Log

- [x] unit assertion으로 canonical ordering을 검증한다.
- [x] runtime print를 추가하지 않는다.
- [x] production 기본 경로에 Development Log를 포함하지 않는다.

## 8. State Machine Requirements

- [x] snapshot은 immutable value이므로 상태머신이 필요하지 않다.
- [x] Known과 LegacyUnknown은 명시적 enum variant다.
- [x] known empty를 unknown으로 전이/변환하지 않는다.
- [x] duplicate는 실패 결과이며 별도 flag로 보존하지 않는다.
- [x] attachment mutation 상태머신은 이번 태스크에서 변경하지 않는다.
- [x] same input set은 same canonical output을 만든다.
- [x] 외부 side effect가 없다.

## 9. TDD Plan

- [x] Known empty와 LegacyUnknown 구분 실패 테스트를 먼저 작성한다.
- [x] one/multiple reference label 보존 테스트를 작성한다.
- [x] reversed input의 canonical equality 테스트를 작성한다.
- [x] duplicate asset ID with same/different label 거부 테스트를 작성한다.
- [x] error code 안정성 테스트를 작성한다.
- [x] 외부 dependency/test double이 필요 없음을 확인한다.
- [x] asset bytes/metadata가 타입에 없음을 source scan으로 검증한다.
- [x] 환경/로그/state machine 부재를 검증한다.
- [x] 실패 확인 후 최소 snapshot types를 구현한다.
- [x] 통과 후 ordering/duplicate 검사 중복을 정리한다.

## 10. Implementation Checklist

- [x] domain snapshot 테스트를 먼저 작성한다.
- [x] 타입 부재로 실패하는지 확인한다.
- [x] Known set과 LegacyUnknown state를 구현한다.
- [x] deterministic sorting을 구현한다.
- [x] duplicate asset ID typed error를 구현한다.
- [x] accessor와 stable error code를 제공한다.
- [x] port/adapter/schema를 변경하지 않는다.
- [x] raw asset data 로그를 추가하지 않는다.
- [x] targeted rustfmt와 boundary scan을 실행한다.
- [x] focused domain/asset 회귀를 실행한다.

## 11. Validation Checklist

- [x] Known(empty)과 LegacyUnknown이 다르다.
- [x] reference label이 보존된다.
- [x] input order와 무관하게 canonical ordering이 같다.
- [x] duplicate asset ID가 거부된다.
- [x] asset bytes/metadata가 snapshot에 없다.
- [x] serializer/filesystem/framework 의존이 없다.
- [x] 환경/global mutable state와 raw log가 없다.
- [x] 불필요한 상태머신이 없다.
- [x] 기능이 순수 domain snapshot 범위로 제한됐다.
- [x] 관련 테스트와 `git diff --check`가 통과한다.

## 12. Completion Report

- [x] `AttachmentSnapshotState`가 `Known(AttachmentSnapshot)`과 `LegacyUnknown`을 별도 variant로 표현하도록 구현했다.
- [x] `AttachmentSnapshot`은 asset ID와 label 순서로 입력을 정렬하고 immutable slice만 노출하도록 구현했다.
- [x] 같은 asset ID가 두 번 등장하면 label 동일 여부와 관계없이 `DuplicateAssetReference`를 반환하며 오류 코드는 `version.duplicate_attachment_reference`다.
- [x] empty Known은 `Some(&[])`, LegacyUnknown은 `None`을 반환해 복원 정책이 두 의미를 혼동하지 않게 했다.
- [x] `crates/cabinet-domain/src/version.rs`를 수정하고 `crates/cabinet-domain/tests/attachment_snapshot_tests.rs`를 생성했다.
- [x] 공개 타입 부재로 실패하는 컴파일 테스트를 먼저 확인한 뒤 attachment 3개, version 3개, asset 3개, asset catalog 2개 테스트를 통과시켰다.
- [x] source boundary scan과 `git diff --check`를 통과했으며 filesystem, serializer, 환경, 로그, asset bytes 의존이 없음을 확인했다.
- [x] `VersionSnapshot` port는 아직 body-only이며 새 상태의 저장/조회 및 legacy 매핑은 `task015`에서 연결해야 한다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표는 Phase 2~8 구현이 남아 있어 미달성임을 확인했다.
- [x] 목표 미달성이므로 루프를 계속한다.
- [x] Phase 2에서 가장 가까운 잔여 경계인 `VersionSnapshot` attachment state 연결을 선택했다.
- [x] 다음 태스크를 body-only legacy 매핑과 explicit Known snapshot 생성의 기능 2개로 제한한다.
- [x] 기존 constructor 호환, Known round-trip, empty/unknown 구분 테스트를 포함한다.
- [x] port가 domain value에만 의존하므로 `AGENTS.md` 의존 방향과 충돌하지 않음을 확인했다.
- [x] 다음 파일명을 `task015.md`로 결정했다.
- [x] task014 완료 후 task015를 생성한다.
- [x] task015 생성 후 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] Known/LegacyUnknown을 타입으로 구분할 수 없으면 중지한다.
- [ ] focused domain 테스트를 실행할 수 없으면 중지한다.
- [ ] snapshot이 asset bytes를 포함해야만 구현 가능하면 중지하고 재설계한다.
- [ ] AGENTS 원칙과 충돌하면 중지한다.
- [ ] 사용자 기존 변경을 보존할 수 없으면 중지한다.
- [ ] 외부 권한/비밀값/범위 밖 플랫폼 결정이 필요하면 중지한다.
