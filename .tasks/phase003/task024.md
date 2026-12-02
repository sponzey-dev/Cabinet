# Task 024. Durable Canvas catalog와 마지막 선택 adapter

## 1. Task Purpose
- [x] task023의 Canvas catalog/selection port를 local durable adapter로 구현한다.
- [x] `.tasks/plan.md`의 `CANVAS-001`~`CANVAS-004`와 restart persistence 기반을 제공한다.
- [x] 완료 후 native runtime이 workspace별 Canvas 목록과 마지막 선택을 재시작 뒤에도 동일하게 읽을 수 있어야 한다.

## 2. Current Context
- [x] task023에서 bounded catalog와 initial selection 유스케이스가 port 뒤에 정의되었다.
- [x] DurableCanvasRepository는 startup 복구용 전체 catalog 탐색만 제공한다.
- [x] 마지막 Canvas 선택을 저장하는 durable adapter는 아직 없다.
- [x] adapter는 app-data root만 생성자에서 받고 환경 값을 조회하지 않는다.

## 3. Scope
### Included
- [x] DurableCanvasRepository가 workspace별 bounded CanvasCatalogPort를 구현한다.
- [x] archived filter와 safe summary mapping을 구현한다.
- [x] 마지막 Canvas 선택의 원자적 save/load와 손상 검증 adapter를 구현한다.
### Excluded
- [x] Tauri DTO/command와 React picker는 후속 태스크로 넘긴다.
- [x] 여러 Canvas 동시 탭과 정렬 preference는 구현하지 않는다.
- [x] Canvas aggregate 저장 schema를 변경하지 않는다.

## 4. Functional Units
### Functional Unit 1
- [x] 특정 workspace만 탐색하고 limit 이내 summary를 반환한다.
- [x] archived 제외 요청은 저장 record를 삭제하지 않고 query에서만 필터링한다.
- [x] symlink, 잘못된 directory identity와 limit 초과를 stable port error로 거부한다.
### Functional Unit 2
- [x] `save_last_canvas_id`는 validated workspace/canvas identity만 원자적으로 저장한다.
- [x] `load_last_canvas_id`는 missing을 None으로, 손상 schema/checksum을 CorruptedSelection으로 반환한다.
- [x] 저장 경로와 파일 내용은 일반 로그/UI에 노출하지 않는다.

## 5. Architecture Notes
- [x] 변경 계층은 adapter와 port write 계약이며 usecase/domain/UI는 오염시키지 않는다.
- [x] filesystem I/O는 adapter 내부에만 존재한다.
- [x] DurableCanvasRepository의 기존 aggregate repository 책임과 query mapping을 분리된 trait impl로 유지한다.

## 6. Configuration Rules
- [x] app-data root는 composition root에서 생성자로 한 번 전달된다.
- [x] 환경 변수, 외부 설정 파일과 runtime mutation을 추가하지 않는다.

## 7. Logging Requirements
### Product Log
- [x] preference read/write에 Product Log를 추가하지 않는다.
### Field Debug Log
- [x] Field Debug Log를 추가하지 않는다.
### Development Log
- [x] 경로와 identity를 출력하는 임시 로그를 추가하지 않는다.

## 8. State Machine Requirements
- [x] 단일 atomic preference write/read이므로 별도 상태머신은 필요하지 않다.
- [x] UI selection 상태는 후속 controller 태스크에서 관리한다.

## 9. TDD Plan
- [x] workspace isolation, bounded result와 archived filter 테스트를 먼저 작성한다.
- [x] selection missing/save/restart/corruption 테스트를 먼저 작성한다.
- [x] 최소 adapter 구현 후 기존 durable Canvas repository 회귀를 실행한다.

## 10. Implementation Checklist
- [x] 실패 테스트를 확인한다.
- [x] port에 selection save 계약을 추가한다.
- [x] durable catalog trait impl을 작성한다.
- [x] durable last-selection adapter를 작성한다.
- [x] adapter tests와 `git diff --check`를 실행한다.

## 11. Validation Checklist
- [x] filesystem 접근은 adapter에만 존재한다.
- [x] workspace 경계와 bounded limit을 지킨다.
- [x] archived filter가 원본 record를 변경하지 않는다.
- [x] 재시작 읽기와 corruption fail-closed가 통과한다.
- [x] raw 경로, 내부 파일명과 identity가 사용자-facing 출력에 없다.

## 12. Completion Report
- [x] DurableCanvasRepository에 workspace-scoped CanvasCatalogPort를 구현했다.
- [x] `DurableLastCanvasSelection`을 별도 preference adapter로 추가하고 schema/checksum/atomic write를 적용했다.
- [x] 테스트 결과: durable Canvas repository/selection 8/8, canvas catalog usecase 4/4, adapters lib 1/1, `git diff --check` 통과.
- [x] native runtime은 catalog limit과 includeArchived를 명시적 request로 받고 selection identity를 visible field로 노출하지 않는 DTO mapper를 사용해야 한다.

## 13. Next Task Decision Hook
- [x] 완료 후 Tauri catalog/selection runtime과 transport를 다음 태스크로 선정했다.
- [x] Phase 5가 미완료이므로 task025를 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] 기존 Canvas 저장 schema 변경 없이는 catalog를 안전하게 구현할 수 없다.
- [ ] preference 저장 위치에 사용자 결정이 필요하다.
- [ ] 테스트 환경에서 atomic file adapter를 검증할 수 없다.
