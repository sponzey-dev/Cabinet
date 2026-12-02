# Task 058. Native revision-guarded asset import wiring

## 1. Task Purpose
- [x] Tauri file import command를 Task 056의 revision-backed linker에 연결한다.
- [x] object/metadata 저장 성공 후 문서 연결이 expected-current 기반 attachment-only revision으로 완료되게 한다.
- [x] 완료 후 stale import는 새 association/history를 만들지 않고 안정적 conflict로 실패한다.

## 2. Current Context
- [x] TS는 attachment operation ID와 expected-current token을 native payload에 보낸다.
- [x] Rust DTO는 아직 해당 필드를 역직렬화하지 않고 legacy association adapter를 사용한다.
- [x] 기존 direct runtime tests는 과거 fixture를 사용하므로 product command 전환과 분리해 보존한다.
- [x] production main은 startup에서 body/import 정책을 한 번 조립한다.

## 3. Scope
### Included
- [x] revision guard가 포함된 Tauri import DTO를 추가한다.
- [x] revisioned runtime path가 object/metadata pipeline에 local revision linker를 주입한다.
- [x] main command와 startup body policy를 revisioned path에 연결한다.
### Excluded
- [x] legacy direct runtime API 제거와 과거 fixture migration은 별도 정리 태스크로 넘긴다.
- [x] import operation repository schema 개편은 다루지 않는다.
- [x] document inspector UI는 후속 태스크다.

## 4. Functional Units
### Functional Unit 1
- [x] flat JSON DTO는 기존 safe file fields와 두 opaque guard를 받는다.
- [x] 빈 operation/token은 object write 전에 invalid input으로 실패한다.
- [x] token과 object path는 response에 포함하지 않는다.
### Functional Unit 2
- [x] revisioned runner는 imported asset link port로 `LocalImportedAssetDocumentRevisionLinker`를 주입한다.
- [x] fresh import는 metadata/object와 revision/association projection을 모두 완료한다.
- [x] same operation은 mutation journal 멱등성을 사용한다.
### Functional Unit 3
- [x] stale expected current는 second association/history를 만들지 않는다.
- [x] main command만 revisioned path를 사용하고 query/detail/preview는 영향을 받지 않는다.
- [x] startup policy는 composition root에서 명시적으로 전달한다.

## 5. Architecture Notes
- [x] main -> runtime -> import usecase -> imported-link port -> revision mutation 방향을 사용한다.
- [x] usecase는 Tauri DTO와 파일시스템 타입을 모른다.
- [x] legacy compatibility path는 product main에서 사용하지 않는다.
- [x] body policy와 app root는 startup에서 한 번만 주입한다.

## 6. Configuration Rules
- [x] 외부 설정 파일과 환경 변수를 추가하지 않는다.
- [x] body policy는 import runtime constructor에 명시적으로 전달한다.
- [x] 실행 중 설정 재조회/변경을 하지 않는다.
- [x] 테스트는 explicit policy를 사용한다.

## 7. Logging Requirements
### Product Log
- [x] 기존 import/revision 이벤트를 사용하고 중복 click 로그를 추가하지 않는다.
- [x] 파일명/path/token/body를 기록하지 않는다.
### Field Debug Log
- [x] 추가하지 않는다.
### Development Log
- [x] durable history/association readback으로 대체한다.

## 8. State Machine Requirements
- [x] import `PersistingMetadata -> Linking -> Completed | LinkFailed`를 유지한다.
- [x] linking side effect는 revision journal을 통해 Fresh/Replayed/Conflict/Recovery를 처리한다.
- [x] stale은 terminal failure이며 association write가 없다.

## 9. TDD Plan
- [x] revisioned DTO/method를 요구하는 native integration test를 먼저 작성한다.
- [x] type/method 미존재 RED를 확인했다.
- [x] DTO, policy constructor, generic linker runner를 최소 구현했다.
- [x] fresh/stale/history/association tests를 GREEN으로 만들었다.
- [x] TS contract, Rust targeted tests, binary check, format/build를 실행했다.

## 10. Implementation Checklist
- [x] test를 먼저 작성한다.
- [x] revisioned DTO와 runtime entrypoint를 추가한다.
- [x] common import execution을 narrow linker generic helper로 추출한다.
- [x] main command와 startup constructor를 교체한다.
- [x] response safety와 compile 회귀를 검증한다.

## 11. Validation Checklist
- [x] fresh import가 revision 2와 association 1개를 만든다.
- [x] stale second import가 history 2와 association 1개를 유지한다.
- [x] product command가 legacy direct association path를 호출하지 않는다.
- [x] 외부 I/O는 adapters에만 있다.
- [x] 설정이 명시적으로 전달된다.
- [x] 내부 token/path가 response에 없다.

## 12. Completion Report
- [x] `lib.rs`에 flat revision-guard DTO, explicit body-policy constructor, generic link-port runner와 revisioned entrypoint를 추가하고 `main.rs` product command를 전환했다.
- [x] RED는 DTO/method 미존재로 확인했다. 초기 fixture는 authoritative version이 없어 정상적으로 `not_found`가 발생했으며 fixture를 version/pointer/current projection seed로 수정한 뒤 GREEN을 확인했다.
- [x] native import tests 7개, attachment mutation tests 3개, packaged UI contract 13개와 TS guard tests 23개가 통과했다.
- [x] desktop binary check, desktop asset build, cargo format, diff check가 통과했다.
- [x] stale conflict 후 저장된 무참조 object/metadata의 orphan reconciliation과 비동기 status에서 세부 recovery code를 보존하는 작업은 남아 있다.

## 13. Next Task Decision Hook
- [x] plan 목표에 아직 도달하지 않았음을 확인한다.
- [x] import 완료 후 document history/diff invalidation과 inspector attachment UI를 다음 우선순위로 평가한다.
- [x] Task 059를 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] plan 최종 목표에 도달했다.
- [ ] 사용자 결정이 필요한 migration 정책이 발생했다.
- [ ] 외부 권한/비밀값이 필요하다.
- [ ] 테스트 환경이 없다.
- [ ] AGENTS와 충돌한다.
