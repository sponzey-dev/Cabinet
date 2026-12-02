# Task 039. Bounded 백업 카탈로그 Port와 조회 유스케이스

## 1. Task Purpose
- [x] 재시작 후에도 최근 백업을 찾을 수 있는 bounded catalog 계약을 정의한다.
- [x] `.tasks/plan.md`의 `BACKUP-004`, Phase 7 catalog/selection 진입 조건을 구현한다.
- [x] 파일시스템과 UI를 연결하기 전에 조회 입력·출력·오류 경계를 독립적으로 검증한다.

## 2. Current Context
- [x] backup package 생성/검증/restore runtime과 현재 session manifest 표시는 존재한다.
- [x] 기존 package store는 package identity를 알아야 manifest를 조회하며 목록 조회 port가 없다.
- [x] Backup UI snapshot은 앱 재시작 뒤 기존 백업을 다시 발견할 수 없다.
- [x] 이번 태스크는 inward contract만 변경하고 실제 directory scan은 후속 태스크로 넘긴다.

## 3. Scope
### Included
- [x] cursor와 limit을 받는 `BackupCatalogPort`와 page/record/error 계약을 정의한다.
- [x] 최대 50개 page, newest-first, legacy timestamp ordering을 검증하는 조회 유스케이스를 구현한다.
- [x] invalid input, over-limit, corrupted ordering과 storage failure를 stable error로 매핑한다.
### Excluded
- [x] durable filesystem adapter와 Tauri command는 구현하지 않는다.
- [x] Backup 화면 목록/선택 UI는 변경하지 않는다.
- [x] restore 실행 상태머신은 변경하지 않는다.

## 4. Functional Units
### Functional Unit 1. Catalog port contract
- [ ] 입력은 validated workspace, optional opaque cursor와 bounded limit이다.
- [ ] 출력은 package identity, manifest와 next cursor를 가진 immutable page다.
- [ ] storage unavailable, invalid cursor/limit과 corrupted catalog를 구분한다.

### Functional Unit 2. List backup catalog usecase
- [ ] 명시적 input DTO를 domain workspace identity로 검증한다.
- [ ] 출력은 restore 선택에 필요한 package identity와 safe manifest summary만 제공한다.
- [ ] 0 또는 51 이상 limit, 빈/과도한 cursor를 port 호출 전에 거부한다.

### Functional Unit 3. Ordering and boundary validation
- [ ] created timestamp 내림차순이고 timestamp 없는 legacy package는 뒤에 위치해야 한다.
- [ ] port가 limit보다 많은 record를 반환하거나 ordering을 위반하면 corrupted result로 실패한다.
- [ ] checksum, package path와 원본 파일명은 usecase output과 Product Log에 포함하지 않는다.

## 5. Architecture Notes
- [x] Port는 `cabinet-ports`, orchestration은 `cabinet-usecases`에 둔다.
- [x] UseCase는 domain과 port만 의존하고 filesystem/API/UI 타입을 import하지 않는다.
- [x] 실제 directory/manifest I/O는 다음 태스크의 adapter에서만 수행한다.
- [x] 전역 상태, 환경 조회와 숨겨진 I/O를 추가하지 않는다.

## 6. Configuration Rules
- [x] page hard maximum은 usecase policy 상수 50으로 제한한다.
- [x] 외부 config/environment를 추가하거나 런타임 중간에 읽지 않는다.
- [x] 향후 기본 catalog page size는 composition root의 immutable policy로 전달할 수 있게 input limit을 명시한다.

## 7. Logging Requirements
- [x] 이번 read-only contract에는 Product Log를 추가하지 않는다.
- [x] Field Debug Log를 추가하지 않는다.
- [x] Development Log로 테스트 결과를 대체하지 않는다.

## 8. State Machine Requirements
- [x] 단일 read query이므로 상태머신을 추가하지 않는다.
- [x] UI query state와 backup create/restore operation state를 이 계약에 혼합하지 않는다.

## 9. TDD Plan
- [x] module/export가 없는 상태에서 catalog 유스케이스 테스트가 실패함을 확인한다.
- [x] 정상 page, pagination, legacy ordering 테스트를 작성한다.
- [x] invalid limit/cursor, overflow page, bad ordering과 port failure 테스트를 작성한다.
- [x] 최소 port와 usecase 구현 후 focused test와 포맷 검증을 실행했다.

## 10. Implementation Checklist
- [x] 실패 테스트를 먼저 작성한다.
- [x] port record/page/error를 구현한다.
- [x] usecase input/output/error와 execute를 구현한다.
- [x] crate module export와 dependency direction을 검증한다.
- [x] 포맷 및 focused 관련 테스트를 실행한다.

## 11. Validation Checklist
- [ ] usecase가 명시적 input/output을 가진다.
- [ ] limit 50을 초과하는 요청과 응답을 fail-closed 처리한다.
- [ ] newest-first와 legacy-last가 결정적이다.
- [ ] fake port로 모든 외부 의존성을 대체한다.
- [ ] filesystem/network/environment 접근이 없다.
- [ ] path/checksum/content가 output에 노출되지 않는다.

## 12. Completion Report
- [x] RED는 `cabinet_ports::backup_catalog`와 `cabinet_usecases::backup_catalog` export 부재로 실패했다.
- [x] Port page/record/error, bounded list usecase와 safe manifest summary 재사용을 구현했다.
- [x] `cargo test -p cabinet-usecases --test backup_catalog_tests` 4건과 대상 `rustfmt --check`가 통과했다.
- [x] 전체 Ports/UseCases 회귀는 병렬 실행 중이며 종료 결과를 후속 기록에 반영한다.
- [x] durable directory scan, restart와 Tauri/UI 연결은 아직 남아 있다.

## 13. Next Task Decision Hook
- [x] Phase 7 catalog 목표는 inward 계약만 완료되어 전체로는 미달이다.
- [x] durable package directory adapter와 restart contract를 다음 2~3개 기능 단위로 정의한다.
- [x] `task040.md`를 생성한 뒤 즉시 실행한다.

## 14. Stop Conditions
- [ ] package identity/cursor 공개 계약에 사용자 결정이 필요하다.
- [ ] 기존 manifest schema가 bounded catalog에 필요한 생성 시각을 안전하게 제공하지 못한다.
- [ ] 현재 crate dependency가 Clean Architecture를 위반해야만 구현 가능하다.
