# Task 081. 문서 첨부 기본 앱 열기와 패키지 키보드 검증

## 1. Task Purpose

- [x] 문서 인스펙터에서 선택한 첨부 파일을 macOS 기본 앱으로 여는 기능을 완성한다.
- [x] `.tasks/plan.md` Phase 6의 attach/list/preview/open/unlink lifecycle과 Phase 8의 packaged macOS 검증에 기여한다.
- [x] 완료 후 사용자는 내부 object 경로나 저장 키를 보지 않고 첨부 파일을 열 수 있고, 패키지 smoke가 문서 인스펙터 첨부 흐름을 검증해야 한다.

## 2. Current Context

- [x] 문서 인스펙터에는 첨부 tab, 추가, 선택, 미리보기, 연결 해제 확인 UI가 연결되어 있다.
- [x] Task 080은 패키지 앱의 문서 저장, 이력 비교, 복원 취소/확인을 검증했다.
- [x] 현재 “열기”는 앱 내부 미리보기만 제공하며 OS 기본 앱 실행 경계와 문서 인스펙터 packaged evidence가 없다.
- [x] 현재 릴리스 대상은 macOS 개인용 로컬 앱이며 타 OS, 서버, SaaS는 범위 밖이다.

## 3. Scope

### Included

- [x] asset 식별자만 받는 기본 앱 열기 port/usecase와 macOS local adapter를 구현한다.
- [x] native command, TypeScript transport/controller, 문서 인스펙터 열기 action과 명시적 상태를 연결한다.
- [x] packaged smoke에서 키보드 방식으로 첨부 tab, 첨부 열기, 연결 해제 취소를 검증하고 evidence를 기록한다.

### Excluded

- [x] Windows/Linux/iOS/Android/Web용 external opener를 구현하지 않는다.
- [x] 첨부 원본 삭제, 이름 변경, export/save-as를 구현하지 않는다.
- [x] 사용자-facing 응답, DOM, URL, 로그에 내부 object path를 노출하지 않는다.

## 4. Functional Units

### Functional Unit 1

- [x] `OpenAssetExternally(workspace_id, asset_id)` 유스케이스와 `AssetExternalOpener` port를 정의한다.
- [x] 입력은 검증된 workspace/asset identity이며 출력은 path 없는 성공 결과 또는 stable error category다.
- [x] 실제 object가 일반 파일이고 해당 asset의 content-addressed 위치에 있을 때만 opener를 호출한다.
- [x] missing/corrupt/non-file/launcher failure는 success로 처리하지 않고 원문 경로 없이 분류한다.

### Functional Unit 2

- [x] native command와 TypeScript client가 `workspaceId`, `assetId`만 전송하고 `{ok, opened}` 또는 typed error만 반환하게 한다.
- [x] 문서 첨부 controller 상태를 `Idle -> Opening -> Opened` 또는 `OpenFailed`로 전이시킨다.
- [x] 선택 항목이 없거나 이미 Opening이면 호출하지 않고, 실패 후 같은 선택 항목을 재시도할 수 있게 한다.
- [x] 문서 인스펙터에 공통 icon, accessible name, 상태 feedback을 가진 `기본 앱으로 열기` action을 표시한다.

### Functional Unit 3

- [x] packaged smoke가 Document route의 첨부 tab을 키보드 focus/click helper로 연다.
- [x] 문서 인스펙터에서 첨부 선택과 기본 앱 열기 terminal state를 확인한다.
- [x] 연결 해제 dialog를 열고 취소하여 association이 유지되는 readback을 확인한다.
- [x] evidence에는 첨부 workflow 검증 boolean만 기록하고 파일명, 본문, asset bytes, 내부 경로를 기록하지 않는다.

## 5. Architecture Notes

