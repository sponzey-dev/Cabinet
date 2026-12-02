# Task 043. Legacy document store migration to authoritative roots

## 1. Task Purpose

- [x] 기존 `authoring-versions`와 `authoring-current-version` 데이터를 새 권위 roots로 무손실 복제한다.
- [x] `.tasks/plan.md`의 clean/migrated profile, startup migration, current/history 일관성 목표에 기여한다.
- [x] 완료 후 기존 사용자의 문서를 숨기지 않고 새 mutation/query transport로 전환할 수 있어야 한다.

## 2. Current Context

- [x] task041/042 새 command는 `document-versions`와 `document-current-pointers`를 사용한다.
- [x] 현재 UI가 사용한 legacy authoring runtime은 별도 roots를 사용한다.
- [x] UI를 즉시 전환하면 기존 history/current pointer가 새 query에서 보이지 않는다.
- [x] legacy 원본 삭제 또는 서로 다른 target 덮어쓰기는 허용할 수 없다.

## 3. Scope

### Included

- [x] legacy versions/pointers를 staging으로 복사하고 version schema를 검증한다.
- [x] 검증된 staging을 authoritative roots에 원자적으로 publish하고 원본을 보존한다.
- [x] no-data, migrated, already-migrated, conflict/corruption 결과와 startup wiring을 검증한다.

### Excluded

- [ ] React transport 전환은 후속 태스크로 넘긴다.
- [ ] 서로 다른 legacy/authoritative history의 자동 merge는 수행하지 않는다.
- [ ] restore/attachment schema migration은 이 태스크에서 추가하지 않는다.

## 4. Functional Units

### Functional Unit 1

- [x] migration planner가 source/target 존재 상태를 판정한다.
- [x] source가 없으면 `NoLegacyData`, 동일 target이면 `AlreadyMigrated`를 반환한다.
- [x] target에 다른 데이터가 있으면 `Conflict`를 반환하고 아무것도 변경하지 않는다.
- [x] path는 bootstrap app-data root에서만 파생한다.

### Functional Unit 2

- [x] legacy versions와 pointers를 app-data 내부 staging에 재귀 복사한다.
- [x] staging version store의 revision metadata/history 구조를 기존 parser로 검증한다.
- [x] symlink와 일반 파일/디렉터리 외 항목은 거부한다.
- [x] 원본 legacy roots는 수정하거나 삭제하지 않는다.

### Functional Unit 3

- [x] 검증된 staging을 authoritative roots로 rename publish한다.
- [x] version publish 뒤 pointer publish 실패 시 재실행이 완료할 수 있어야 한다.
- [x] migration 완료 marker는 두 target 검증 뒤에만 기록한다.
- [x] desktop startup이 mutation/query runtime 조립 전에 migration을 실행한다.

## 5. Architecture Notes

- [x] migration은 filesystem boundary adapter에 둔다.
- [x] domain/usecase에 경로, directory copy, platform API를 넣지 않는다.
- [x] 결과 enum과 error enum을 stable contract로 제공한다.
- [x] concrete migration은 composition root에서 한 번 실행한다.
- [x] target 충돌을 자동 merge하지 않는다.
- [x] legacy authoring runtime은 migration 기간 동안 회귀 호환을 유지한다.

## 6. Configuration Rules

- [x] app-data root와 body policy는 bootstrap 인자로 받는다.
- [x] 환경 변수와 외부 설정 파일을 migration 중 읽지 않는다.
- [x] source/target/staging 이름은 코드의 안정적 내부 상수로 관리한다.
- [x] runtime 중 동적 root 변경 API를 만들지 않는다.
- [x] clean install은 별도 설정 없이 `NoLegacyData`로 통과한다.
- [x] 외부 DB, Git CLI, Node.js를 요구하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] migration 정상 결과에 문서 ID/path/body를 기록하지 않는다.
- [x] startup 실패는 stable error category만 상위에 반환한다.
- [x] 이 태스크에서 console/file product log를 새로 추가하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] 향후 진단은 root 이름이 아닌 migration state/count만 허용한다.
- [x] 파일명과 문서 원문을 금지한다.
- [x] 기본 비활성 정책을 유지한다.

### Development Log

- [x] temp profile의 tree/readback assertion으로 검증한다.
- [x] production 코드에 print를 추가하지 않는다.
- [x] 테스트 이후 임시 staging fixture를 정리한다.

## 8. State Machine Requirements

