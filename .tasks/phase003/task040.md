# Task 040. Durable 백업 카탈로그 pagination과 재시작

## 1. Task Purpose
- [x] 기존 backup package directory를 안전하게 조회하는 `BackupCatalogPort` adapter를 구현한다.
- [x] `BACKUP-004`의 bounded recent catalog와 process restart durability를 증명한다.
- [x] package path를 외부에 노출하지 않고 restore 선택용 identity와 safe manifest만 반환한다.

## 2. Current Context
- [x] task039에서 최대 50개 newest-first query 계약과 stable errors를 정의했다.
- [x] package store는 workspace/package identity로 manifest build/inspect를 수행한다.
- [x] package directory 이름은 package identity의 hex이고 staging directory는 dot prefix다.
- [x] symlink, malformed directory와 corrupt manifest를 정상 package로 취급하면 안 된다.

## 3. Scope
### Included
- [x] `LocalBackupPackageStore`가 `BackupCatalogPort`를 구현한다.
- [x] 생성 시각 내림차순, identity tie-break, offset cursor와 limit pagination을 구현한다.
- [x] adapter 재생성 후 동일 page/next cursor와 manifest를 반환하는 restart test를 추가한다.
### Excluded
- [x] Tauri command/transport/UI는 변경하지 않는다.
- [x] 별도 catalog index나 migration은 이번 태스크에 추가하지 않는다.
- [x] restore mutation state는 변경하지 않는다.

## 4. Functional Units
### Functional Unit 1. Safe package discovery
- [ ] workspace package root가 없으면 empty page를 반환한다.
- [ ] dot staging directory는 목록에서 제외한다.
- [ ] symlink/non-directory, invalid hex identity와 corrupt manifest는 corrupted catalog로 실패한다.

### Functional Unit 2. Deterministic pagination
- [ ] timestamp descending, 같은 timestamp는 package identity ascending으로 정렬한다.
- [ ] cursor는 canonical decimal offset이고 overflow/비정규 값은 거부한다.
- [ ] next cursor는 남은 record가 있을 때만 반환한다.

### Functional Unit 3. Restart durability
- [ ] 실제 package 두 개를 서로 다른 clock으로 생성한다.
- [ ] limit 1의 첫 page/next cursor와 두 번째 page를 검증한다.
- [ ] adapter를 drop/recreate한 뒤 첫 page가 동일함을 검증한다.

## 5. Architecture Notes
- [x] filesystem I/O는 adapter 내부에만 둔다.
- [x] adapter는 inward `BackupCatalogPort`를 구현하고 usecase 결정을 포함하지 않는다.
- [x] package validation/manifest decode는 기존 package store 경계를 재사용한다.
- [x] 전역 상태와 환경 접근을 추가하지 않는다.

## 6. Configuration Rules
- [x] 기존 immutable `LocalBackupPackagePolicy`와 app-data root 생성자 주입을 유지한다.
- [x] runtime config/environment를 재조회하지 않는다.
- [x] cursor/limit은 명시적 port 인자다.

## 7. Logging Requirements
- [x] read adapter에 Product/Field/Development Log를 추가하지 않는다.
- [x] 오류에 path나 package 원문을 포함하지 않는다.

## 8. State Machine Requirements
- [x] read-only pagination이므로 상태머신을 추가하지 않는다.
- [x] staging package는 operation state로 남기고 ready catalog에 포함하지 않는다.

## 9. TDD Plan
- [x] adapter trait 미구현 상태에서 restart/pagination 테스트 실패를 확인한다.
- [x] empty, pagination, restart, malformed cursor를 테스트한다.
- [x] symlink/corrupt manifest fail-closed 테스트를 추가한다.
- [x] 최소 adapter 구현 후 focused package store 회귀를 실행한다.

## 10. Implementation Checklist
- [x] 실패 테스트를 먼저 작성한다.
- [x] identity hex decode와 canonical 검증을 구현한다.
- [x] safe directory enumeration과 manifest inspect를 구현한다.
- [x] deterministic sort/page를 구현한다.
- [x] 포맷과 테스트를 실행한다.

## 11. Validation Checklist
- [ ] adapter 교체/재생성 후 결과가 같다.
- [ ] limit보다 많은 record를 반환하지 않는다.
- [ ] staging/symlink/corrupt package를 성공으로 오인하지 않는다.
- [ ] path/checksum/content가 catalog output에 추가되지 않는다.
- [ ] filesystem 접근이 adapter 밖으로 누출되지 않는다.

## 12. Completion Report
- [x] RED는 `LocalBackupPackageStore`의 `BackupCatalogPort` 미구현으로 실패했다.
- [x] package root safe scan, canonical hex identity/cursor, deterministic pagination을 기존 store에 구현했다.
- [x] package store test 10건과 backup catalog/package usecase test 9건이 통과했다.
- [x] symlink와 corrupt manifest는 전체 catalog를 fail-closed 처리하고 외부 target을 읽거나 변경하지 않는다.
- [x] 현재 구현은 page 생성 시 manifest 전체를 scan하므로 1,000개 p95 검증 후 index 필요성을 판단해야 한다.

## 13. Next Task Decision Hook
- [x] Phase 7 catalog는 durable adapter까지 완료됐지만 native/UI 연결은 미달이다.
- [x] Tauri list command, strict transport와 controller query state를 다음 태스크로 정의한다.
- [x] `task041.md`를 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] 기존 package directory가 identity를 안전하게 복구할 수 없다.
- [ ] 1,000 manifest scan이 p95 300ms를 구조적으로 만족할 수 없다.
- [ ] symlink/corrupt package를 건너뛸지 전체 실패할지 사용자 결정 없이는 정할 수 없다.
