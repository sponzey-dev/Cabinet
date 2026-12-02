# Task 072. Authoritative restore local runtime and native command

## 1. Task Purpose
- [x] Task 071의 restore usecase를 local adapter와 macOS native command에 연결한다.
- [x] client-generated restored version ID/snapshot reference를 제품 경계에서 제거한다.
- [x] 완료 후 restore command는 expected-current CAS로 새 authoritative revision을 만들고 current body/attachment projection을 갱신해야 한다.

## 2. Current Context
- [x] authoritative preview는 target과 native pointer-derived expected-current를 반환한다.
- [x] core restore usecase는 internal metadata, journal replay, guarded commit을 지원한다.
- [x] native restore branch는 legacy authoring store와 client-provided restored identity를 사용한다.
- [x] current revision과 attachment projection writer는 이미 revision guard를 제공한다.

## 3. Scope
### Included
- [x] `LocalRestoreDocumentRevisionRuntime`을 만들고 guarded commit/journal/metadata를 조립한다.
- [x] restore 후 current document와 attachment association projection을 authoritative revision으로 갱신한다.
- [x] native/client restore request에서 restored version ID와 snapshot reference를 제거하고 stable response/error를 연결한다.
### Excluded
- [x] search/link/graph projection fanout과 startup recovery UI는 후속 태스크로 넘긴다.
- [x] missing target asset apply block은 후속 태스크로 넘긴다.
- [x] rich restore dialog UI는 후속 태스크로 넘긴다.

## 4. Functional Units
### Functional Unit 1
- [x] local runtime은 target snapshot과 expected-current를 usecase에 전달한다.
- [x] commit 성공 후 committed record를 읽어 current body/title/path projection을 갱신한다.
- [x] Known attachment state는 association projection으로 교체하고 LegacyUnknown은 현재 관계를 보존한다.
### Functional Unit 2
- [x] native request는 operation/workspace/document/target/expected-current/author/summary만 받는다.
- [x] native response는 adapter가 생성한 restored/current version token과 revision number를 반환한다.
- [x] invalid/not-found/conflict/storage/recovery-required를 stable safe error로 mapping한다.
### Functional Unit 3
- [x] client contract와 Tauri transport에서 restoredVersionId/restoredSnapshotRef를 제거한다.
- [x] desktop entry는 bootstrap UUID로 operation ID만 만들고 preview response의 expected-current만 보낸다.
- [x] stale conflict에서 current/readback/history가 바뀌지 않는 통합 테스트를 추가한다.

## 5. Architecture Notes
- [x] local adapter만 filesystem/metadata implementation을 조립한다.
- [x] native runtime은 usecase 규칙을 재구현하지 않고 DTO mapping과 projection event 발행만 수행한다.
- [x] client/UI는 internal version metadata를 생성하지 않는다.
- [x] dependency는 native/client adapter에서 usecase/domain 방향으로 향한다.

## 6. Configuration Rules
- [x] 기존 body policy와 app data root를 constructor에서 한 번만 받는다.
- [x] 환경 변수, 외부 설정 파일, runtime 설정 변경을 추가하지 않는다.
- [x] local 기본 store 경로는 기존 authoritative constants를 재사용한다.

## 7. Logging Requirements
### Product Log
- [x] restore 성공/충돌/recovery-required만 안정적 event/error code로 기록할 수 있는 결과를 보존한다.
- [x] 본문, 첨부 label, 경로, raw snapshot reference를 기록하지 않는다.
### Field Debug Log
- [x] 추가하지 않는다.
### Development Log
- [x] adapter call order는 테스트 assertion으로 검증한다.

## 8. State Machine Requirements
- [x] journal의 Claimed/Committed/Failed와 response의 Completed/Conflict/RecoveryRequired를 명시적으로 mapping한다.
- [x] projection 실패를 성공으로 숨기지 않고 RecoveryRequired로 반환한다.
- [x] boolean 조합으로 restore 상태를 표현하지 않는다.

## 9. TDD Plan
- [x] local runtime 정상 restore/restart/body/attachment projection RED 테스트를 먼저 작성한다.
- [x] stale expected-current 무변경 및 동일 operation replay 테스트를 먼저 작성한다.
- [x] native request identity 제거와 response/error mapping RED 테스트를 먼저 작성한다.
- [x] client transport/entry에서 internal metadata 제거 계약 테스트를 먼저 작성한다.

## 10. Implementation Checklist
- [x] adapter/native/client RED 테스트를 추가한다.
- [x] local restore runtime과 module export를 구현한다.
- [x] native runtime state/request/response/error mapping을 교체한다.
- [x] client-core command와 Tauri transport/desktop entry를 정리한다.
- [x] projection event와 history refresh를 기존 경계에 연결한다.
- [x] Rust/Node/build/diff 검증을 실행한다.

## 11. Validation Checklist
- [x] client request에 restored version ID와 snapshot reference가 없다.
- [x] expected-current는 preview response에서 유래하고 CAS guard로 사용된다.
- [x] restore가 과거 version을 덮어쓰지 않고 새 revision을 추가한다.
- [x] stale restore는 current/history/attachment를 변경하지 않는다.
- [x] Known/LegacyUnknown attachment semantics가 유지된다.
- [x] projection 실패는 RecoveryRequired로 노출된다.
- [x] raw internal identity가 visible/aria/log surface에 노출되지 않는다.

## 12. Completion Report
- [x] 변경 파일과 native/client 계약을 기록한다.
- [x] RED/GREEN 테스트 결과를 기록한다.
- [x] restart/readback/attachment projection 검증을 기록한다.
- [x] 남은 projection fanout/recovery/missing asset 범위를 기록한다.

### Verified Result

- [x] RED: local restore runtime module 부재, native operation ID 부재, client metadata 제거 계약 실패를 확인했다.
- [x] GREEN: LocalRestoreDocumentRevisionRuntime이 guarded commit 뒤 current body와 attachment projection을 갱신한다.
- [x] native/client request는 operation ID와 preview-derived expected-current만 받고 version/snapshot identity를 받지 않는다.
- [x] restore 성공은 authoritative projection work 3건을 enqueue하고 stale restore는 version conflict로 무변경 처리한다.
- [x] 검증: local restore 2/2, attachment runtime 6/6, native authoring 13/13, Node 계약 18/18, desktop asset build 통과.
- [x] git diff --check가 통과했다.
- [x] 남은 범위: known target의 missing asset 사전 차단, projection failure recovery 상태와 UI action을 완성해야 한다.

## 13. Next Task Decision Hook
- [x] `.tasks/plan.md` Phase 4 완료 여부를 확인한다.
- [x] 미달성이면 missing asset block과 restore projection recovery를 다음 태스크로 정의한다.
- [x] 다음 태스크를 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] local guarded commit과 projection writer를 안전하게 조립할 수 없다.
- [ ] native/client contract 변경이 기존 저장 흐름과 양립하지 않는다.
- [ ] 테스트 환경이 없다.
- [ ] AGENTS와 충돌한다.

