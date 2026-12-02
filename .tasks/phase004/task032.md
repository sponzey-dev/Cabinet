# Task 032. Backup 안전 상태 요약 presenter와 화면 연결

## 1. Task Purpose

- [x] 이 태스크의 목적은 Backup and Restore 화면에 Penpot 20260721 기준의 안전 상태 요약을 추가하는 것이다.
- [x] 이 태스크는 `.tasks/plan.md`의 Phase 9 `Backup and Restore / Guided Safety` 중 safety status panel, 마지막 백업 시각, 문서/첨부/캔버스 count 표시 목표에 기여한다.
- [x] 완료 후 사용자는 백업 목록이 있을 때 자신의 지식 공간이 안전한지, 마지막 백업이 언제인지, 어떤 데이터가 포함되는지 internal id/path 없이 확인할 수 있다.

## 2. Current Context

- [x] `react_backup_recovery.ts`는 작업 상태 band와 catalog/manifest table을 렌더링한다.
- [x] `backup_manifest_presenter.ts`는 manifest label, count, created-at, restore preflight presenter를 제공한다.
- [x] 현재 UI에는 catalog records 기준의 안전 상태 요약 presenter가 없다.
- [x] Backup UI가 안전 상태를 직접 계산하면 route component에 표시 규칙이 흩어질 수 있다.

## 3. Scope

### Included

- [x] Backup catalog records에서 안전 상태 요약을 만드는 pure presenter를 추가한다.
- [x] Backup surface에 `내 지식 공간이 안전합니다` 또는 `아직 백업이 없습니다` 상태 패널을 표시한다.
- [x] 마지막 백업 시각과 문서/첨부/캔버스 중심 요약이 internal package id/path 없이 표시되는 테스트를 추가한다.

### Excluded

- [x] Backup 생성/복원 command flow는 변경하지 않는다.
- [x] Backup catalog 정렬 usecase는 변경하지 않는다.
- [x] 백업 저장 위치 선택 UI는 추가하지 않는다.

## 4. Functional Units

### Functional Unit 1

- [x] 구현할 기능: backup safety summary presenter를 추가한다.
- [x] 입력: catalog manifests, date formatter.
- [x] 출력: status label, detail label, content summary label.
- [x] 성공 조건: record가 있으면 가장 최근 백업 기준으로 안전 상태와 포함 내용 요약을 반환한다.
- [x] 실패 조건: package id, raw epoch, path, unknown data class가 사용자 문구에 노출된다.

### Functional Unit 2

- [x] 구현할 기능: Backup surface에 safety status panel을 연결한다.
- [x] 입력: `DesktopBackupRecoverySnapshot.catalogRecords`.
- [x] 출력: `.backup-safety-panel` markup.
- [x] 성공 조건: catalog가 있으면 안전 상태/마지막 백업/내용 요약이 보이고, 없으면 새 백업 유도 문구가 보인다.
- [x] 실패 조건: 상태 band만 있고 안전 상태 패널이 없다.

## 5. Architecture Notes

- [x] 변경 계층은 presenter와 React presentation layer에 한정한다.
- [x] Backup route component는 count/label 규칙을 직접 소유하지 않고 presenter 결과만 렌더링한다.
- [x] 외부 I/O, filesystem, Tauri command, backup path 접근은 없다.
- [x] 내부 package id는 selection key/callback payload로만 쓰고 visible text에 노출하지 않는다.

## 6. Configuration Rules

- [x] 새 환경 값과 설정 파일을 추가하지 않는다.
- [x] 날짜 formatter는 기존 명시적 formatter 객체를 사용한다.
- [x] 백업 저장 위치 문구는 runtime path를 읽지 않고 사용자 친화 고정 문구로 표현한다.

## 7. Logging Requirements

### Product Log

- [x] Product Log는 추가하지 않는다.

### Field Debug Log

- [x] Field Debug Log는 추가하지 않는다.

### Development Log

- [x] Development Log는 추가하지 않는다.

## 8. State Machine Requirements

- [x] 새 상태머신은 필요하지 않다.
- [x] backup/restore state machine에는 영향을 주지 않는다.

## 9. TDD Plan

- [x] presenter가 safe/empty 상태와 count/date label을 반환하는 단위 테스트를 먼저 작성한다.
- [x] Backup surface가 safety panel을 렌더링하고 package id/raw epoch/path를 노출하지 않는 render test를 작성한다.
- [x] 테스트를 통과하는 최소 구현을 작성한다.

## 10. Implementation Checklist

- [x] 테스트 파일을 먼저 수정한다.
- [x] 실패하는 테스트를 확인한다.
- [x] `backup_manifest_presenter.ts`에 safety summary presenter를 추가한다.
- [x] `react_backup_recovery.ts`에 safety panel을 연결한다.
- [x] 관련 테스트를 실행한다.

## 11. Validation Checklist

- [x] 기능 요구사항이 충족되었다.
- [x] 테스트가 모두 통과한다.
- [x] 실패 테스트가 먼저 작성되었다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.
- [x] 유스케이스가 명시적 입력과 출력을 가진다.
- [x] 외부 환경 값이 런타임 중간에 재조회되지 않는다.
- [x] 외부 환경 값이 전역 상수처럼 사용되지 않는다.
- [x] 로그 정책과 충돌하는 새 로그가 없다.
- [x] 개발용 로그가 프로덕션 기본 동작에 포함되지 않는다.
- [x] 복잡한 흐름을 flag 조합으로 만들지 않았다.
- [x] presenter 추가와 UI 연결 범위로 변경을 제한했다.

## 12. Completion Report

- [x] 수행한 변경 사항: Backup catalog 기반 안전 상태 요약 presenter를 추가하고 Backup 화면에 연결했다.
- [x] 생성하거나 수정한 파일: `.tasks/task032.md`, `apps/desktop/tests/backup_manifest_presenter_tests.ts`, `apps/desktop/tests/desktop_backup_recovery_surface_tests.ts`, `apps/desktop/src/backup_manifest_presenter.ts`, `apps/desktop/src/react_backup_recovery.ts`.
- [x] 실행한 테스트 명령과 결과: `node --test --experimental-strip-types apps/desktop/tests/backup_manifest_presenter_tests.ts apps/desktop/tests/desktop_backup_recovery_surface_tests.ts` 통과.
- [x] 검증한 항목: safe/empty safety label, last backup label, 문서/첨부/캔버스 포함 요약, package id/raw epoch/path 비노출.
- [x] 남은 위험 요소: 실제 packaged app visual screenshot에서 Penpot 20260721 배치와 spacing을 추가 확인해야 한다.
- [x] 후속 태스크에서 이어받아야 할 내용: shared interaction/accessibility와 final visual gate가 남아 있다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 아직 도달하지 않았다.
- [x] 남은 목표는 shared interaction/accessibility, responsive behavior, visual fidelity gate다.
- [x] 다음 우선순위는 route별 user-facing exposure audit를 공통화하는 것이다.
- [x] 다음 태스크는 기능 2~3개 단위를 넘지 않도록 제한한다.
- [x] 다음 태스크는 테스트와 검증을 포함한다.
- [x] 다음 태스크가 `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.

## 14. Stop Conditions

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
