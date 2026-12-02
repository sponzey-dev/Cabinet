# Task 025. Native Asset Search Runtime and Tauri Handler

## 1. Task Purpose

- [x] 실제 Tauri 앱에서 `search_desktop_assets` invoke가 동작하도록 native runtime과 handler를 연결한다.
- [x] 이 태스크는 `.tasks/plan.md` Phase 5의 global search 첨부 파일 검색을 실제 로컬 metadata 저장소와 연결한다.
- [x] 완료 후 상단 검색에서 문서 검색과 첨부 파일 검색이 bridge failure 없이 함께 실행될 수 있다.

## 2. Current Context

- [x] Task024에서 TypeScript transport가 `search_desktop_assets`를 호출하도록 연결되었다.
- [x] 현재 native Tauri handler와 `DesktopAssetSearchRuntime`은 없다.
- [x] durable asset metadata catalog에는 workspace asset metadata가 저장되어 있다.
- [x] 이번 태스크는 OCR/본문 추출 없이 파일명/media type 기반 metadata 검색만 다룬다.

## 3. Scope

### Included

- [x] `DesktopAssetSearchRuntime`과 `DesktopAssetSearchCommandResponse`를 추가한다.
- [x] `search_desktop_assets` Tauri command handler와 managed state를 추가한다.
- [x] command registry와 DTO mapping에 `search_assets`를 반영한다.

### Excluded

- [x] OCR, binary content indexing, preview text extraction은 다루지 않는다.
- [x] UI 디자인 변경은 다루지 않는다.
- [x] durable incremental asset index rebuild worker는 다루지 않는다.

## 4. Functional Units

### Functional Unit 1

- [x] 구현할 기능: durable metadata 기반 asset search runtime.
- [x] 입력: workspace id, text, limit.
- [x] 출력: `queryName=search-assets`, asset result list.
- [x] 성공 조건: seeded asset metadata가 검색 결과로 나온다.
- [x] 실패 조건: invalid input은 safe error code로 실패한다.

### Functional Unit 2

- [x] 구현할 기능: Tauri command handler.
- [x] 입력: `search_desktop_assets` invoke request.
- [x] 출력: camelCase JSON response.
- [x] 성공 조건: main invoke handler에 command가 등록된다.
- [x] 실패 조건: response에 app data path가 노출되지 않는다.

### Functional Unit 3

- [x] 구현할 기능: local command registry alignment.
- [x] 입력: `search_assets` command name.
- [x] 출력: accepted route and `SearchAssets` usecase name.
- [x] 성공 조건: registry tests와 mapper tests가 통과한다.

## 5. Architecture Notes

- [x] native runtime은 adapter와 platform command executor를 조립하는 outer boundary다.
- [x] domain/usecase는 Tauri type이나 runtime DTO를 import하지 않는다.
- [x] asset metadata list 접근은 adapter/port 뒤에서만 수행한다.
- [x] visible UI와 Product Log에는 path/raw query/file name 노출을 추가하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정 파일을 추가하지 않는다.
- [x] 환경 값을 읽지 않는다.
- [x] app data root와 body policy는 기존 bootstrap state에서 주입받는다.
- [x] runtime 중간 설정 변경을 추가하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] Product Log를 추가하지 않는다.
- [x] command summary에는 result limit만 유지한다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.

### Development Log

- [x] Development Log를 추가하지 않는다.

## 8. State Machine Requirements

- [x] 별도 상태머신은 필요하지 않다.
- [x] 기존 local desktop command state/mapping contract를 사용한다.

## 9. TDD Plan

- [x] native asset search runtime 테스트를 먼저 작성한다.
- [x] command registry/DTO mapper 테스트를 먼저 갱신한다.
- [x] Tauri main source는 compile 가능한 command handler 등록으로 검증한다.
- [x] 테스트를 통과하는 최소 구현을 작성한다.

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

- [x] `DesktopAssetSearchRuntime`, asset search response DTO, `search_desktop_assets` Tauri handler, command registry alignment를 추가했다.
- [x] 생성/수정 파일: `apps/desktop/src-tauri/src/lib.rs`, `apps/desktop/src-tauri/src/main.rs`, `apps/desktop/src-tauri/tests/document_assets_runtime_tests.rs`, `.tasks/task025.md`.
- [x] 실행한 테스트: `cargo test -p cabinet-desktop-shell --test document_assets_runtime_tests native_asset_search_runtime`, `cargo test -p cabinet-desktop-shell --lib local_desktop_command`, asset search Rust/TS regression set; 모두 통과.
- [x] 검증한 항목: durable metadata search, camelCase JSON, app data root path 비노출, mapper/registry alignment, bridge command compile 등록.
- [x] 남은 위험 요소: 검색 결과 asset 클릭 시 assets route/detail 선택 연결은 아직 없다.
- [x] 후속 태스크: global search asset result open action을 Assets 화면 선택 상태와 연결한다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 아직 도달하지 못했다.
- [x] 남은 목표는 global search asset result open action과 후속 route context 연결이다.
- [x] 다음 태스크는 asset result open action wiring으로 기능 2~3개 단위로 제한한다.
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
