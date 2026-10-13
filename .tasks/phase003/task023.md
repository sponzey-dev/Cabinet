# Task 023. Canvas catalog와 초기 선택 계약

## 1. Task Purpose
- [x] hard-coded `default-canvas`를 제거하기 전에 bounded Canvas catalog와 초기 Canvas 선택 규칙을 application boundary로 정의한다.
- [x] `.tasks/plan.md`의 `CANVAS-001`~`CANVAS-003`과 Phase 5 첫 Required Changes에 기여한다.
- [x] 완료 후 UI가 filesystem을 탐색하지 않고 catalog/selection 유스케이스 결과로 진입 Canvas를 결정할 수 있어야 한다.

## 2. Current Context
- [x] Canvas aggregate mutation, revision, archive와 restart persistence는 이미 구현되어 있다.
- [x] durable repository에는 내부 startup 복구용 전체 current record 탐색이 있으나 사용자-facing bounded workspace catalog 계약은 없다.
- [x] desktop entry의 Home/sidebar/Document/Assets 경로가 `default-canvas`를 직접 route identity로 사용한다.
- [x] 이번 태스크는 외부 저장 adapter와 UI 연결 전의 안쪽 계약만 다룬다.

## 3. Scope
### Included
- [x] workspace별 bounded Canvas summary catalog port를 정의한다.
- [x] 마지막 선택 identity를 읽는 selection port를 정의한다.
- [x] active last selection, archived/missing fallback, empty workspace를 해석하는 유스케이스를 구현한다.
### Excluded
- [x] filesystem adapter와 Tauri command는 후속 태스크로 넘긴다.
- [x] React Canvas picker와 route 변경은 후속 태스크로 넘긴다.
- [x] Canvas mutation aggregate/schema는 변경하지 않는다.

## 4. Functional Units
### Functional Unit 1
- [x] 입력은 workspace, include archived와 bounded limit이며 출력은 safe title, lifecycle, revision을 가진 summary 목록이다.
- [x] limit 0, 초과 결과와 손상 catalog를 안정적인 오류로 거부한다.
- [x] 내부 경로와 저장 파일 identity를 출력하지 않는다.
### Functional Unit 2
- [x] 입력은 workspace와 catalog이며 마지막 선택이 active이면 해당 Canvas를 반환한다.
- [x] 마지막 선택이 missing/archived이면 첫 active Canvas로 fallback한다.
- [x] active Canvas가 없으면 explicit empty 결과를 반환한다.

## 5. Architecture Notes
- [x] 변경 계층은 port와 usecase이며 domain aggregate와 adapter/UI는 변경하지 않는다.
- [x] Usecase -> CanvasCatalogPort/LastCanvasSelectionPort 방향만 허용한다.
- [x] filesystem, 환경 값, UI route 타입을 입력/출력에 넣지 않는다.
- [x] summary mapper는 adapter 책임으로 남긴다.

## 6. Configuration Rules
- [x] 새 외부 설정이 없다.
- [x] catalog limit은 호출자가 명시적으로 전달하는 immutable policy input이다.

## 7. Logging Requirements
### Product Log
- [x] query-only 태스크이므로 Product Log를 추가하지 않는다.
### Field Debug Log
- [x] Field Debug Log를 추가하지 않는다.
### Development Log
- [x] 테스트 출력 외 Development Log를 추가하지 않는다.

## 8. State Machine Requirements
- [x] 단일 동기 query/selection 결정이므로 별도 상태머신은 필요하지 않다.
- [x] UI의 Loading/Ready/Empty/Failed 상태는 adapter 연결 후 별도 controller 상태머신으로 구현한다.

## 9. TDD Plan
- [x] invalid limit, bounded result와 port failure 테스트를 먼저 작성한다.
- [x] active last, missing last, archived last, no active Canvas 테스트를 먼저 작성한다.
- [x] fake ports로 외부 의존성을 대체한다.
- [x] 최소 port/usecase 구현 후 관련 crate tests를 실행한다.

## 10. Implementation Checklist
- [x] 실패 테스트를 확인한다.
- [x] Canvas catalog/selection port를 추가하고 public module로 노출한다.
- [x] 초기 Canvas 선택 유스케이스와 stable error code를 구현한다.
- [x] 중복 validation과 이름을 정리한다.
- [x] 관련 tests와 `git diff --check`를 실행한다.

## 11. Validation Checklist
- [x] 기능 요구사항이 충족되었다.
- [x] 도메인 계층은 외부 프레임워크에 의존하지 않는다.
- [x] 유스케이스는 명시적 입력/출력을 가진다.
- [x] 외부 I/O는 port 뒤에 있다.
- [x] 테스트 double로 모든 외부 의존성을 대체한다.
- [x] 환경 재조회, 전역 상태와 민감 로그가 없다.

## 12. Completion Report
- [x] `canvas_catalog` port에 bounded summary와 last-selection 읽기 계약을 추가했다.
- [x] `ResolveInitialCanvasUsecase`가 last-used, fallback, empty를 archived 상태와 분리해 반환한다.
- [x] 테스트 결과: canvas catalog 4/4, ports lib 1/1, usecases lib 1/1, restore rebuild 2/2, `git diff --check` 통과.
- [x] 전체 ports/usecases test binary 실행은 시스템의 동시 Cargo 부하로 장시간 지속되어 중단했으며, 변경 직접 범위와 crate lib 회귀를 별도 명령으로 모두 검증했다.
- [x] 후속 제약: durable adapter는 workspace 경계를 지키고 symlink/손상 entry를 fail-closed 처리하며 raw 경로를 출력하지 않아야 한다.

## 13. Next Task Decision Hook
- [x] 완료 후 durable catalog/last-selection adapter를 다음 우선순위로 평가했다.
- [x] 전체 Phase 5가 완료되지 않아 task024를 실제 결과 기준으로 생성한다.

## 14. Stop Conditions
- [ ] `.tasks/plan.md` 최종 목표에 도달했다.
- [ ] Canvas catalog pagination 또는 archive 포함 정책에 사용자 결정이 필수다.
- [ ] 기존 Canvas aggregate와 안전하게 분리할 수 없는 schema 충돌이 발견된다.
