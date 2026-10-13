# Task 026. Canvas catalog controller와 제품 UI 연결

## 1. Task Purpose
- [x] `CANVAS-001`~`CANVAS-003`에 따라 모든 메뉴의 hard-coded `default-canvas` 이동을 제거한다.
- [x] Canvas 진입 시 last-used 선택 또는 명확한 empty/create 상태를 제공한다.
- [x] Canvas 제목 기반 picker와 durable 선택을 실제 React route에 연결한다.

## 2. Current Context
- [x] task025에서 bounded catalog query와 active selection 저장 native/TS 경계를 완성했다.
- [x] 현재 `desktop_entry.ts` 다섯 위치가 `default-canvas`를 route identity로 사용한다.
- [x] 현재 Canvas route는 identity를 필수로 요구해 Canvas가 없는 정상 empty 상태를 표현하지 못한다.
- [x] create는 고정 route identity를 사용하므로 새 Canvas마다 독립 identity를 만드는 흐름이 필요하다.

## 3. Scope
### Included
- [x] Canvas route의 optional identity와 정확한 route-selection 검증을 구현한다.
- [x] `Idle/Loading/Ready/Empty/Selecting/Failed` catalog controller를 구현한다.
- [x] Canvas picker, retry, create와 선택 후 exact route/load를 React entry에 연결한다.
### Excluded
- [x] rename/archive 뒤 catalog refresh는 후속 태스크로 넘긴다.
- [x] archived-only 목록과 보관함 화면은 후속 태스크로 넘긴다.
- [x] Canvas card/edge/geometry 동작은 변경하지 않는다.

## 4. Functional Units
### Functional Unit 1
- [x] Canvas menu intent는 identity 없이 route에 진입할 수 있다.
- [x] identity가 있으면 route와 selection의 identity가 정확히 일치해야 한다.
- [x] `default-canvas` 문자열이 제품 source에서 제거되어야 한다.
### Functional Unit 2
- [x] controller query는 bounded input을 사용하고 늦은 generation을 거부한다.
- [x] catalog가 비면 Empty, last/fallback이 있으면 Ready가 된다.
- [x] select는 active entry만 허용하고 실패 시 안전한 error/retry 상태를 반환한다.
### Functional Unit 3
- [x] Canvas header select는 제목만 표시하고 exact identity callback을 전달한다.
- [x] Empty 상태는 UUID 기반 새 identity로 생성한 뒤 durable selection과 route를 갱신한다.
- [x] 선택 성공은 selection 저장을 확인한 뒤 해당 Canvas를 load한다.

## 5. Architecture Notes
- [x] React -> catalog controller -> typed client -> Tauri -> usecase 방향을 유지한다.
- [x] lifecycle/selection 규칙은 controller가 재구현하지 않고 typed response와 native usecase를 신뢰한다.
- [x] route는 UI context만 보유하며 path/checksum/content를 보유하지 않는다.
- [x] UUID source는 bootstrap에서 한 번 확보해 callback에 명시적으로 사용한다.

## 6. Configuration Rules
- [x] catalog limit은 bootstrap 상수 100 이하의 request value로 전달한다.
- [x] 환경 변수, 설정 파일과 runtime mutation을 추가하지 않는다.

## 7. Logging Requirements
### Product Log
- [x] local preference 선택에는 Product Log를 추가하지 않는다.
### Field Debug Log
- [x] Field Debug Log를 추가하지 않는다.
### Development Log
- [x] identity/DTO dump를 추가하지 않는다.

## 8. State Machine Requirements
- [x] `Idle -> Loading -> Ready|Empty|Failed`와 `Ready -> Selecting -> Ready|Failed`를 pure transition으로 표현한다.
- [x] generation과 pending identity가 일치하지 않는 응답을 무시한다.
- [x] boolean loading/error 조합을 만들지 않는다.

## 9. TDD Plan
- [x] controller 정상/empty/failure/stale/select 테스트를 먼저 작성한다.
- [x] optional route validation과 default identity 제거 contract test를 먼저 작성한다.
- [x] Canvas picker visible title/empty/retry callback render test를 먼저 작성한다.
- [x] 최소 구현 뒤 관련 Node tests를 실행한다.

## 10. Implementation Checklist
- [x] 실패 테스트를 확인한다.
- [x] catalog controller를 구현한다.
- [x] route와 navigation intent를 수정한다.
- [x] React Canvas surface와 desktop entry를 연결한다.
- [x] focused test와 `git diff --check`를 실행한다.

## 11. Validation Checklist
- [x] 제품 source에 `default-canvas`가 없다.
- [x] Canvas가 0개여도 오류 route나 가짜 Canvas가 표시되지 않는다.
- [x] picker visible text에 내부 identity가 없다.
- [x] 선택은 durable 성공 후 exact Canvas route/load로 이어진다.
- [x] stale query/select 결과가 현재 route를 덮지 않는다.

## 12. Completion Report
- [x] optional Canvas route, catalog controller/transport, picker/empty/retry/create와 UUID 생성 orchestration을 연결했다.
- [x] Canvas/route/entry/React/transport focused Node test 80개와 action inventory 11개가 통과했다.
- [x] native catalog/smoke contract 28개와 desktop asset builder가 통과했다.
- [x] package corruption fixture는 고정 Canvas identity 대신 격리 profile의 유일한 current pointer를 발견하도록 정리했다.

## 13. Next Task Decision Hook
- [x] 완료 후 rename/archive/create 뒤 catalog 동기화와 archived read-only catalog를 다음 우선순위로 선정했다.
- [x] Phase 5가 미완료이므로 task027을 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] optional Canvas route가 기존 route blocker 계약과 충돌한다.
- [ ] UUID source 없이 독립 Canvas identity를 안전하게 만들 수 없다.
- [ ] picker에서 identity를 visible text로 표시해야만 선택 가능한 구조가 발견된다.