- [x] Port는 usecase가 소비하는 내부 경계에 두고 macOS process/file I/O 구현은 adapter에 둔다.
- [x] Domain은 외부 앱, 경로, Tauri, process API에 의존하지 않는다.
- [x] Usecase는 명시적 input/output을 가지며 concrete adapter를 알지 않는다.
- [x] Tauri command와 React는 내부 경로를 생성, 수신, 저장하지 않는다.
- [x] composition root가 opener 구현을 한 번 조립하고 런타임 중 설정을 재조회하지 않는다.
- [x] 테스트는 fake opener로 외부 앱 실행을 대체한다.

## 6. Configuration Rules

- [x] 새 외부 설정 파일과 환경 변수는 추가하지 않는다.
- [x] 기본 asset root는 startup에서 결정된 불변 runtime root에서 파생한다.
- [x] runtime 중 경로나 opener 정책을 변경하지 않는다.
- [x] packaged smoke의 launcher 대체가 필요하면 startup composition에서 명시적으로 주입한다.
- [x] 전역 singleton과 숨겨진 환경 조회를 사용하지 않는다.
- [x] clean macOS 설치는 사용자 설정 없이 기본 opener를 사용한다.

## 7. Logging Requirements

### Product Log

- [x] 사용자 영향이 있는 open 실패만 `document.attachment.open_failed`와 stable error code로 기록한다.
- [x] 파일명, 원문 path, 본문, asset bytes를 기록하지 않는다.
- [x] 성공 click을 중복 Product Log로 남기지 않는다.

### Field Debug Log

- [x] 이 태스크에서 새 Field Debug 활성화 경로를 만들지 않는다.
- [x] 향후 diagnostic session에서도 path 대신 availability와 launcher result category만 허용한다.
- [x] 기본 비활성화, scope, expiry, 보존 제한 정책을 유지한다.

### Development Log

- [x] fake opener 호출 검증은 assertion으로 수행하고 production log에 넣지 않는다.
- [x] 파일 경로를 출력하는 임시 로그를 추가하지 않는다.
- [x] production 기본 동작에 Development Log를 포함하지 않는다.

## 8. State Machine Requirements

- [x] 첨부 open 상태를 boolean 조합이 아닌 `Idle, Opening, Opened, OpenFailed`로 표현한다.
- [x] `requestDesktopAssetOpen`, `openDesktopSelectedAsset`, `selectDesktopAsset` 전이 함수로 요청, 성공/실패, 선택 변경을 표현한다.
- [x] 선택 없음, 중복 RequestOpen, stale completion을 invalid/no-op 전이로 테스트한다.
- [x] open 상태는 import, preview, unlink 상태를 덮어쓰지 않으며 늦은 detail readback도 최신 open 상태를 보존한다.
- [x] failure는 retry 가능 여부와 stable error category를 유지한다.
- [x] packaged smoke는 terminal `Opened`를 기다리고 timeout을 실패로 처리한다.

## 9. TDD Plan

- [x] fake opener가 호출되기 전 실패하는 usecase test를 작성한다.
- [x] missing/non-file/launcher failure와 path 비노출 response test를 작성한다.
- [x] TypeScript transport의 command/payload/response validation 실패 테스트를 작성한다.
- [x] controller state transition의 정상, 실패, 중복, stale completion 테스트를 작성한다.
- [x] workbench render에서 action/disabled/status/accessibility 계약 테스트를 작성한다.
- [x] packaged smoke의 attachment inspector 단계와 report contract 실패 테스트를 작성한다.
- [x] 최소 구현 후 관련 Rust/TypeScript/package test를 실행한다.
- [x] 테스트 통과 후 detail 결과 병합과 필터 실패 단계 이름만 정리한다.

## 10. Implementation Checklist

- [x] 테스트 파일과 실패 assertion을 먼저 추가한다.
- [x] port/usecase와 fake 기반 unit test를 구현한다.
- [x] local macOS opener adapter와 native runtime/command를 구현한다.
- [x] TypeScript transport/controller/workbench callback을 연결한다.
- [x] 공통 action manifest와 한국어 UI 문구를 갱신한다.
- [x] packaged smoke state/report에 문서 첨부 검증을 추가한다.
- [x] 내부 경로/원문 비노출 검사를 실행한다.
- [x] 관련 unit, integration, UI, packaged 테스트를 실행한다.
- [x] Rust format, bundle build, diff check를 실행한다.

