# Task 016. 로컬 버전 첨부 sidecar 영속화

## 1. Task Purpose

- [x] Known attachment snapshot을 로컬 버전 저장소 재시작 뒤에도 보존한다.
- [x] `.tasks/plan.md` Phase 2의 additive metadata와 legacy body-only 호환 목표에 기여한다.
- [x] 완료 후 신규 Known snapshot은 sidecar로 round-trip하고 기존 sidecar 없는 snapshot은 LegacyUnknown으로 안전하게 읽혀야 한다.

## 2. Current Context

- [x] task015에서 `VersionSnapshot`이 attachment state를 보존하도록 port DTO를 확장했다.
- [x] 현재 local version store는 entry와 body만 기록하고 읽을 때 body-only constructor를 사용한다.
- [x] 따라서 Known state는 append 직후 store를 다시 읽으면 LegacyUnknown으로 손실된다.
- [x] 이번 태스크는 local adapter serializer만 변경하고 migration/revision commit/usecase 전환은 후속으로 분리한다.

## 3. Scope

### Included

- [x] Known state를 version directory의 additive schema-versioned attachment sidecar에 원자적으로 기록한다.
- [x] sidecar를 읽어 Known empty/populated state를 복원하고 sidecar 부재만 LegacyUnknown으로 매핑한다.
- [x] malformed/unsupported/duplicate sidecar를 `CorruptedHistory`로 거부한다.

### Excluded

- [x] legacy snapshot에 sidecar를 일괄 생성하는 migration은 구현하지 않는다.
- [x] revision number와 history entry schema를 변경하지 않는다.
- [x] create/update/attach/link/unlink usecase를 Known 생성 경로로 전환하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2개 단위로만 구성한다.

### Functional Unit 1

- [x] Known empty/populated snapshot을 version별 attachment sidecar에 저장한다.
- [x] 입력은 `AttachmentSnapshotState::Known`, 출력은 schema version과 reference ID/label만 가진 구조화 파일이다.
- [x] asset bytes/metadata를 복제하지 않고 atomic writer를 사용하면 성공이다.
- [x] LegacyUnknown을 빈 Known sidecar로 기록하거나 raw body/path를 포함하면 실패다.

### Functional Unit 2

- [x] sidecar 존재 시 Known을 검증 복원하고 부재 시 LegacyUnknown을 반환한다.
- [x] 입력은 version directory와 sidecar bytes, 출력은 typed attachment state 또는 stable store error다.
- [x] empty/populated round-trip과 old fixture fallback이 성공하고 corruption이 거부되면 성공이다.
- [x] parse 실패를 LegacyUnknown이나 empty Known으로 숨기면 실패다.

## 5. Architecture Notes

- [x] 변경 계층은 local version store infrastructure adapter와 adapter contract test다.
- [x] adapter DTO가 filesystem JSON schema와 domain value 사이 mapping을 담당한다.
- [x] domain/port는 serde, path, filesystem에 의존하지 않는다.
- [x] 외부 I/O는 local adapter 내부에서만 수행한다.
- [x] 기존 atomic text writer를 재사용한다.
- [x] asset object bytes는 content-addressed store에만 남기고 sidecar에 넣지 않는다.

## 6. Configuration Rules

- [x] sidecar schema version과 파일명은 adapter 코드 상수로 고정한다.
- [x] 외부 설정 파일이나 환경 변수를 추가하지 않는다.
- [x] bootstrap 이후 동적으로 serializer 규칙을 바꾸지 않는다.
- [x] sidecar 부재 판정은 `NotFound`에만 적용한다.
- [x] 테스트는 임시 local root와 명시적 fixture를 사용한다.
- [x] 사용자의 수동 migration/config 편집을 요구하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] adapter 내부에서 새 로그를 추가하지 않는다.
- [x] body, asset ID, label, 파일 경로를 기록하지 않는다.
- [x] 손상은 기존 `version_store.corrupted_history` 경계 오류로 반환한다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] sidecar 원문과 reference 목록 dump를 금지한다.
- [x] 향후 진단은 state/count/schema version만 사용해야 한다.
- [x] 활성화/만료 정책을 변경하지 않는다.

### Development Log

- [x] adapter 테스트 assertion으로 serializer round-trip을 검증한다.
- [x] runtime print를 추가하지 않는다.
- [x] production 기본 경로에 개발 로그를 포함하지 않는다.

## 8. State Machine Requirements

- [x] 단일 sidecar serializer는 별도 상태머신이 필요하지 않다.
- [x] Known/LegacyUnknown 의미는 domain enum을 그대로 사용한다.
- [x] sidecar 부재와 sidecar 손상을 별도 결과로 구분한다.
- [x] 손상 파일을 자동 덮어쓰거나 상태 flag로 숨기지 않는다.
- [x] 다중 파일 commit 복구 상태머신은 후속 공통 commit 태스크에서 정의한다.
- [x] read operation은 side effect를 만들지 않는다.
- [x] append의 기존 conflict guard를 유지한다.

## 9. TDD Plan

