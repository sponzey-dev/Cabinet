# Task 019. Desktop startup revision 이관과 신규 번호 할당

## 1. Task Purpose

- [x] 검증된 revision migrator를 macOS local desktop runtime startup에 연결한다.
- [x] `.tasks/plan.md` Phase 2의 자동 migration과 안정적인 신규 revision number 목표에 기여한다.
- [x] 완료 후 legacy workspace는 runtime 생성 시 자동 이관되고 신규 create/update 이력은 같은 실행 중 즉시 순차 번호를 가져야 한다.

## 2. Current Context

- [x] task018에서 전체 preflight, atomic apply, idempotent local migrator를 완성했다.
- [x] migrator는 명시적 메서드일 뿐 desktop runtime constructor에서 호출되지 않는다.
- [x] 현재 authoring append는 LegacyUnassigned entry를 그대로 저장해 restart 전 history에 번호가 없다.
- [x] 이번 태스크는 local store allocation과 desktop composition root 연결만 수행하고 공통 commit/journal port는 후속으로 분리한다.

## 3. Scope

### Included

- [x] local append가 history tail 기반 expected next revision을 계산해 legacy input에 번호를 할당한다.
- [x] Desktop authoring/projection runtime 생성 시 revision migration을 실행한다.
- [x] migration/allocation corruption을 stable startup/storage error로 반환한다.

### Excluded

- [x] create/update presentation input에서 version ID/snapshot ref를 제거하지 않는다.
- [x] attach/link/unlink mutation commit을 구현하지 않는다.
- [x] generic migration runner callback과 product log를 변경하지 않는다.

## 4. Functional Units

이번 태스크는 기능 3개 단위로만 구성한다.

### Functional Unit 1

- [x] append 전 기존 history를 검증하고 expected next number를 계산해 legacy entry에 할당한다.
- [x] 입력은 VersionRecord와 current persisted history이고 출력은 assigned entry를 가진 저장 결과다.
- [x] 첫 append가 1, 다음 append가 2이며 explicit assigned 값은 expected와 같을 때만 성공하면 완료다.
- [x] timestamp/directory count/opaque ID에서 번호를 계산하거나 mismatch를 덮어쓰면 실패다.

### Functional Unit 2

- [x] authoring runtime constructor가 local version store를 조립한 직후 migrator를 1회 실행한다.
- [x] 입력은 startup app data path/body policy이고 출력은 ready runtime 또는 stable startup error다.
- [x] legacy fixture가 첫 command 전에 이관되고 재시작이 idempotent면 성공이다.
- [x] command 중간마다 전체 migration scan을 반복하면 실패다.

### Functional Unit 3

- [x] projection runtime도 같은 version root를 열기 전에 migration을 실행하고 failure를 숨기지 않는다.
- [x] 입력은 같은 local root이고 출력은 ready runtime 또는 stable migration error다.
- [x] authoring/projection 어느 쪽이 먼저 시작해도 같은 결과면 성공이다.
- [x] corruption을 빈 history로 처리하거나 UI loading으로 숨기면 실패다.

## 5. Architecture Notes

- [x] allocation과 filesystem migration은 LocalVersionStore adapter가 담당한다.
- [x] runtime constructor는 composition root로서 adapter 초기화 실패를 stable boundary error로 mapping한다.
- [x] domain/usecase는 path, scan, migration 구현에 의존하지 않는다.
- [x] history sequence가 allocation의 유일한 persisted ordering source다.
- [x] migration은 startup 1회만 실행하고 command handler에서 환경/설정을 재조회하지 않는다.
- [x] 공통 revision commit port 도입 전 임시 concrete orchestration을 더 넓게 확산하지 않는다.

## 6. Configuration Rules

- [x] app data root와 body policy는 constructor 인자로만 전달한다.
- [x] 환경 변수를 runtime 내부에서 읽지 않는다.
- [x] migration enable flag나 수동 설정 파일을 추가하지 않는다.
- [x] 설치/첫 실행/재시작 모두 자동 migration을 사용한다.
- [x] numbering policy는 process 중간에 변경하지 않는다.
- [x] 테스트는 temp app data root를 명시적으로 전달한다.

## 7. Logging Requirements

### Product Log

- [x] 이번 태스크에서 raw log를 추가하지 않는다.
- [x] startup failure는 stable error code만 반환한다.
- [x] body/title/path/version ID를 오류 문자열에 넣지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] history/entry 원문 dump를 금지한다.
- [x] 향후 진단은 migrated count/error code만 사용해야 한다.
- [x] 기본 비활성 정책을 유지한다.

### Development Log

- [x] integration test assertion으로 startup migration을 검증한다.
- [x] runtime print를 추가하지 않는다.
- [x] production 기본 경로에 개발 로그를 포함하지 않는다.

## 8. State Machine Requirements

- [x] startup은 기존 bootstrap의 store initialization 단계에서 migration을 완료한 뒤 ready가 된다.
- [x] migration 실패 시 runtime을 생성하지 않고 failed 결과를 반환한다.
- [x] append는 expected next revision guard를 단일 결정으로 처리한다.
- [x] assigned mismatch를 boolean conflict flag로 숨기지 않는다.
- [x] 재실행 migration은 zero-change Completed다.
- [x] command 중간 dynamic migration 상태를 추가하지 않는다.
- [x] multi-process commit lock은 후속 공통 commit 태스크에서 다룬다.

## 9. TDD Plan