## 11. Validation Checklist

- [x] 문서 첨부 tab에서 선택 파일을 기본 앱으로 열 수 있다.
- [x] 내부 path가 native response, TypeScript model, DOM, evidence, 로그에 없다.
- [x] 연결 해제 취소 뒤 첨부 association이 유지된다.
- [x] 도메인 계층이 macOS/Tauri/filesystem/process API에 의존하지 않는다.
- [x] 외부 I/O는 adapter와 composition root에만 있다.
- [x] 설정은 시작 시 조립되고 runtime 중 재조회/변경되지 않는다.
- [x] 로그 3단계 정책을 위반하지 않는다.
- [x] open state와 invalid transition이 테스트된다.
- [x] 관련 테스트와 packaged smoke가 통과한다.
- [x] 기능 변경과 불필요한 구조 변경이 섞이지 않는다.

## 12. Completion Report

- [x] port/usecase, read-only named copy adapter, Tauri command, TypeScript transport/controller, 문서 첨부 action과 packaged workflow를 연결했다.
- [x] `crates/cabinet-{ports,usecases,adapters}`, `apps/desktop/src-tauri`, `apps/desktop/src`, 관련 테스트와 package runner를 수정했다.
- [x] Rust usecase/adapter/native 테스트와 40개 관련 TypeScript UI/controller 테스트를 통과시켰다.
- [x] 응답/DOM/evidence/Product Log에 path, object key, bytes가 없고 설정은 composition root에서 한 번 주입됨을 검증했다.
- [x] 실제 기본 앱 실행은 macOS 사용자 환경의 파일 연결 상태에 의존하지만 실패는 `OpenFailed`와 path-free stable code로 종료된다.
- [x] 후속 태스크는 plan의 100개 초과 이력 virtualization과 큰 diff background UI 중 사용자-facing 우선순위를 다시 판단해야 한다.

### Verified Commands

- `cargo test -p cabinet-usecases --test asset_external_open_tests`: 2 passed.
- `cargo test -p cabinet-adapters --test local_asset_external_opener_tests`: 2 passed.
- `cargo test -p cabinet-desktop-shell --test document_assets_runtime_tests --quiet`: 6 passed.
- 관련 controller, entry, authoring workbench, smoke TypeScript 테스트: 40 passed.
- `scripts/run_desktop_tauri_build.sh`: debug macOS app bundle 생성 완료.
- `scripts/run_desktop_packaged_ui_smoke.sh --reuse-existing`: passed, 200 samples, p95 15ms, 107 actions, 37 durable readbacks.
- `git diff --check`와 신규 Rust 파일 `rustfmt`: passed.

## 13. Next Task Decision Hook

- [x] `.tasks/plan.md` 최종 목표는 아직 도달하지 않았음을 확인했다.
- [x] Task 081의 실제 packaged 결과를 기준으로 남은 Phase 5~8 간극을 재정렬했다.
- [x] 가장 높은 사용자-facing 간극인 100개 초과 이력 windowing/focus 유지를 Task 082로 선택했다.
- [x] 다음 태스크를 이력 window model, bounded render, keyboard focus의 세 기능으로 제한했다.
- [x] 다음 태스크에 TDD, 설정, 로그, 상태, 검증 기준을 포함한다.
- [x] AGENTS와 현재 macOS 개인 로컬 범위를 다시 확인했다.
- [x] blocker가 없어 Task 082를 생성하고 즉시 실행한다.

## 14. Stop Conditions

- [ ] `.tasks/plan.md` 최종 목표에 도달했다.
- [ ] 안전한 macOS opener를 adapter 경계에 구현할 수 없다.
- [ ] 패키지 앱에서 외부 열기 결과를 검증할 수 없다.
- [ ] 테스트 환경 또는 macOS 앱 실행 권한이 없다.
- [ ] AGENTS 원칙과 충돌한다.
