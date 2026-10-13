# Task 022. Local Asset Search Index Adapter

## 1. Task Purpose

- [x] `AssetSearchIndex` port를 구현하는 local adapter를 추가한다.
- [x] 이 태스크는 `.tasks/plan.md` Phase 5의 Global Search 첨부 파일 결과 실제 연결을 위한 adapter 기반을 만든다.
- [x] 완료 후 asset metadata record를 index에 upsert/delete하고 query로 검색할 수 있다.

## 2. Current Context

- [x] Task021에서 `AssetSearchIndex` port와 `SearchAssetsUsecase`가 추가되었다.
- [x] 현재 문서 검색은 `LocalSearchIndex` adapter로 검증된다.
- [x] asset 검색 adapter는 아직 없다.
- [x] 이번 태스크는 filesystem/durable 저장소가 아니라 테스트 가능한 local index adapter를 추가한다.

## 3. Scope

### Included

- [x] `LocalAssetSearchIndex` adapter를 추가한다.
- [x] upsert/delete/search 동작을 테스트한다.
- [x] score 정렬, limit, workspace 격리를 검증한다.

### Excluded

- [x] durable 파일 기반 asset index는 구현하지 않는다.
- [x] Tauri command/TypeScript transport 연결은 구현하지 않는다.
- [x] OCR 본문 검색은 구현하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: local asset index upsert/delete.
- [x] 입력: workspace id, `AssetCatalogRecord`.
- [x] 출력: index 내부 record state.
- [x] 성공 조건: 같은 workspace/asset id는 최신 record로 교체된다.
- [x] 실패 조건: 삭제된 asset은 검색 결과에 나타나지 않는다.

### Functional Unit 2

- [x] 구현할 기능: asset file name/media type search.
- [x] 입력: workspace id, query, limit.
- [x] 출력: score 순 asset results.
- [x] 성공 조건: file name match가 media type match보다 높은 score를 가진다.
- [x] 실패 조건: 다른 workspace record가 결과에 섞이지 않는다.

### Functional Unit 3

- [x] 필요한 경우에만 작성한다.
- [x] 구현할 기능: module export.
- [x] 입력과 출력: adapter module visibility.
- [x] 성공 조건과 실패 조건: platform layer가 adapter를 import할 수 있다.

## 5. Architecture Notes

- [x] adapter는 `cabinet-adapters`에 위치하고 `AssetSearchIndex` port를 구현한다.
- [x] adapter는 domain `AssetCatalogRecord`를 받아 search index record로 보관한다.
- [x] usecase나 domain은 adapter에 의존하지 않는다.
- [x] filesystem, Tauri, environment 접근은 추가하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정 파일을 추가하지 않는다.
- [x] 환경 값을 읽지 않는다.
- [x] limit은 port query를 통해 명시적으로 전달된다.
- [x] runtime 중간 설정 변경을 추가하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] adapter 계약만 추가하므로 Product Log를 추가하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.

### Development Log

- [x] Development Log를 추가하지 않는다.

## 8. State Machine Requirements

- [x] 상태머신은 필요하지 않다.
- [x] 검색 index mutation은 upsert/delete 함수로 명시한다.
- [x] 복잡한 실패/재시도 상태는 없다.

## 9. TDD Plan

- [x] matching result와 snippet 없는 metadata 검색 테스트를 먼저 작성한다.
- [x] score 정렬과 limit 테스트를 작성한다.
- [x] delete와 workspace isolation 테스트를 작성한다.
- [x] 외부 의존성은 없다.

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

- [x] `LocalAssetSearchIndex` adapter와 adapter tests를 추가했다.
- [x] `cabinet-adapters` module export를 추가했다.
- [x] 생성/수정 파일: `crates/cabinet-adapters/src/local_asset_search_index.rs`, `crates/cabinet-adapters/src/lib.rs`, `crates/cabinet-adapters/tests/local_asset_search_index_tests.rs`, `.tasks/task022.md`.
- [x] 실행 테스트: `cargo test -p cabinet-adapters --test local_asset_search_index_tests`, `cargo test -p cabinet-usecases --test search_assets_tests`.
- [x] 남은 위험 요소: platform command와 TypeScript global search transport 연결은 아직 없다.
- [x] 후속 태스크: platform command DTO와 local runtime wiring을 추가한다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 아직 도달하지 못했다.
- [x] Local asset search adapter는 완료되었다.
- [x] 남은 목표 중 우선순위가 높은 작업은 platform command와 TS transport를 연결하는 것이다.
- [x] 다음 태스크는 기능 2~3개 단위로 제한한다.
- [x] 다음 태스크는 테스트와 검증을 포함한다.
- [x] 다음 태스크가 `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 태스크 파일명을 `.tasks/task023.md`로 결정했다.
- [x] 다음 태스크를 생성하고 즉시 실행했다.

## 14. Stop Conditions

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
