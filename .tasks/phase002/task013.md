# Task 013. macOS native 첨부 drag/drop 경계

## 1. Task Purpose

- [x] macOS Tauri webview file drop을 native boundary에서 opaque attachment descriptor로 변환한다.
- [x] `.tasks/plan.md` Phase 2와 `ATT-002`의 picker/drop 동일 usecase boundary 목표에 기여한다.
- [x] 완료 후 React와 controller는 filesystem path나 browser File bytes를 받지 않고 safe selection event만 구독해야 한다.

## 2. Current Context

- [x] picker는 Rust runtime의 `register_selected_paths`로 opaque descriptors를 생성한다.
- [x] Tauri `Builder::on_webview_event`가 native `DragDropEvent`를 제공한다.
- [x] frontend에는 `withGlobalTauri`가 활성화되어 있으나 safe drop event adapter가 없다.
- [x] 실제 document import orchestration과 drop-zone UI 연결은 다음 task에서 수행한다.

## 3. Scope

### Included

- [x] native drag enter/leave/drop을 처리하고 path-free state/selection event를 emit한다.
- [x] frontend event adapter가 safe payload를 검증하고 immutable state/selection을 전달한다.
- [x] native/source contract tests로 raw path가 custom event payload와 frontend DTO에 없음을 검증한다.

### Excluded

- [x] document panel drop-zone highlight와 import 실행은 후속 task로 넘긴다.
- [x] browser `FileReader`, file bytes, renderer path parsing을 도입하지 않는다.
- [x] Windows/Linux drag/drop 인증은 deferred_future로 유지한다.

## 4. Functional Units

### Functional Unit 1. Native safe event bridge

- [x] Enter는 `entered`와 bounded file count만 emit한다.
- [x] Leave는 `left`와 count 0만 emit한다.
- [x] Drop은 Rust runtime에서 paths를 등록한 뒤 selection response를 emit한다.
- [x] custom selection event는 handle, safe filename, media type, byte size만 포함한다.

### Functional Unit 2. Frontend event adapter

- [x] 입력은 injected Tauri event listen function이다.
- [x] 출력은 immutable drag state와 `DesktopAssetImportSelection` callback이다.
- [x] malformed, path-bearing, bytes-bearing payload는 stable bridge failure로 거부한다.
- [x] subscription은 unlisten function을 반환해 component lifecycle에서 정리 가능해야 한다.

## 5. Architecture Notes

- [x] filesystem path는 native adapter boundary를 벗어나지 않는다.
- [x] Rust runtime은 picker와 drop 모두 같은 `register_selected_paths`를 사용한다.
- [x] frontend adapter는 event transport validation만 담당하고 import 규칙을 갖지 않는다.
- [x] controller/domain/usecase는 Tauri `DragDropEvent`에 의존하지 않는다.
- [x] custom event payload는 existing safe DTO contract를 재사용한다.

## 6. Configuration Rules

- [x] 외부 설정과 환경 변수를 추가하지 않는다.
- [x] Tauri event names는 코드 상수이며 runtime 중 변경하지 않는다.
- [x] default macOS window configuration에서 추가 사용자 설정 없이 동작한다.

## 7. Logging Requirements

### Product Log

- [x] drag enter/leave와 UI event 로그를 추가하지 않는다.

### Field Debug Log

- [x] 기본 비활성을 유지하고 path/file name을 기록하지 않는다.

### Development Log

- [x] fake event listener와 contract tests로 검증하고 production log를 추가하지 않는다.

## 8. State Machine Requirements

- [x] drag presentation state는 `Idle -> Entered -> Dropped | Left -> Idle`로 해석 가능하게 명시적 event를 제공한다.
- [x] selection import operation state와 drag hover state를 혼합하지 않는다.
- [x] drop failure는 malformed 성공으로 처리하지 않고 safe failure callback을 사용한다.
- [x] native path registration 이후에는 opaque selection contract만 사용한다.

## 9. TDD Plan

