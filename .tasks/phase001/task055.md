# Task 055. Asset import document-link port separation

## 1. Task Purpose
- [x] `ImportAssetUsecase`의 object/metadata 저장 단계와 문서 연결 side effect 사이에 소비자 중심의 좁은 port를 정의한다.
- [x] `.tasks/plan.md` Phase 2와 Phase 6의 authoritative attachment revision 연결을 위한 Tidy First 선행 경계를 만든다.
- [x] 완료 후 usecase는 association catalog의 조회·해제 API를 요구하지 않고 단일 link command 계약에만 의존한다.

## 2. Current Context
- [x] 새 파일 link/unlink의 기존 asset 경로는 expected-current 기반 문서 revision mutation을 사용한다.
- [x] file import는 object와 metadata 저장 뒤 `AssetAssociationCatalog::link`를 직접 호출해 revision 경로를 우회한다.
- [x] 이 태스크는 동작을 바꾸지 않고 의존성 범위만 줄이는 Tidy First 작업이다.
- [x] 다음 태스크에서 desktop adapter가 이 port를 authoritative revision mutation으로 구현한다.

## 3. Scope
### Included
- [x] imported asset과 document를 연결하는 단일 command port 및 안정적 오류 계약을 정의한다.
- [x] 기존 association catalog 구현을 감싸는 호환 adapter를 제공한다.
- [x] link-only test double로 usecase가 전체 catalog에 의존하지 않음을 검증한다.
### Excluded
- [x] expected-current DTO와 desktop import transport 변경은 후속 태스크로 넘긴다.
- [x] 기존 import 상태 이름과 사용자 UI는 변경하지 않는다.
- [x] association 저장 형식과 asset object 저장 형식은 변경하지 않는다.

## 4. Functional Units
### Functional Unit 1
- [x] 입력은 workspace와 완성된 `AssetAssociation`, 출력은 linked/already-linked outcome이다.
- [x] 오류는 기존 association의 conflict/storage/corruption/schema 의미와 stable code를 보존한다.
- [x] port는 list/unlink/reference-count 기능을 노출하지 않는다.
### Functional Unit 2
- [x] `ImportAssetUsecase`는 좁은 port만 generic bound로 요구한다.
- [x] 기존 catalog 구현은 호환 blanket adapter를 통해 현재 동작과 상태 전이를 유지한다.
- [x] link 실패는 기존 `LinkFailed`와 Product Log error code를 유지한다.
### Functional Unit 3
- [x] link-only fake로 completed path를 테스트한다.
- [x] 기존 object/metadata/link failure 회귀를 모두 실행한다.
- [x] public port가 infrastructure 타입을 노출하지 않는지 확인한다.

## 5. Architecture Notes
- [x] 변경 계층은 ports와 usecases이며 desktop/infrastructure 동작은 바꾸지 않는다.
- [x] Domain은 새 port를 import하지 않는다.
- [x] Usecase -> narrow port -> compatibility adapter -> association catalog 방향을 지킨다.
- [x] 파일시스템과 DB 접근을 추가하지 않는다.
- [x] 전역 상태, 숨겨진 I/O, 설정 조회를 추가하지 않는다.

## 6. Configuration Rules
- [x] 새 환경 변수와 외부 설정 파일을 추가하지 않는다.
- [x] runtime 설정 수신 또는 변경이 없다.
- [x] port 구현은 composition root에서 명시적으로 전달한다.
- [x] 테스트는 환경 변수를 사용하지 않는다.

## 7. Logging Requirements
### Product Log
- [x] 기존 `asset.import.completed/failed` 의미와 안전한 operation/document ID 정책을 유지한다.
- [x] 파일명, 경로, bytes, token을 추가하지 않는다.
### Field Debug Log
- [x] 추가하지 않는다.
### Development Log
- [x] 추가하지 않고 fake의 호출 기록을 assertion으로 검증한다.

## 8. State Machine Requirements
- [x] 기존 `PersistingMetadata -> Linking -> Completed | LinkFailed` 전이를 유지한다.
- [x] 새 boolean flag를 추가하지 않는다.
- [x] link port 실패가 정확히 `LinkFailed`로 전이하는 회귀를 통과한다.

## 9. TDD Plan
- [x] link-only fake를 요구하는 컴파일 실패 테스트를 먼저 작성한다.
- [x] 새 module이 없어 unresolved import가 발생하는 RED를 확인한다.
- [x] port와 호환 adapter의 최소 구현을 작성한다.
- [x] completed, storage failure, link failure 테스트를 실행한다.
- [x] 전체 관련 회귀 뒤 구조와 이름을 정리한다.

## 10. Implementation Checklist
- [x] 테스트를 먼저 작성하고 RED를 기록한다.
- [x] port module과 public export를 추가한다.
- [x] catalog compatibility adapter를 구현한다.
- [x] usecase generic bound와 link 호출을 교체한다.
- [x] 포맷, targeted test, desktop binary compile 검사를 실행한다.

## 11. Validation Checklist
- [x] 기능 요구사항이 충족되었다.
- [x] 테스트가 모두 통과한다.
- [x] Domain이 외부 framework에 의존하지 않는다.
- [x] Usecase 입력/출력과 link side effect가 명시적이다.
- [x] 환경 값을 재조회하거나 전역 상수로 사용하지 않는다.
- [x] 외부 I/O는 adapter 구현 뒤에 남는다.
- [x] 로그 3단계 정책을 위반하지 않는다.
- [x] 정리 작업에 사용자 동작 변경이 섞이지 않는다.

## 12. Completion Report
- [x] `cabinet-ports/imported_asset_document_link.rs`, ports export, `asset_import.rs`, `import_asset_operation_tests.rs`를 변경했다.
- [x] RED는 새 port unresolved import로 확인했다. GREEN은 `cargo test -p cabinet-usecases --test import_asset_operation_tests` 5개와 `cargo test -p cabinet-ports --lib` 1개 통과로 확인했다.
- [x] `cargo check -p cabinet-desktop-shell --bin cabinet-desktop-shell`, `cargo fmt --all -- --check`, `git diff --check`가 통과했다.
- [x] 기존 catalog는 blanket compatibility adapter를 사용하므로 사용자 동작은 유지된다. desktop import가 아직 legacy adapter를 사용하므로 authoritative expected-current 연결은 후속 태스크에 남는다.

## 13. Next Task Decision Hook
- [x] plan 최종 목표에 아직 도달하지 않았음을 확인한다.
- [x] desktop import request의 expected-current/operation identity와 authoritative linker 구현을 다음 우선순위로 선택한다.
- [x] 기능 2~3개 범위와 AGENTS 준수 여부를 검토한다.
- [x] Task 056을 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] `.tasks/plan.md` 최종 목표에 도달했다.
- [ ] 사용자 결정이 필요한 데이터 손실 정책이 발견됐다.
- [ ] 외부 권한 또는 비밀값이 필요하다.
- [ ] 테스트 환경이 없어 검증할 수 없다.
- [ ] AGENTS 원칙과 충돌한다.
