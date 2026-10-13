# Task 056. Revision-backed imported asset linker adapter

## 1. Task Purpose
- [x] imported asset의 문서 연결을 authoritative attachment revision mutation으로 변환하는 로컬 adapter를 구현한다.
- [x] `.tasks/plan.md` Phase 2의 attachment-only history와 expected-current 보장을 file import에도 재사용한다.
- [x] 완료 후 같은 operation replay는 중복 revision 없이 처리하고 stale current는 write 없이 거부한다.

## 2. Current Context
- [x] Task 055에서 `ImportedAssetDocumentLinkPort`를 좁은 command port로 분리했다.
- [x] desktop import는 아직 compatibility adapter로 legacy association catalog를 사용한다.
- [x] `LocalMutateDocumentAttachmentsRuntime`은 commit, attachment/current projection과 recovery를 수행한다.
- [x] desktop DTO를 바꾸기 전에 재사용 가능한 adapter를 독립 검증한다.

## 3. Scope
### Included
- [x] operation ID, expected current, author, summary를 생성자에서 받는 local linker를 추가한다.
- [x] `AssetAssociation`을 `MutateDocumentAttachmentsInput::link`로 변환한다.
- [x] mutation 결과와 오류를 stable imported-link 계약으로 매핑한다.
### Excluded
- [x] desktop import request/transport/controller 배선은 후속 태스크로 넘긴다.
- [x] import operation schema와 picker/object/metadata 저장은 변경하지 않는다.
- [x] 사용자 UI는 변경하지 않는다.

## 4. Functional Units
### Functional Unit 1
- [x] constructor 입력은 mutation runtime과 operation context이며 환경 값을 읽지 않는다.
- [x] workspace/document/asset/label을 revision command에 전달한다.
- [x] fresh는 `Linked`, replay/no-change는 `AlreadyLinked`를 반환한다.
### Functional Unit 2
- [x] stale current는 `CurrentConflict`로 반환하고 history/association을 바꾸지 않는다.
- [x] recovery와 operation conflict를 서로 다른 stable code로 보존한다.
- [x] legacy, corrupt, missing 데이터를 명시적으로 매핑한다.
### Functional Unit 3
- [x] fresh와 same-operation replay가 history 2개만 유지하는 통합 테스트를 작성한다.
- [x] stale operation 무변경과 association projection readback을 검증한다.

## 5. Architecture Notes
- [x] adapter 계층만 구현을 소유하고 domain/usecase는 로컬 파일시스템을 모른다.
- [x] 의존 방향은 adapter -> usecase/domain/port이다.
- [x] operation context는 생성자 인자로 명시적으로 전달한다.
- [x] 전역 상태와 숨겨진 I/O/설정 조회를 추가하지 않는다.

## 6. Configuration Rules
- [x] 새 환경 변수와 외부 config를 추가하지 않는다.
- [x] app-data root와 body policy는 mutation runtime 생성 시 전달한다.
- [x] 실행 중 설정 변경을 허용하지 않는다.
- [x] 테스트는 temp root와 명시적 policy를 사용한다.

## 7. Logging Requirements
### Product Log
- [x] adapter 중복 로그를 추가하지 않고 revision mutation의 안정적 이벤트를 사용한다.
- [x] 파일명, 경로, 본문, expected token을 기록하지 않는다.
### Field Debug Log
- [x] 추가하지 않는다.
### Development Log
- [x] 추가하지 않고 durable readback assertion으로 검증한다.

## 8. State Machine Requirements
- [x] 새 boolean 상태를 만들지 않고 기존 document mutation journal을 사용한다.
- [x] fresh/replayed/no-change와 conflict/recovery를 명시적으로 매핑한다.
- [x] 같은 operation context 재실행의 멱등성을 테스트한다.

## 9. TDD Plan
- [x] 새 adapter를 요구하는 통합 테스트를 먼저 작성한다.
- [x] module과 `CurrentConflict` variant 미존재 RED를 확인한다.
- [x] 최소 adapter와 오류 매핑을 구현한다.
- [x] fresh/replay/stale 테스트를 GREEN으로 만든다.
- [x] 기존 mutation 회귀와 format/check를 실행한다.

## 10. Implementation Checklist
- [x] 테스트와 imports를 먼저 추가한다.
- [x] port error vocabulary를 authoritative mutation에 맞게 확장한다.
- [x] local linker module과 crate export를 추가한다.
- [x] 결과 및 오류 매핑을 구현한다.
- [x] targeted tests와 desktop compile을 실행한다.

## 11. Validation Checklist
- [x] fresh link가 revision 2와 association projection을 만든다.
- [x] same operation replay가 revision을 중복 생성하지 않는다.
- [x] stale current가 durable state를 바꾸지 않는다.
- [x] Domain이 adapter에 의존하지 않는다.
- [x] 설정과 operation context가 명시적으로 전달된다.
- [x] 로그 정책을 위반하지 않는다.

## 12. Completion Report
- [x] `imported_asset_document_link.rs` 오류 계약, `local_imported_asset_document_revision_linker.rs`, adapter export와 local mutation 통합 테스트를 변경했다.
- [x] RED는 adapter module과 `CurrentConflict` 미존재로 확인했다. GREEN은 local mutation/adapter 통합 테스트 6개와 import usecase 회귀 5개 통과로 확인했다.
- [x] desktop binary check, `cargo fmt --all -- --check`, `git diff --check`가 통과했다.
- [x] desktop import DTO가 아직 operation ID와 expected-current를 전달하지 않으며 runtime은 아직 compatibility adapter를 사용한다.

## 13. Next Task Decision Hook
- [x] plan 목표에 아직 도달하지 않았음을 확인한다.
- [x] desktop import request에 operation ID와 expected-current를 추가하고 adapter를 배선하는 Task 057을 선택한다.
- [x] 후속 태스크를 기능 2~3개로 제한하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] `.tasks/plan.md` 최종 목표에 도달했다.
- [ ] 데이터 손실 정책에 사용자 결정이 필요하다.
- [ ] 외부 권한/비밀값이 필요하다.
- [ ] 테스트 환경이 없다.
- [ ] AGENTS와 충돌한다.
