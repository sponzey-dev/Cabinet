# Task 027. 보관 Canvas 열기와 catalog 동기화

## 1. Task Purpose
- [x] `CANVAS-003`~`CANVAS-005`에 따라 보관 Canvas를 목록에서 열어 읽기 전용으로 확인한다.
- [x] active last-used 정책과 archived view 정책을 분리한다.
- [x] 이름 변경과 보관 결과가 picker에 즉시 반영되게 한다.

## 2. Current Context
- [x] task026은 active Canvas catalog 선택과 UUID 생성을 제품 UI에 연결했다.
- [x] selection usecase는 archived identity를 durable last-used로 저장하지 않는다.
- [x] picker는 archived entry를 표시하지만 현재 disabled라 열 수 없다.
- [x] rename/archive mutation 뒤 catalog를 다시 읽지 않아 제목/lifecycle이 오래될 수 있다.

## 3. Scope
### Included
- [x] archived picker 선택은 durable selection write 없이 exact read-only route를 연다.
- [x] 현재 route identity를 picker value로 사용해 active/archived 표시를 정확히 한다.
- [x] create/rename/archive 이후 bounded catalog를 재조회한다.
### Excluded
- [x] archived Canvas 복원 command는 추가하지 않는다.
- [x] 여러 Canvas 탭과 삭제 기능은 추가하지 않는다.
- [x] 일반 geometry mutation마다 catalog를 재조회하지 않는다.

## 4. Functional Units
### Functional Unit 1
- [x] archived option은 visible title과 `보관됨` 상태를 표시하고 선택 가능해야 한다.
- [x] archived 선택은 `select_desktop_canvas`를 호출하지 않고 exact route/load만 수행한다.
- [x] loaded archived Canvas는 기존 mutation control을 모두 disabled로 유지한다.
### Functional Unit 2
- [x] Canvas title/lifecycle/identity signature가 바뀐 경우에만 catalog refresh를 시작한다.
- [x] refresh의 stale generation은 현재 catalog를 덮지 않는다.
- [x] refresh 후 picker title/lifecycle이 durable current와 일치한다.
### Functional Unit 3
- [x] 같은 세션의 마지막 displayed archived Canvas는 메뉴 왕복 시 다시 열린다.
- [x] 프로세스 재시작 후 archived-only catalog는 empty/create와 archived picker를 함께 표시한다.
- [x] smoke recovery는 동적 Canvas identity를 사용한다.

## 5. Architecture Notes
- [x] archived read는 route/query이고 durable active selection command가 아니다.
- [x] archive rule은 native usecase에 유지하며 UI에서 저장 우회를 만들지 않는다.
- [x] catalog refresh는 current DTO signature를 관찰하되 filesystem을 직접 읽지 않는다.

## 6. Configuration Rules
- [x] 기존 bootstrap catalog client와 limit을 재사용한다.
- [x] 외부 설정과 runtime mutation을 추가하지 않는다.

## 7. Logging Requirements
- [x] Product/Field Debug/Development 로그를 추가하지 않는다.
- [x] title과 identity를 로그에 기록하지 않는다.

## 8. State Machine Requirements
- [x] archived open은 route state와 Canvas `Loading -> Ready`를 사용한다.
- [x] catalog refresh는 기존 `Loading -> Ready|Empty|Failed`를 재사용한다.
- [x] 새 boolean 상태를 추가하지 않는다.

## 9. TDD Plan
- [x] archived picker callback/render 테스트를 먼저 작성한다.
- [x] entry archived route/no-selection-write contract를 먼저 작성한다.
- [x] title/lifecycle signature refresh contract를 먼저 작성한다.
- [x] focused와 packaged smoke contract를 실행한다.

## 10. Implementation Checklist
- [x] 실패 테스트를 확인한다.
- [x] displayed identity와 archived route branch를 구현한다.
- [x] mutation signature refresh effect를 구현한다.
- [x] smoke의 동적 identity 복구 경로를 검증한다.
- [x] tests와 `git diff --check`를 실행한다.

## 11. Validation Checklist
- [x] archived selection이 last-selection file을 변경하지 않는다.
- [x] archived Canvas가 읽기 전용으로 열린다.
- [x] rename/archive 뒤 picker가 오래된 label/state를 표시하지 않는다.
- [x] 내부 identity가 visible text에 없다.
- [x] geometry mutation은 catalog query 폭증을 만들지 않는다.

## 12. Completion Report
- [x] archived catalog 항목은 durable active selection을 기록하지 않고 exact Canvas route로 열린다.
- [x] route의 `canvasId`를 picker 표시값으로 사용하고, 같은 세션에서 마지막 archived Canvas를 다시 열 수 있게 했다.
- [x] Canvas identity/title/lifecycle signature가 durable catalog와 달라질 때만 catalog를 갱신한다. geometry revision은 갱신 조건에서 제외했다.
- [x] packaged smoke의 Canvas fixture는 고정 identity 대신 격리 workspace의 실제 Canvas를 발견한다.
- [x] 수정 파일: `desktop_entry.ts`, `react_exploration_surfaces.ts`, `desktop_canvas_controller.ts`, `packaged_ui_smoke_contract.rs`와 관련 TypeScript/Rust 테스트.
- [x] focused Node 테스트 85건, desktop asset build, native Canvas catalog/smoke contract 테스트가 모두 통과했다.
- [x] 실제 패키지 initial smoke가 sample 200, p95 25ms, error 0, action 118, durable readback 43, viewport artifact 40으로 통과했다.
- [x] 같은 프로필의 restart smoke가 attachment durable readback과 error 0으로 통과했다.
- [x] 남은 위험: 현재 Canvas 미니맵은 실제 node/viewport bounds와 무관한 장식이라 `CANVAS-021`을 충족하지 않는다.

## 13. Next Task Decision Hook
- [x] 완료 후 Canvas create/rename/archive packaged restart journey와 actual minimap 요구를 평가한다.
- [x] Phase 5가 미완료이며 실제 bounds 기반 minimap을 task028의 최우선 범위로 결정했다.

## 14. Stop Conditions
- [ ] archived read가 domain lifecycle 정책을 우회해 mutation을 허용한다.
- [ ] catalog refresh가 모든 geometry mutation마다 실행된다.
- [ ] package smoke가 동적 identity를 안전하게 발견하지 못한다.
