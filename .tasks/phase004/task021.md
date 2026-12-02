# Task 021. Asset Search Port and Usecase Boundary

## 1. Task Purpose

- [x] Global Search의 첨부 파일 결과를 실제 데이터 경계와 연결할 수 있도록 asset search port와 usecase를 추가한다.
- [x] 이 태스크는 `.tasks/plan.md` Phase 5의 첨부 파일 검색 그룹과 p95 300ms 검색 목표에 기여한다.
- [x] 완료 후 UI가 임시 loaded asset list를 전역 검색처럼 가장하지 않고, index 기반 adapter로 교체 가능한 유스케이스 계약을 갖는다.

## 2. Current Context

- [x] 문서 검색에는 `SearchIndex` port와 `SearchDocumentsUsecase`가 있다.
- [x] 첨부 파일에는 metadata catalog list/get만 있고 search port가 없다.
- [x] metadata catalog 전체 scan은 300ms 목표와 충돌할 수 있으므로 전역 검색 기본값으로 사용하지 않는다.
- [x] 이번 태스크는 port/usecase 계약과 테스트 더블 검증까지 구현한다.

## 3. Scope

### Included

- [x] `AssetSearchIndex` port, query, result, page, error를 추가한다.
- [x] `SearchAssetsUsecase`를 추가한다.
- [x] fake index 기반 단위 테스트로 정상/입력 오류/저장소 오류를 검증한다.

### Excluded

- [x] durable asset search index adapter는 구현하지 않는다.
- [x] Tauri command와 TypeScript transport 연결은 구현하지 않는다.
- [x] 파일 bytes 또는 OCR 본문 검색은 구현하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: asset search port 계약.
- [x] 입력: workspace id, query text, limit.
- [x] 출력: asset id, label, media type, byte size, score 목록.
- [x] 성공 조건: port는 domain value object를 사용하고 framework에 의존하지 않는다.
- [x] 실패 조건: invalid query/limit이 유스케이스 바깥으로 raw 오류 없이 매핑된다.

### Functional Unit 2

- [x] 구현할 기능: SearchAssetsUsecase.
- [x] 입력: raw workspace id, raw query text, limit.
- [x] 출력: AssetSearchPage를 포함한 output.
- [x] 성공 조건: workspace/query validation 후 port를 호출하고 output을 반환한다.
- [x] 실패 조건: storage unavailable/corrupted index는 stable error로 변환된다.

### Functional Unit 3

- [x] 필요한 경우에만 작성한다.
- [x] 구현할 기능: usecases/ports module export.
- [x] 입력과 출력: module visibility.
- [x] 성공 조건과 실패 조건: downstream adapter가 새 계약을 import할 수 있다.

## 5. Architecture Notes

- [x] port는 `cabinet-ports`에 정의하고 domain value object만 참조한다.
- [x] usecase는 `cabinet-usecases`에 정의하고 port trait에만 의존한다.
- [x] adapter, filesystem, Tauri, React 코드는 변경하지 않는다.
- [x] 전체 catalog scan을 구현하지 않는다.
- [x] 검색 성능 책임은 후속 index adapter가 맡는다.

## 6. Configuration Rules

- [x] 외부 설정 파일을 추가하지 않는다.
- [x] 환경 값을 읽지 않는다.
- [x] runtime 설정 변경을 추가하지 않는다.
- [x] limit은 명시적 input으로 전달한다.

## 7. Logging Requirements

### Product Log

- [x] usecase 계약만 추가하므로 Product Log를 추가하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.

### Development Log

- [x] Development Log를 추가하지 않는다.

## 8. State Machine Requirements

- [x] 상태머신은 필요하지 않다.
- [x] 검색은 stateless query usecase로 구현한다.
- [x] 실패는 stable error enum으로 반환한다.

## 9. TDD Plan

- [x] fake `AssetSearchIndex`로 정상 검색 테스트를 먼저 작성한다.
- [x] blank query와 invalid limit 테스트를 작성한다.
- [x] storage/corrupted index 오류 매핑 테스트를 작성한다.
- [x] port/usecase가 framework와 runtime IO에 의존하지 않는지 module 구조로 확인한다.
- [x] 외부 의존성은 fake index로 대체한다.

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

- [x] `AssetSearchIndex` port와 `SearchAssetsUsecase`를 추가했다.
- [x] fake index 기반 정상/오류 테스트를 추가했다.
- [x] 생성/수정 파일: `crates/cabinet-ports/src/asset_search_index.rs`, `crates/cabinet-ports/src/lib.rs`, `crates/cabinet-usecases/src/asset_search.rs`, `crates/cabinet-usecases/src/lib.rs`, `crates/cabinet-usecases/tests/search_assets_tests.rs`, `.tasks/task021.md`.
- [x] 실행 테스트: `cargo test -p cabinet-usecases search_assets`.
- [x] 남은 위험 요소: durable asset search index adapter와 Tauri/TypeScript command wiring은 아직 없다.
- [x] 후속 태스크: durable asset search index adapter 또는 command transport 중 선행 의존성에 맞는 작은 단위를 선택한다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 아직 도달하지 못했다.
- [x] Asset search usecase boundary는 완료되었다.
- [x] 남은 목표 중 우선순위가 높은 작업은 durable asset search index adapter를 구현하는 것이다.
- [x] 다음 태스크는 기능 2~3개 단위로 제한한다.
- [x] 다음 태스크는 테스트와 검증을 포함한다.
- [x] 다음 태스크가 `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 태스크 파일명을 결정한다.
- [x] 다음 태스크를 생성하고 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
