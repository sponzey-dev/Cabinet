# Task 023. Asset Search Platform Command Boundary

## 1. Task Purpose

- [x] 첨부 파일 검색을 데스크톱 native boundary에서 호출할 수 있는 command DTO와 executor를 추가한다.
- [x] 이 태스크는 `.tasks/plan.md` Phase 5의 global search 첨부 파일 결과를 실제 local runtime/usecase와 연결하기 위한 Rust platform 경계를 만든다.
- [x] 완료 후 platform 계층은 `search_assets` command를 `SearchAssetsUsecase`와 `AssetSearchIndex` port로 실행할 수 있다.

## 2. Current Context

- [x] Task021에서 `SearchAssetsUsecase`와 `AssetSearchIndex` port가 추가되었다.
- [x] Task022에서 `LocalAssetSearchIndex` adapter가 추가되었다.
- [x] React global search UI는 `assetResults`를 받을 수 있지만, native command 계약은 아직 없다.
- [x] 이번 태스크는 Rust platform command만 다루고 TypeScript transport/controller 연결은 후속 태스크로 넘긴다.

## 3. Scope

### Included

- [x] `asset_search_command` module을 추가한다.
- [x] `search_assets` runtime mapper payload/usecase input을 추가한다.
- [x] command executor, error mapping, product log summary limit 검증 테스트를 추가한다.

### Excluded

- [x] TypeScript client-core/transport API는 구현하지 않는다.
- [x] Tauri invoke handler 실제 wiring은 구현하지 않는다.
- [x] durable asset search index rebuild는 구현하지 않는다.

## 4. Functional Units

### Functional Unit 1

- [x] 구현할 기능: `execute_asset_search_command`.
- [x] 입력: workspace id, text, limit, `AssetSearchIndex` port.
- [x] 출력: user-facing DTO에 필요한 asset id, file name, media type, byte size, score.
- [x] 성공 조건: usecase output이 owned DTO로 변환된다.
- [x] 실패 조건: invalid input과 storage failure가 stable error code로 매핑된다.

### Functional Unit 2

- [x] 구현할 기능: local desktop runtime mapper 확장.
- [x] 입력: `search_assets` command와 `Search` payload.
- [x] 출력: `LocalDesktopUsecaseInput::SearchAssets`.
- [x] 성공 조건: blank workspace/text, zero limit은 invalid input으로 실패한다.
- [x] 실패 조건: unsupported command나 payload mismatch를 허용하지 않는다.

### Functional Unit 3

- [x] 구현할 기능: product log summary contract.
- [x] 입력: `search_assets` request.
- [x] 출력: command name, workspace presence, result limit only.
- [x] 성공 조건: raw query text와 내부 asset/file identity가 summary에 노출되지 않는다.
- [x] 실패 조건: Product Log summary가 검색어 원문을 포함하면 실패한다.

## 5. Architecture Notes

- [x] platform command는 usecase와 port에만 의존한다.
- [x] domain/usecase는 platform command DTO를 import하지 않는다.
- [x] filesystem, Tauri, environment 접근을 추가하지 않는다.
- [x] visible UI 비노출 규칙은 다음 TypeScript presenter task에서 이어서 검증한다.

## 6. Configuration Rules

- [x] 외부 설정 파일을 추가하지 않는다.
- [x] 환경 값을 읽지 않는다.
- [x] search limit은 command payload에서 명시적으로 전달한다.
- [x] runtime 중간 설정 변경을 추가하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] summary에는 command name, workspace id 존재 여부, result limit만 포함한다.
- [x] 검색어 원문, asset id, 파일명, path를 Product Log summary에 포함하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.

### Development Log

- [x] Development Log를 추가하지 않는다.

## 8. State Machine Requirements

- [x] 기존 `LocalDesktopCommandState`를 사용한다.
- [x] 별도 상태머신은 필요하지 않다.
- [x] command mapping 실패는 기존 stable error code로 반환한다.

## 9. TDD Plan

- [x] asset search command executor 성공 테스트를 먼저 작성한다.
- [x] invalid input과 storage failure mapping 테스트를 작성한다.
- [x] runtime mapper와 product log summary 테스트를 작성한다.
- [x] 테스트를 통과하는 최소 구현만 작성한다.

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

- [x] `asset_search_command` module, command DTO, executor, runtime mapper의 `SearchAssets` input을 추가했다.
- [x] 생성/수정 파일: `crates/cabinet-platform/src/asset_search_command.rs`, `crates/cabinet-platform/src/lib.rs`, `crates/cabinet-platform/src/local_desktop_runtime.rs`, `crates/cabinet-platform/tests/asset_search_command_executor_tests.rs`, `crates/cabinet-platform/tests/local_desktop_command_runtime_tests.rs`, `.tasks/task023.md`.
- [x] 실행한 테스트: `cargo test -p cabinet-platform --test asset_search_command_executor_tests`, `cargo test -p cabinet-platform --test local_desktop_command_runtime_tests asset_search_mapper`; 모두 통과.
- [x] 검증한 항목: stable error code, Product Log summary raw query 비노출, port/usecase 의존 방향, 외부 설정/환경 접근 없음.
- [x] 남은 위험 요소: TypeScript client-core와 Tauri transport에는 아직 `searchAssets`가 연결되지 않았다.
- [x] 후속 태스크: client-core/transport/controller에 asset search result를 연결한다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 아직 도달하지 못했다.
- [x] 남은 목표는 global search overlay가 첨부 파일 검색 결과를 실제 transport/controller에서 받아 렌더링하는 것이다.
- [x] 다음 태스크는 TypeScript client-core/transport/controller 연결로 기능 2~3개 단위로 제한한다.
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
