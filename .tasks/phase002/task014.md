# Task 014. 문서 첨부 drop-zone과 import 연결

## 1. Task Purpose

- [x] Task 013의 safe native drop event를 active document attachment workflow에 연결한다.
- [x] `.tasks/plan.md` Phase 2와 `ATT-002`의 picker/drop 동일 controller 목표에 기여한다.
- [x] 완료 후 사용자가 문서 첨부 탭에 파일을 놓으면 picker와 같은 revision-guarded import가 실행되어야 한다.

## 2. Current Context

- [x] native drop bridge는 path-free immutable selection과 drag state event를 제공한다.
- [x] `importDesktopDocumentAssets`는 내부에서 picker를 호출하므로 prepared selection을 받을 수 없다.
- [x] document panel에는 drag hover state와 drop 안내가 없다.
- [x] route/tab lifecycle에서 listener를 등록·해제하고 비활성 화면의 drop을 무시해야 한다.

## 3. Scope

### Included

- [x] import controller가 optional prepared selection을 받아 picker와 동일 loop를 실행한다.
- [x] document panel이 explicit Idle/Entered drop state와 accessible drop 안내를 표시한다.
- [x] desktop entry가 native listener lifecycle, active route/tab guard, drop import를 연결한다.

### Excluded

- [x] browser FileReader와 DOM drop path 처리 방식을 도입하지 않는다.
- [x] Assets route와 Canvas drop은 이 task에서 처리하지 않는다.
- [x] existing-asset chooser는 후속 task로 넘긴다.

## 4. Functional Units

### Functional Unit 1. Prepared selection import

- [x] 입력은 existing opaque `DesktopAssetImportSelection`이다.
- [x] selection이 주어지면 `selectFiles`를 호출하지 않는다.
- [x] current revision guard, operation ID, partial success, readback 규칙은 picker와 동일하다.
- [x] empty/cancelled selection은 mutation 없이 Idle로 돌아간다.

### Functional Unit 2. Route-safe drop presentation

- [x] Entered state는 document panel border와 "여기에 놓아 첨부" 안내를 표시한다.
- [x] Left/Dropped는 Idle로 복귀한다.
- [x] Document route와 attachments tab이 아니면 state/selection event를 무시한다.
- [x] unmount 시 native listeners를 모두 해제한다.

## 5. Architecture Notes

- [x] native adapter만 path를 다루고 controller는 opaque selection만 받는다.
- [x] picker/drop은 동일 controller, current-query port, import transport를 사용한다.
- [x] React는 drop presentation state만 렌더링하고 import 규칙을 구현하지 않는다.
- [x] listener는 desktop composition lifecycle에서 주입·정리한다.
- [x] domain/usecase는 Tauri event에 의존하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정과 환경 변수를 추가하지 않는다.
- [x] global Tauri listener는 bootstrap helper에서 최초 한 번 획득한다.
- [x] runtime 중 event name이나 정책을 변경하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] drag hover/drop click 로그를 추가하지 않고 import terminal usecase log를 유지한다.

### Field Debug Log

- [x] 기본 비활성을 유지하고 file name/path를 기록하지 않는다.

### Development Log

- [x] fake selection/listener tests로 검증하고 production log를 추가하지 않는다.

## 8. State Machine Requirements

- [x] drop presentation은 `Idle -> Entered -> Idle`이다.
- [x] import가 시작되면 existing `Selecting -> Importing -> terminal` state를 사용한다.
- [x] inactive route/tab event는 state transition을 만들지 않는다.
- [x] component unmount는 listener cleanup만 수행하고 import operation을 취소하지 않는다.

## 9. TDD Plan

- [x] prepared selection이 picker를 우회하고 동일 import/readback을 수행하는 controller test를 먼저 작성한다.
- [x] drag state reducer와 panel Entered/Idle render tests를 먼저 작성한다.
- [x] entry source/asset build contract로 subscription과 cleanup을 검증한다.
- [x] 최소 refactor와 wiring으로 통과시킨다.
- [x] controller/authoring/drop transport suites와 desktop build를 실행한다.

## 10. Implementation Checklist

- [x] failing tests를 추가하고 RED를 확인한다.
- [x] snapshot에 explicit drop presentation state를 추가한다.
- [x] prepared selection import path를 controller에 추가한다.
- [x] panel drop-zone presentation과 CSS를 구현한다.
- [x] entry listener lifecycle와 route/tab guards를 구현한다.
- [x] focused tests와 build를 실행한다.

## 11. Validation Checklist

- [x] dropped selection은 picker를 다시 열지 않는다.
- [x] picker와 drop이 같은 revision guard/import/readback을 사용한다.
- [x] inactive route/tab drop은 import하지 않는다.
- [x] Entered/Left/Drop UI가 명시적으로 전이한다.
- [x] cleanup이 listener를 해제하며 active import를 취소하지 않는다.
- [x] DOM/controller snapshot에 path/bytes가 없다.
- [x] 기존 picker/cancel/repair UI가 회귀하지 않는다.

## 12. Completion Report

- [x] `desktop_asset_controller.ts`에 prepared selection과 bounded drop state를 추가하고 `desktop_entry.ts`에서 safe Tauri event를 active Document/attachments 화면에만 연결했다.
- [x] RED 명령에서 3개 suite/4개 대상이 실패함을 확인한 뒤 GREEN focused 4/4, 관련 suite 50/50, `node scripts/build_desktop_assets.mjs` 성공을 확인했다.
- [x] listener cleanup, route/tab guard, path/bytes 비노출, picker 우회 및 durable readback 공유를 계약/렌더/controller 테스트로 검증했다.
- [x] workspace 기존 파일 선택기는 아직 문서 inspector 안에 연결되지 않았으며 다음 task의 최우선 범위로 남겼다.

## 13. Next Task Decision Hook

- [x] Phase 2 남은 목표를 확인했다.
- [x] 문서 첨부 기본 흐름 완성을 위해 existing asset chooser를 다음 우선순위로 선택했다.
- [x] 다음 task를 chooser open/load, select/link/readback, bounded UI의 3개 기능과 TDD/검증으로 제한한다.
- [x] AGENTS.md와 macOS local-only scope를 확인했다.

## 14. Stop Conditions

- [ ] safe selection을 existing import workflow에 전달할 수 없다.
- [ ] active route/tab을 안정적으로 판별할 수 없다.
- [ ] event cleanup 또는 tests/build를 검증할 수 없다.
- [ ] 사용자 결정이나 외부 권한이 필요하다.
