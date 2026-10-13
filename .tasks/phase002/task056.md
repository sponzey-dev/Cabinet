# Task 056. 기존 current 문서 Graph projection 시작 백필

## 1. Task Purpose

- [x] 실제 사용자 profile에서 current 문서 수보다 Graph projection 수가 적은 원인을 복구한다.
- [x] `GRF-001`, `GRF-003`, `OPS-001`의 기존 데이터 upgrade 요구를 충족한다.
- [x] 앱 재시작 후 기존 문서가 global graph와 홈 지식 지도에 포함되어야 한다.

## 2. Current Context

- [x] 사용자 profile에는 current pointer 7개와 Graph projection 1개가 있다.
- [x] Task 055로 홈 UI는 authoritative global graph를 표시하지만 projection 누락까지 만들지는 않는다.
- [x] 신규 문서 변경은 projection work를 enqueue하지만, projection 도입 전 문서의 bounded startup reconcile이 없다.
- [x] 기존 freshness와 reindex 유스케이스를 재사용할 수 있다.

## 3. Scope

### Included

- [x] current catalog를 bounded하게 순회하는 projection reconcile 유스케이스를 추가한다.
- [x] Ready 문서는 건너뛰고 Stale/Failed 문서만 기존 reindex 상태 전이로 enqueue/reset한다.
- [x] macOS bootstrap에서 reconcile과 projection worker를 실행하고 실제 profile restart를 검증한다.

### Excluded

- [x] 문서 본문 또는 version history를 다시 쓰지 않는다.
- [x] 서버/SaaS/멀티 사용자 범위를 추가하지 않는다.
- [x] global graph query에서 전체 version history를 스캔하지 않는다.

## 4. Functional Units

### Functional Unit 1. Reconcile usecase

- [x] 입력은 workspace와 document limit, 출력은 문서/ready/enqueued/reset/active count다.
- [x] catalog, pointer, projection work repository port만 사용한다.
- [x] invalid limit, catalog/pointer/repository 손상을 stable error로 반환한다.

### Functional Unit 2. Startup adapter

- [x] composition root에서 환경 재조회 없이 runtime method를 명시적으로 호출한다.
- [x] reconcile 성공 후 bounded worker batch를 실행한다.
- [x] worker repository 실패는 startup stable error로 처리한다.

### Functional Unit 3. Durable verification

- [x] projection 없는 current 문서가 restart 후 Graph에 나타난다.
- [x] 이미 Ready인 문서는 두 번째 reconcile에서 no-op이다.
- [x] 실제 profile에서 모든 current 문서의 projection 생성과 safe title 표시를 확인한다.

## 5. Architecture Notes

- [x] UseCase는 domain과 ports만 의존한다.
- [x] filesystem은 local current catalog와 projection repository adapter에만 존재한다.
- [x] Tauri setup은 composition과 실행 순서만 담당한다.
- [x] UI/domain에 platform path를 누출하지 않는다.

## 6. Configuration Rules

- [x] 새 외부 설정을 추가하지 않는다.
- [x] document limit과 worker batch는 bootstrap의 검증된 상수로 전달한다.
- [x] 런타임 환경 재조회와 설정 변경을 추가하지 않는다.

## 7. Logging Requirements

- [x] 문서 제목, 본문, ID, 경로를 로그로 남기지 않는다.
- [x] startup failure는 stable Product error code로만 처리한다.
- [x] Field Debug/Development 로그를 프로덕션 경로에 추가하지 않는다.

## 8. State Machine Requirements

- [x] 개별 projection은 기존 Pending/Indexing/Ready/RetryScheduled/Failed 상태를 사용한다.
- [x] reconcile은 Ready를 reset하지 않고 Stale/Failed만 reindex transition으로 보낸다.
- [x] 재실행 idempotency를 테스트한다.

## 9. TDD Plan

- [x] projection 없는 current 문서 2개 fixture의 failing runtime test를 먼저 작성한다.
- [x] reconcile usecase 단위 실패/성공/idempotency 테스트를 작성한다.
- [x] 최소 usecase와 runtime adapter를 구현한다.
- [x] Rust focused regression과 packaged restart를 검증한다.

## 10. Implementation Checklist

- [x] `reconcile_current_projections` usecase와 tests를 추가한다.
- [x] DesktopProjectionRuntime response와 method를 추가한다.
- [x] Tauri setup에 bounded reconcile/worker 순서를 연결한다.
- [x] 실제 profile에서 재시작 전후 projection 수와 홈 화면을 확인한다.

## 11. Validation Checklist

- [x] current 문서가 누락 없이 global graph에 포함된다.
- [x] Ready projection은 불필요하게 다시 처리되지 않는다.
- [x] 내부 ID/경로/본문이 UI와 로그에 노출되지 않는다.
- [x] p95 300ms query 목표가 유지된다.
- [x] 모든 관련 테스트와 package smoke가 통과한다.

## 12. Completion Report

- [x] `reconcile_current_projections.rs`와 단위 테스트, `DesktopProjectionRuntime::reconcile_current`, Tauri bootstrap 순서 및 global graph runtime test를 추가했다.
- [x] 단위 테스트 3/3, startup runtime 통합 테스트 1/1, desktop binary check, package smoke, debug app bundle, `git diff --check`가 통과했다.
- [x] 실제 profile의 Graph projection이 재시작 후 1개에서 7개로 증가했고 네이티브 screenshot에서 홈은 `7개 항목 · 0개 연결`과 실제 첫 줄 제목을 표시했다.
- [x] 현재 데이터에는 문서 간 링크가 없어 0개 연결이 정상이다. 새 task가 필요한 잔여 결함은 발견되지 않았다.

## 13. Next Task Decision Hook

- [x] 홈 지식 지도가 current 문서와 실제 관계를 반영하므로 plan을 complete로 되돌린다.
- [x] 일부 문서 실패가 없음을 확인했으므로 추가 task를 생성하지 않는다.

## 14. Stop Conditions

- [ ] 손상된 version/pointer로 자동 복구가 데이터를 변경할 위험이 있다.
- [ ] current catalog가 안전하게 열거할 수 없다.
- [ ] 테스트 또는 실제 profile 검증이 불가능하다.