- [x] direct local append가 1,2를 즉시 할당하는 실패 테스트를 먼저 작성한다.
- [x] explicit expected/mismatched assigned append 테스트를 작성한다.
- [x] legacy fixture를 만든 뒤 authoring runtime startup이 이관하는 테스트를 작성한다.
- [x] same runtime history DTO가 revision number를 노출하는 테스트를 작성한다.
- [x] second startup idempotency 테스트를 작성한다.
- [x] corrupt revision fixture에서 authoring/projection constructor 실패 테스트를 작성한다.
- [x] environment/log/raw data 부재를 source scan으로 검증한다.
- [x] filesystem은 temp integration fixture로 검증한다.
- [x] 실패 확인 후 최소 allocation/startup wiring을 구현한다.
- [x] 통과 후 두 runtime의 store initialization 중복을 작은 helper로 정리한다.

## 10. Implementation Checklist

- [x] adapter/runtime integration 테스트를 먼저 작성한다.
- [x] immediate allocation/startup migration 부재로 실패하는지 확인한다.
- [x] append next revision preflight와 assignment를 구현한다.
- [x] explicit assignment mismatch guard를 구현한다.
- [x] authoring runtime startup migration을 연결한다.
- [x] projection runtime startup migration을 연결한다.
- [x] history DTO에 user-facing revision number를 추가한다.
- [x] stable migration failure mapping을 구현한다.
- [x] targeted rustfmt와 boundary scan을 실행한다.
- [x] desktop/adapter/domain/port/usecase 회귀를 실행한다.

## 11. Validation Checklist

- [x] 첫/두 번째 append가 revision 1/2를 가진다.
- [x] explicit expected number만 허용되고 mismatch는 write 전에 거부된다.
- [x] legacy workspace가 authoring/projection startup에서 자동 이관된다.
- [x] same runtime history가 revision number를 제공한다.
- [x] 재시작 migration이 idempotent다.
- [x] corrupt fixture에서 runtime이 ready가 되지 않는다.
- [x] migration scan이 command마다 반복되지 않는다.
- [x] 환경/global mutable state/raw log가 없다.
- [x] 기능이 adapter/composition root 범위로 제한됐다.
- [x] 관련 테스트와 `git diff --check`가 통과한다.

## 12. Completion Report

- [x] LocalVersionStore append가 document history를 검증해 expected next revision을 계산하고 legacy entry에 즉시 번호를 할당하도록 구현했다.
- [x] explicit assigned number는 expected와 일치할 때만 허용하고 mismatch는 entry 파일 생성 전 `Conflict`로 거부한다.
- [x] authoring/projection runtime constructor가 같은 `authoring-versions` store를 조립한 직후 idempotent migrator를 1회 실행한다.
- [x] migration corruption은 각각 `DOCUMENT_AUTHORING_REVISION_MIGRATION_FAILED`, `PROJECTION_REVISION_MIGRATION_FAILED`로 runtime ready 전에 반환한다.
- [x] desktop history DTO가 non-zero `revisionNumber`를 노출하고 미할당 entry는 0으로 숨기지 않고 `DOCUMENT_HISTORY_REVISION_UNAVAILABLE`로 거부한다.
- [x] local store, desktop runtime, desktop integration test를 수정했다.
- [x] append 테스트 2개가 기능 부재로 실패하고 desktop DTO 테스트가 2개 컴파일 오류로 실패하는 것을 먼저 확인했다.
- [x] local store 14개, desktop authoring 12개, create 4개, update 3개, restore 3개, durable flow 2개 테스트를 통과시켰다.
- [x] startup legacy migration/재실행 byte-stable/corruption failure와 same-runtime revision 1 노출을 검증했다.
- [x] `git diff --check`와 추가 코드 raw log/environment scan을 통과했다.
- [x] desktop 전체 lib의 기존 graph fan-out 테스트는 ready_count 기대 6/실제 4로 별도 재현됐으며 이번 revision 변경 경로 밖의 선행 불일치로 기록했다.
- [x] multi-process serialization과 create/update/attach/link/unlink 공통 commit/journal 계약은 다음 태스크로 남아 있다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표는 공통 commit/journal과 이후 Phase 2~8 목표가 남아 있어 미달성임을 확인했다.
- [x] 목표 미달성이므로 루프를 계속한다.
- [x] mutation별 version append/pointer/journal 중복을 제거할 공통 port 계약을 다음 우선 작업으로 선택했다.
- [x] 다음 태스크를 operation identity/mutation kind 값, revision commit port, operation journal port의 기능 3개로 제한한다.
- [x] create expected-none, update expected-current, idempotency lookup/record, typed conflict 테스트를 포함한다.
- [x] port 계약만 먼저 정의해 concrete filesystem 결합을 막으므로 `AGENTS.md` 원칙과 충돌하지 않음을 확인했다.
- [x] 다음 파일명을 `task020.md`로 결정했다.
- [x] task019 완료 후 task020을 생성한다.
- [x] task020 생성 후 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] startup 전에 migration을 실행할 수 없으면 중지한다.
- [ ] expected next revision을 history에서 검증할 수 없으면 중지한다.
- [ ] allocation이 domain에서 filesystem을 요구하면 중지하고 재설계한다.
- [ ] AGENTS 원칙과 충돌하면 중지한다.
- [ ] 사용자 기존 변경을 보존할 수 없으면 중지한다.
- [ ] 외부 권한/비밀값/범위 밖 플랫폼 결정이 필요하면 중지한다.
