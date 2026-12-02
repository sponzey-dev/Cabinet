# Task 017. 불변 문서 revision number 계약

## 1. Task Purpose

- [x] 문서 이력의 사용자 표시 순서를 안정적으로 식별하는 non-zero revision number를 도메인에 추가한다.
- [x] `.tasks/plan.md` Phase 2의 immutable monotonic revision number와 legacy migration 기반 목표에 기여한다.
- [x] 완료 후 신규/이관된 VersionEntry는 할당 번호를 보존하고 기존 entry는 legacy 미할당 상태로 명시적으로 구분돼야 한다.

## 2. Current Context

- [x] task016에서 attachment snapshot sidecar round-trip과 legacy fallback을 완성했다.
- [x] 현재 VersionEntry는 opaque version ID와 생성 시각만 가지므로 안정적인 사용자 revision label을 제공할 수 없다.
- [x] 기존 entry constructor와 파일 fixture가 많아 즉시 number를 필수 인자로 바꾸면 migration 전 읽기가 불가능하다.
- [x] 이번 태스크는 domain/port 계약만 정의하고 local store 자동 migration은 후속 태스크로 분리한다.

## 3. Scope

### Included

- [x] non-zero `DocumentRevisionNumber` 값과 stable validation error를 정의한다.
- [x] `VersionEntry`에 Assigned/LegacyUnassigned 상태를 추가하고 한 번만 할당되게 한다.
- [x] HistoryPage/FakeVersionStore pagination이 assigned number를 보존하는 계약을 검증한다.

### Excluded

- [x] local entry file schema와 bootstrap migration을 변경하지 않는다.
- [x] 다음 revision number를 계산하거나 동시 commit lock을 구현하지 않는다.
- [x] UI version label과 opaque action token을 구현하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2개 단위로만 구성한다.

### Functional Unit 1

- [x] revision number는 1 이상 값만 허용하고 u64 값을 immutable value로 노출한다.
- [x] 입력은 u64이고 출력은 validated number 또는 stable domain error다.
- [x] 1과 최대값이 성공하고 0이 거부되면 성공이다.
- [x] 문자열/version ID/created_at으로 revision을 암묵 추론하면 실패다.

### Functional Unit 2

- [x] VersionEntry가 Assigned number와 LegacyUnassigned를 명시적으로 구분하고 assigned 값을 재할당하지 못하게 한다.
- [x] 입력은 기존 entry와 validated number이고 출력은 새 immutable entry 또는 already-assigned error다.
- [x] pagination/clone 뒤 assigned number가 유지되고 legacy가 별도 상태면 성공이다.
- [x] mutable setter나 Option 숫자만으로 legacy 의미를 숨기면 실패다.

## 5. Architecture Notes

- [x] 변경 계층은 domain version model과 port contract test로 제한한다.
- [x] revision 값과 assignment invariant는 domain이 소유한다.
- [x] port HistoryPage는 domain VersionEntry를 그대로 전달하고 번호를 재계산하지 않는다.
- [x] adapter filesystem/schema 접근은 이번 태스크에 포함하지 않는다.
- [x] monotonic allocation과 concurrency guard는 후속 commit/migration adapter가 수행한다.
- [x] 전역 counter, hidden clock, static mutable state를 추가하지 않는다.

## 6. Configuration Rules

- [x] revision 시작값 1과 zero 거부는 domain invariant로 고정한다.
- [x] 외부 설정 파일과 환경 변수를 추가하지 않는다.
- [x] runtime 중간에 numbering 정책을 변경하지 않는다.
- [x] 테스트는 number value를 명시적으로 생성한다.
- [x] migration batch 설정은 후속 adapter 태스크로 넘긴다.
- [x] local bootstrap을 이번 태스크에서 변경하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] domain 값 생성 로그를 추가하지 않는다.
- [x] version ID/body/title을 기록하지 않는다.
- [x] stable error code만 외부 경계가 mapping할 수 있게 한다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] history entry 전체 dump를 금지한다.
- [x] 향후 migration 진단은 assigned count/range만 사용해야 한다.
- [x] 활성화/만료 정책을 변경하지 않는다.

### Development Log

- [x] 테스트 assertion으로 assignment/pagination을 검증한다.
- [x] runtime print를 추가하지 않는다.
- [x] production 기본 경로에 개발 로그를 포함하지 않는다.

## 8. State Machine Requirements

- [x] 두 상태의 immutable assignment 값이므로 별도 절차 상태머신은 필요하지 않다.
- [x] 상태는 `LegacyUnassigned`와 `Assigned`로 명시한다.
- [x] 허용 전이는 consume-based `LegacyUnassigned -> Assigned` 하나다.
- [x] `Assigned -> Assigned` 재할당은 typed error로 거부한다.
- [x] migration 실행 상태머신은 후속 adapter 태스크에서 정의한다.
- [x] boolean assigned flag를 추가하지 않는다.
- [x] 외부 side effect가 없다.