- [x] frontend adapter의 enter/leave/drop/malformed tests를 먼저 작성한다.
- [x] native composition source contract와 event payload serialization test를 먼저 작성한다.
- [x] fake listen function으로 subscription/unlisten을 검증한다.
- [x] 최소 native handler와 frontend adapter로 통과시킨다.
- [x] Rust compile/tests와 desktop asset build를 실행한다.

## 10. Implementation Checklist

- [x] failing tests를 추가하고 RED를 확인한다.
- [x] safe event constants와 frontend adapter를 구현한다.
- [x] Tauri native webview event handler를 composition에 추가한다.
- [x] enter/leave/drop payload를 path-free DTO로 emit한다.
- [x] event lifecycle cleanup을 구현한다.
- [x] focused tests, cargo check, desktop build를 실행한다.

## 11. Validation Checklist

- [x] drop registration은 picker와 같은 runtime method를 사용한다.
- [x] frontend callback은 opaque handle만 받고 path를 받지 않는다.
- [x] malformed/path-bearing payload는 거부된다.
- [x] enter/leave payload는 filename/path를 포함하지 않는다.
- [x] unlisten이 모든 native listener를 정리한다.
- [x] native event handler가 package composition에 등록된다.
- [x] 기존 picker/import contract가 회귀하지 않는다.

## 12. Completion Report

- [x] native/frontend 경계와 event contract를 기록한다.
- [x] RED/GREEN 명령과 결과를 기록한다.
- [x] path/bytes exposure 검증을 기록한다.
- [x] document drop-zone 연결 후속 작업을 기록한다.

완료 결과:

- Tauri `Builder::on_webview_event`에서 native Enter/Leave/Drop을 처리하는 macOS drop bridge를 등록했다.
- Enter/Leave/Drop state event는 `state`와 bounded `fileCount`만 emit한다. Drop path는 Rust handler에서 기존 `DesktopAssetImportSelectionRuntime.register_selected_paths`에 전달하고 webview에는 safe selection response만 emit한다.
- picker와 drop이 같은 native path registration, source validation, opaque handle 생성 계약을 사용한다.
- frontend `subscribeTauriAssetDrop` adapter는 injected Tauri event listener를 사용하며 immutable drag state와 selection DTO만 callback으로 전달한다.
- adapter는 path/paths/bytes-bearing descriptor, malformed count/state, malformed envelope를 stable error code로 거부하고 두 listener의 unlisten을 하나의 cleanup function으로 제공한다.
- global Tauri event access는 adapter bootstrap helper 한 곳에 격리했다. React/controller/domain은 native path와 `DragDropEvent`를 알지 못한다.
- RED: frontend module이 없었고 Rust composition에 webview event handler와 custom event constants가 없어 모든 신규 테스트가 실패했다.
- GREEN: frontend drop/import transport 테스트 15개, Rust drop composition contract 2개, `cargo check -p cabinet-desktop-shell`, desktop asset build가 모두 통과했다.
- 검증 과정에서 이전 복합 cargo 명령의 artifact lock을 유지한 프로세스를 종료하고 명령을 분리했다. 분리 실행 결과는 정상 통과했다.
- 남은 작업은 safe drop event subscription을 document route lifecycle에 연결하고 drag hover UI와 기존 import controller에 selection을 전달하는 것이다.

## 13. Next Task Decision Hook

- [x] Phase 2 drag/drop 목표 달성 차이를 확인한다.
- [x] safe event를 document panel state와 import controller에 연결하는 다음 task를 생성한다.
- [x] 다음 task를 기능 2~3개와 TDD/검증으로 제한해 즉시 실행한다.
- [x] AGENTS.md와 macOS local-only scope를 확인한다.

## 14. Stop Conditions

- [ ] native drag paths를 renderer에 노출하지 않고 등록할 수 없다.
- [ ] Tauri event lifecycle을 안전하게 정리할 수 없다.
- [ ] cargo/frontend tests를 실행할 수 없다.
- [ ] 사용자 결정이나 외부 권한이 필요하다.
