# Task 024. Asset Search Client Transport and Navigator Model Wiring

## 1. Task Purpose

- [x] global search overlay가 문서 결과와 첨부 파일 결과를 같은 검색 흐름에서 표시하도록 TypeScript 경계를 연결한다.
- [x] 이 태스크는 `.tasks/plan.md` Phase 5의 `문서`, `첨부 파일` result group 요구사항을 실제 client/controller/model 흐름에 반영한다.
- [x] 완료 후 사용자가 상단 검색을 실행하면 문서 검색과 첨부 파일 검색이 함께 실행되고, render layer는 모델의 `assetResults`를 사용한다.

## 2. Current Context

- [x] Task020에서 React navigator가 `assetResults` option을 렌더링할 수 있다.
- [x] Task021-023에서 Rust usecase, adapter, platform command boundary가 생겼다.
- [x] 현재 `loadDesktopDocumentNavigator`는 `searchDocuments`만 호출한다.
- [x] 현재 `DocumentNavigatorModel`에는 asset result 상태가 없다.

## 3. Scope

### Included

- [x] `client-core`에 `SearchAssetsQuery`, `AssetSearchResultsPage`, `searchAssets` client method를 추가한다.
- [x] `DocumentNavigatorResult/Model`에 `assetResults`를 추가하고 검색 상태 전이에서만 유지한다.
- [x] Tauri navigator transport와 navigator controller가 `search_assets`를 호출하도록 테스트와 구현을 추가한다.

### Excluded

- [x] Rust Tauri invoke handler 내부 구현은 다루지 않는다.
- [x] durable asset index rebuild는 다루지 않는다.
- [x] OCR/본문 추출 검색은 다루지 않는다.

## 4. Functional Units

### Functional Unit 1

- [x] 구현할 기능: client-core asset search command contract.
- [x] 입력: workspace id, text, limit.
- [x] 출력: asset id, file name, media type, byte size, score.
- [x] 성공 조건: command name은 `search_assets`이고 payload는 camelCase client DTO다.
- [x] 실패 조건: malformed response는 bridge failure로 처리된다.

### Functional Unit 2

- [x] 구현할 기능: navigator controller dual search.
- [x] 입력: `DocumentNavigatorModel.filter`.
- [x] 출력: document items, asset results, duration metrics.
- [x] 성공 조건: filter가 있을 때 `searchDocuments`와 `searchAssets`가 모두 호출된다.
- [x] 실패 조건: 한쪽 command failure는 safe failed model로 매핑된다.

### Functional Unit 3

- [x] 구현할 기능: UI model asset result persistence.
- [x] 입력: `DocumentNavigatorResult.assetResults`.
- [x] 출력: `DocumentNavigatorModel.assetResults`.
- [x] 성공 조건: search result render는 option이 없어도 모델의 asset results를 표시한다.
- [x] 실패 조건: close/open/view/filter/retry 전이는 stale asset results를 제거한다.

## 5. Architecture Notes

- [x] client-core는 command DTO와 transport contract만 가진다.
- [x] controller는 client interface를 통해 usecase 결과를 조합한다.
- [x] React component는 모델을 렌더링하고 직접 검색하지 않는다.
- [x] 내부 asset id는 data attribute로만 유지하고 visible text에는 노출하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정 파일을 추가하지 않는다.
- [x] 환경 값을 읽지 않는다.
- [x] limit은 controller에서 명시적으로 `50`으로 전달한다.
- [x] runtime 중간 설정 변경을 추가하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] TypeScript UI 경계에는 Product Log를 추가하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.

### Development Log

- [x] Development Log를 추가하지 않는다.

## 8. State Machine Requirements

- [x] 별도 상태머신은 필요하지 않다.
- [x] 기존 navigator model transition에서 stale asset results를 명시적으로 제거한다.

## 9. TDD Plan

- [x] client-core command client와 Tauri transport 실패 테스트를 먼저 작성한다.
- [x] navigator model asset result 적용/초기화 테스트를 먼저 작성한다.
- [x] controller dual search 테스트를 먼저 작성한다.
- [x] React render가 모델 asset results를 표시하는 테스트를 먼저 작성한다.

## 10. Implementation Checklist

- [x] 테스트 파일을 먼저 작성한다.
- [x] 실패하는 테스트를 확인한다.
- [x] 최소 구현을 작성한다.
- [x] 계층 간 의존성을 확인한다.
- [x] 외부 의존성이 경계 계층에만 있는지 확인한다.
- [x] 설정 값 전달 방식이 명시적인지 확인한다.
- [x] 필요한 로그를 정책에 맞게 추가한다.
- [x] 상태 관리가 필요한 경우 명시적 상태 전이로 구현한다.
- [x] 중복과 구조 문제를 정리한다.
- [x] 모든 관련 테스트를 실행한다.

## 11. Validation Checklist

- [x] 기능 요구사항이 충족되었다.
- [x] 테스트가 모두 통과한다.
- [x] 실패 테스트가 먼저 작성되었다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.
- [x] 유스케이스가 명시적 입력과 출력을 가진다.
- [x] 외부 환경 값이 런타임 중간에 재조회되지 않는다.
- [x] 외부 환경 값이 전역 상수처럼 사용되지 않는다.
- [x] 로그가 Product Log, Field Debug Log, Development Log 기준에 맞게 분리되었다.
- [x] 개발용 로그가 프로덕션 기본 동작에 포함되지 않는다.
- [x] 복잡한 흐름이 플래그 조합이 아니라 명시적 상태로 표현되었다.
- [x] 리팩터링과 기능 변경이 가능한 한 분리되었다.

## 12. Completion Report

- [x] `searchAssets` client method, `search_assets` Tauri transport branch, navigator model `assetResults`, controller dual search를 추가했다.
- [x] 생성/수정 파일: `packages/client-core/src/index.ts`, `packages/client-core/tests/local_desktop_command_client_tests.ts`, `packages/ui/src/index.ts`, `packages/ui/tests/document_navigator_model_tests.ts`, `apps/desktop/src/desktop_navigator_controller.ts`, `apps/desktop/src/tauri_navigator_transport.ts`, `apps/desktop/src/react_document_navigator.ts`, 관련 desktop tests, `.tasks/task024.md`.
- [x] 실행한 테스트: `node --test --experimental-strip-types packages/client-core/tests/local_desktop_command_client_tests.ts packages/ui/tests/document_navigator_model_tests.ts apps/desktop/tests/desktop_navigator_controller_tests.ts apps/desktop/tests/desktop_tauri_navigator_transport_tests.ts apps/desktop/tests/desktop_react_navigator_render_tests.ts`; 25개 통과.
- [x] 검증한 항목: stale asset results clear, bridge response validation, visible filename/path/internal id 비노출, duration metrics 유지.
- [x] 남은 위험 요소: native `search_desktop_assets` invoke handler가 아직 구현되지 않아 실제 Tauri 앱 실행에서는 bridge command가 필요하다.
- [x] 후속 태스크: Tauri native handler와 local desktop asset search runtime을 연결한다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 아직 도달하지 못했다.
- [x] 남은 목표는 native Tauri handler가 첨부 파일 검색을 실제 local data에서 실행하게 만드는 것이다.
- [x] 다음 태스크는 Rust Tauri handler/runtime wiring으로 기능 2~3개 단위로 제한한다.
- [x] 다음 태스크가 테스트와 검증을 포함하도록 정의한다.
- [x] 다음 태스크가 `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.

## 14. Stop Conditions

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