## 9. TDD Plan

- [x] zero revision number 거부 실패 테스트를 먼저 작성한다.
- [x] 1과 u64 최대 경계값 테스트를 작성한다.
- [x] 기존 VersionEntry가 LegacyUnassigned인 테스트를 작성한다.
- [x] 최초 assignment 성공과 재assignment 실패 테스트를 작성한다.
- [x] created_at과 revision state가 독립적으로 보존되는 테스트를 작성한다.
- [x] HistoryPage pagination assigned number 보존 테스트를 작성한다.
- [x] 외부 dependency/test double이 필요 없음을 확인한다.
- [x] 환경/logging/global counter 부재를 source scan으로 검증한다.
- [x] 실패 확인 후 최소 domain types/accessor를 구현한다.
- [x] 통과 후 assignment validation 중복을 정리한다.

## 10. Implementation Checklist

- [x] domain/port contract 테스트를 먼저 작성한다.
- [x] revision 타입/accessor 부재로 실패하는지 확인한다.
- [x] revision number 값과 validation error를 구현한다.
- [x] explicit assignment state를 구현한다.
- [x] VersionEntry legacy constructor와 consume-based assignment를 구현한다.
- [x] assigned 재할당 guard와 stable error code를 구현한다.
- [x] HistoryPage 보존 계약을 검증한다.
- [x] adapter/schema/usecase를 변경하지 않는다.
- [x] targeted rustfmt와 boundary scan을 실행한다.
- [x] domain/port/adapter 기존 회귀를 실행한다.

## 11. Validation Checklist

- [x] revision 0은 거부되고 1과 최대값은 허용된다.
- [x] 기존 VersionEntry는 LegacyUnassigned다.
- [x] 최초 assignment만 성공한다.
- [x] assignment 뒤 number가 immutable하게 보존된다.
- [x] created_at과 revision state가 독립적이다.
- [x] pagination/clone이 assigned number를 보존한다.
- [x] 전역 counter/clock/schema 의존이 없다.
- [x] raw history/body 로그가 없다.
- [x] 기능이 domain/port 계약 범위로 제한됐다.
- [x] 관련 테스트와 `git diff --check`가 통과한다.

## 12. Completion Report

- [x] `DocumentRevisionNumber`는 1 이상 u64만 허용하고 `InvalidRevisionNumber` stable error code를 제공한다.
- [x] `DocumentRevisionNumberState`는 `LegacyUnassigned`와 `Assigned`를 명시적으로 구분하며 기존 `VersionEntry::new`는 legacy 상태를 만든다.
- [x] consume-based `with_revision_number`는 최초 할당만 허용하고 재할당을 `RevisionNumberAlreadyAssigned`로 거부한다.
- [x] domain version model/test와 port version store contract test를 수정했다.
- [x] 타입/accessor 부재로 발생한 8개 컴파일 오류를 먼저 확인한 뒤 domain version 6개 테스트를 통과시켰다.
- [x] port contract 8개와 local version store 8개 회귀 테스트를 통과시켰다.
- [x] zero/1/u64 최대, legacy/assigned, created-at 독립성, 재할당, pagination 보존 경계를 검증했다.
- [x] source scan과 `git diff --check`를 통과했으며 전역 counter, filesystem/schema, 환경, 로그 의존이 없다.
- [x] 번호 영속화, oldest-to-newest allocation, 자동/idempotent migration은 아직 구현되지 않아 다음 태스크로 넘긴다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표는 revision persistence/migration과 이후 단계가 남아 있어 미달성임을 확인했다.
- [x] 목표 미달성이므로 루프를 계속한다.
- [x] local entry file이 assigned number를 보존하지 못하는 실제 잔여 위험을 다음 우선 작업으로 선택했다.
- [x] 다음 태스크를 assigned number read/write와 legacy history oldest-to-newest idempotent migration의 기능 2개로 제한한다.
- [x] 재시작 round-trip, mixed legacy/assigned, rerun no-op, malformed history 실패 테스트를 포함한다.
- [x] filesystem/migration을 adapter에 격리하므로 `AGENTS.md` 원칙과 충돌하지 않음을 확인했다.
- [x] 다음 파일명을 `task018.md`로 결정했다.
- [x] task017 완료 후 task018을 생성한다.
- [x] task018 생성 후 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] legacy entry를 명시적으로 표현할 수 없으면 중지한다.
- [ ] domain/port 테스트를 실행할 수 없으면 중지한다.
- [ ] revision number가 filesystem schema에 의존해야만 구현 가능하면 중지하고 재설계한다.
- [ ] AGENTS 원칙과 충돌하면 중지한다.
- [ ] 사용자 기존 변경을 보존할 수 없으면 중지한다.
- [ ] 외부 권한/비밀값/범위 밖 플랫폼 결정이 필요하면 중지한다.