- [x] migration 절차를 inspect, stage, validate, versions publish, pointers publish, marker 완료 순서로 고정한다.
- [x] 종료 상태를 `NoLegacyData`, `AlreadyMigrated`, `Migrated`로 정의한다.
- [x] 실패 상태를 `Conflict`, `CorruptedLegacy`, `StorageUnavailable`로 정의한다.
- [x] version만 publish된 partial state는 재실행 시 pointer publish로 이어진다.
- [x] target 존재/동일성 검증으로 publish state를 명시적으로 판정한다.
- [x] 상태 결과를 outcome/error enum으로 테스트 가능하게 노출한다.

## 9. TDD Plan

- [x] migration adapter 부재 RED 테스트를 먼저 작성한다.
- [x] clean profile `NoLegacyData`를 테스트한다.
- [x] legacy document/history를 만든 뒤 migration과 새 query readback을 테스트한다.
- [x] 재실행 `AlreadyMigrated`와 byte-stable target을 테스트한다.
- [x] 서로 다른 target conflict가 source/target을 변경하지 않는지 테스트한다.
- [x] corrupt legacy entry와 symlink를 거부하는 테스트를 작성한다.
- [x] partial version-only publish recovery를 테스트한다.
- [x] startup registration/source contract를 테스트한다.
- [x] 기존 legacy/authoritative runtime 회귀를 실행한다.
- [x] rustfmt, adapter/desktop check, diff check를 실행한다.

## 10. Implementation Checklist

- [x] desktop-adapter integration tests를 먼저 작성한다.
- [x] RED 실패를 확인한다.
- [x] migration outcome/error와 root constants를 정의한다.
- [x] safe recursive staging copy를 구현한다.
- [x] parser 기반 staging validation을 구현한다.
- [x] idempotent/partial-safe publish를 구현한다.
- [x] desktop startup에 migration을 연결한다.
- [x] targeted tests를 통과시킨다.
- [x] 관련 회귀와 binary check를 실행한다.
- [x] completion evidence를 기록한다.

## 11. Validation Checklist

- [x] legacy version/pointer 원본 tree가 migration 전후 동일하다.
- [x] migrated current/history가 새 query에서 읽힌다.
- [x] migration 재실행이 새 revision이나 파일 변경을 만들지 않는다.
- [x] 다른 target을 덮어쓰지 않는다.
- [x] corrupt/symlink source를 publish하지 않는다.
- [x] partial publish를 재실행으로 완료한다.
- [x] filesystem 접근이 adapter에만 있다.
- [x] 환경을 중간 조회하거나 변경하지 않는다.
- [x] 로그에 사용자 데이터가 없다.
- [x] 관련 테스트와 formatting 검사가 통과한다.

## 12. Completion Report

- [x] legacy versions/pointers를 staging 복사하고 parser 검증 후 target 동일성 검사와 rename publish, marker 기록을 수행하도록 구현했다.
- [x] `local_document_store_migration.rs`, adapter export, desktop main, `document_store_migration_tests.rs`를 생성 또는 수정했다.
- [x] adapter 부재 compile RED 후 migration 5 GREEN, desktop authoring/mutation/query 20 GREEN을 확인했다.
- [x] legacy version/pointer byte tree 보존, 새 current/history readback, 재실행 target byte stability를 확인했다.
- [x] divergent target Conflict, corrupt/symlink CorruptedLegacy, version-only partial publish 재개를 확인했다.
- [x] adapter/desktop binary check, rustfmt, diff check가 통과했다. React transport/controller 전환은 남았다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표에 아직 도달하지 않았음을 확인했다.
- [x] TS 전환 검토 중 새 mutation에 projection fanout이 빠져 있음을 확인해 이를 다음 우선순위로 선택했다.
- [x] authoritative pointer 기반 home/search/link/graph enqueue와 failure recovery를 범위로 잡는다.
- [x] client-generated metadata 제거와 stale async UI 영향은 projection 회귀를 막은 뒤의 transport 태스크로 넘긴다.
- [x] 기능을 authoritative event mapping, projection fanout, recovery response의 3개 단위로 제한한다.
- [x] TDD와 `AGENTS.md` 경계를 확인했다.
- [x] 다음 파일명을 `task044.md`로 정했다.
- [x] 현재 태스크 완료 후에만 생성한다.
- [x] 생성 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] legacy 원본 삭제가 필요하면 중지한다.
- [ ] 서로 다른 target 자동 merge가 필요하면 중지한다.
- [ ] 사용자 문서 overwrite가 필요하면 중지한다.
- [ ] `AGENTS.md`와 충돌하면 중지한다.
- [ ] 외부 권한/비밀값이 필요하면 중지한다.
- [ ] 안전한 완료 판단이 불가능하면 중지한다.