- [x] Known populated append/restart round-trip 실패 테스트를 먼저 작성한다.
- [x] Known empty round-trip 테스트를 작성한다.
- [x] sidecar 없는 legacy version이 LegacyUnknown인 테스트를 작성한다.
- [x] malformed JSON, unsupported schema/state, invalid/duplicate asset ID 테스트를 작성한다.
- [x] sidecar가 asset bytes/metadata를 포함하지 않는 테스트를 작성한다.
- [x] filesystem은 실제 temp adapter fixture로 검증하고 domain/usecase를 중복 검증하지 않는다.
- [x] 환경/logging 부재를 source scan으로 검증한다.
- [x] local adapter 밖 serde/path 의존이 추가되지 않는지 확인한다.
- [x] 실패 확인 후 최소 sidecar DTO/mapper를 구현한다.
- [x] 통과 후 read/write mapping 중복을 정리한다.

## 10. Implementation Checklist

- [x] local adapter 테스트를 먼저 작성한다.
- [x] sidecar constant/round-trip 부재로 실패하는지 확인한다.
- [x] schema-versioned serializer DTO를 구현한다.
- [x] Known state atomic sidecar write를 구현한다.
- [x] sidecar read/validate/domain mapping을 구현한다.
- [x] missing sidecar LegacyUnknown fallback을 구현한다.
- [x] corrupt sidecar error mapping을 구현한다.
- [x] raw body/reference 로그를 추가하지 않는다.
- [x] targeted rustfmt와 boundary scan을 실행한다.
- [x] local store/port/usecase 관련 회귀를 실행한다.

## 11. Validation Checklist

- [x] Known empty/populated state가 restart 뒤 보존된다.
- [x] legacy sidecar 부재가 LegacyUnknown이다.
- [x] malformed/unsupported/invalid/duplicate sidecar가 거부된다.
- [x] sidecar에는 schema version, state, asset ID, label만 있다.
- [x] asset bytes와 catalog metadata가 복제되지 않는다.
- [x] filesystem/serde 의존은 adapter에만 있다.
- [x] 기존 body-only version fixture가 계속 읽힌다.
- [x] 환경/global mutable state/raw log가 없다.
- [x] 기능이 local serializer 범위로 제한됐다.
- [x] 관련 테스트와 `git diff --check`가 통과한다.

## 12. Completion Report

- [x] version directory에 `attachments.json` sidecar를 추가하고 schema version 1, state `known`, asset ID/label 배열만 직렬화하도록 구현했다.
- [x] Known empty/populated는 sidecar를 원자적으로 기록하고 재시작 뒤 복원하며 LegacyUnknown은 sidecar를 기록하지 않는다.
- [x] sidecar `NotFound`만 LegacyUnknown으로 매핑하고 malformed JSON, 미지원 schema/state, invalid/duplicate asset ID는 `CorruptedHistory`로 거부한다.
- [x] adapter Cargo dependency에 serde/serde_json을 추가하고 local version store 구현 및 테스트를 수정했다.
- [x] sidecar 상수 부재 컴파일 실패를 먼저 확인한 뒤 local store 8개 테스트를 통과시켰다.
- [x] port 7개, get version 3개, compare 7개, restore 3개 회귀 테스트를 통과시켰다.
- [x] source scan과 `git diff --check`를 통과해 asset bytes/catalog metadata, 환경, raw log가 sidecar에 포함되지 않고 serde/filesystem이 adapter 밖으로 새지 않음을 확인했다.
- [x] entry/body/sidecar/history 다중 파일 append는 아직 하나의 원자 commit이 아니며 crash recovery와 legacy revision migration은 후속 태스크에서 해결해야 한다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표는 revision number, commit/journal, mutation/restore/UI 등 잔여 목표가 있어 미달성임을 확인했다.
- [x] 목표 미달성이므로 루프를 계속한다.
- [x] 안정적인 사용자 version label과 migration의 전제인 immutable revision number 계약을 다음 우선 작업으로 선택했다.
- [x] 다음 태스크를 revision number domain 값과 VersionEntry/HistoryPage 계약 연결의 기능 2개로 제한한다.
- [x] zero 거부, immutable identity, pagination 보존, legacy 미할당 상태 테스트를 포함한다.
- [x] schema migration은 adapter 후속 태스크로 분리하므로 `AGENTS.md` 원칙과 충돌하지 않음을 확인했다.
- [x] 다음 파일명을 `task017.md`로 결정했다.
- [x] task016 완료 후 task017을 생성한다.
- [x] task017 생성 후 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] corruption을 LegacyUnknown과 구분할 수 없으면 중지한다.
- [ ] local adapter 테스트를 실행할 수 없으면 중지한다.
- [ ] sidecar가 asset bytes를 복제해야만 구현 가능하면 중지하고 재설계한다.
- [ ] AGENTS 원칙과 충돌하면 중지한다.
- [ ] 사용자 기존 변경을 보존할 수 없으면 중지한다.
- [ ] 외부 권한/비밀값/범위 밖 플랫폼 결정이 필요하면 중지한다.
