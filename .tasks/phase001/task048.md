# Task 048. Authoritative attachment revision commit usecase

## 1. Task Purpose

- [x] Link/relabel/unlink를 본문과 첨부 snapshot을 가진 authoritative 문서 revision으로 commit한다.
- [x] expected-current, operation identity, journal replay로 stale overwrite와 중복 revision을 방지한다.
- [x] LegacyUnknown을 빈 목록으로 commit하지 않고 별도 migration 필요 오류로 보존한다.

## 2. Current Context

- [x] Task 047이 attachment snapshot의 순수 mutation/delta 규칙을 완성했다.
- [x] Create/update revision은 guarded commit, metadata source, operation journal 패턴을 사용한다.
- [x] 기존 asset link/unlink는 association catalog만 변경해 문서 history를 만들지 않는다.
- [x] Runtime/catalog projection은 usecase 계약 완료 후 별도 태스크로 연결해야 한다.

## 3. Scope

### Included

- [x] Link/relabel/unlink 입력을 typed mutation으로 검증하고 expected committed record를 읽는다.
- [x] 변경은 body 보존 + Known attachment snapshot으로 새 revision을 guarded commit한다.
- [x] 동일 operation replay, no-op, stale no-op, legacy unknown, storage/commit 오류를 typed 결과로 검증한다.

### Excluded

- [x] Association catalog projection과 asset object validation은 후속 태스크로 넘긴다.
- [x] Desktop Tauri/client/UI 연결은 후속 태스크로 넘긴다.
- [x] LegacyUnknown baseline migration은 후속 태스크로 넘긴다.

## 4. Functional Units

### Functional Unit 1

- [x] Input은 operation/workspace/document/expected-current/asset/label/author/summary를 명시한다.
- [x] Link와 unlink는 각각 `LinkAsset`/`UnlinkAsset` operation kind를 가진다.
- [x] Expected immutable record의 body를 그대로 보존하고 Task 047 전이 결과만 snapshot에 반영한다.

### Functional Unit 2

- [x] 변경 결과는 internal metadata generator와 revision allocator로 새 record를 만든다.
- [x] Fingerprint는 body와 결과 attachment state를 포함한다.
- [x] Guarded commit과 journal이 Fresh/Replayed를 구분하고 operation ID 충돌을 거부한다.

### Functional Unit 3

- [x] 동일 link/없는 unlink는 pointer가 expected-current인지 확인한 뒤 NoChange를 반환한다.
- [x] NoChange는 새 metadata/version/history를 만들지 않는다.
- [x] LegacyUnknown은 `LegacyBaselineRequired`, missing record는 NotFound로 반환한다.

## 5. Architecture Notes

- [x] 변경 계층은 usecase와 usecase tests다.
- [x] Usecase는 committed reader, pointer, fingerprint, metadata, commit, journal ports에만 의존한다.
- [x] Filesystem/catalog/UI 접근을 추가하지 않는다.
- [x] Domain mutation 결과를 재사용하고 attachment 규칙을 복제하지 않는다.
- [x] Concrete adapter는 composition root에서 후속 연결한다.
- [x] 입력/출력은 framework DTO를 사용하지 않는다.

## 6. Configuration Rules

- [x] 환경 변수와 설정 파일을 추가하지 않는다.
- [x] metadata/fingerprint/clock/allocator를 명시적으로 주입한다.
- [x] runtime 중 설정 변경을 만들지 않는다.
- [x] body policy는 기존 committed record 검증 경계에 맡긴다.
- [x] 테스트는 deterministic fake를 주입한다.
- [x] 외부 서비스가 필요하지 않다.

## 7. Logging Requirements

### Product Log

- [x] usecase 내부 로그를 추가하지 않는다.
- [x] 후속 runtime이 delta kind와 stable error만 event로 변환하게 한다.
- [x] asset label/body/ID 원문을 로그에 남기지 않는다.

### Field Debug Log

- [x] 새 Field Debug Log를 추가하지 않는다.
- [x] fingerprint와 snapshot 원문 dump를 금지한다.

### Development Log

- [x] call ordering은 fake assertion으로 검증한다.
- [x] production console output을 추가하지 않는다.

## 8. State Machine Requirements

- [x] Operation은 unclaimed -> claimed -> committed | failed journal 상태를 따른다.
- [x] Fresh/Replayed/NoChange output을 명시적으로 구분한다.
- [x] LegacyBaselineRequired/NotFound/Conflict/RecoveryRequired를 success로 위장하지 않는다.
- [x] NoChange는 pointer guard 성공만 terminal success다.
- [x] commit side effect는 domain transition 결정 뒤 수행한다.
- [x] retry는 동일 operation identity와 fingerprint를 요구한다.

## 9. TDD Plan

- [x] Fresh link가 body를 보존하고 Known snapshot을 commit하는 RED를 작성한다.
- [x] Relabel/unlink와 operation kind 테스트를 작성한다.
- [x] NoChange/stale pointer/legacy unknown 테스트를 작성한다.
- [x] Same-operation replay와 identity conflict 테스트를 작성한다.
- [x] Commit/storage/recovery error mapping을 검증한다.
- [x] 최소 구현 후 update/create revision 회귀를 실행한다.

## 10. Implementation Checklist

- [x] Usecase test를 먼저 작성하고 RED를 확인한다.
- [x] Input/mutation/output/error 계약을 정의한다.
- [x] Expected record read와 domain transition을 연결한다.
- [x] Fingerprint/identity/replay를 연결한다.
- [x] Metadata와 guarded commit을 연결한다.
- [x] NoChange pointer guard를 구현한다.
- [x] Module export와 stable error code를 추가한다.
- [x] Targeted/regression/format checks를 실행한다.

## 11. Validation Checklist

- [x] Attachment change가 새 revision을 만든다.
- [x] Body와 다른 attachment references가 보존된다.
- [x] 동일 operation retry가 revision을 중복 생성하지 않는다.
- [x] Operation ID 재사용 충돌이 거부된다.
- [x] NoChange가 history를 늘리지 않는다.
- [x] Stale expected-current no-op가 성공하지 않는다.
- [x] LegacyUnknown이 Known empty로 변환되지 않는다.
- [x] 외부 I/O는 ports 뒤에 있다.

## 12. Completion Report

- [x] `cabinet-domain`의 attachment snapshot transition을 조합하는 `MutateDocumentAttachmentsUsecase`와 입력/출력/error 계약을 `crates/cabinet-usecases/src/mutate_document_attachments.rs`에 추가하고 module을 export했다.
- [x] 먼저 존재하지 않는 module을 참조하는 RED를 확인한 뒤 최소 구현으로 GREEN을 만들었고, `mutate_document_attachments_tests` 7개가 통과했다.
- [x] Fresh link/unlink는 기존 body와 다른 attachment를 보존한 새 revision을 만들고, no-op는 current pointer가 expected version일 때만 metadata/history 없이 성공함을 검증했다.
- [x] 동일 identity의 committed operation은 새 commit 없이 Replayed가 되고, 다른 identity의 operation ID 재사용은 OperationConflict, claimed operation은 RecoveryRequired가 됨을 검증했다.
- [x] `LegacyUnknown`은 `LegacyBaselineRequired`로 중단되어 Known empty로 손실 변환되지 않음을 검증했다.
- [x] `cargo test -p cabinet-usecases --test mutate_document_attachments_tests`, attachment domain, create/update revision 회귀, `cargo fmt --all`, `git diff --check`가 통과했다.
- [x] 다음 태스크는 local version store/pointer/metadata/commit/journal을 이 usecase에 조립한다. Association catalog projection은 primary revision commit 이후 별도 복구 가능한 단계로 분리한다.

## 13. Next Task Decision Hook

- [x] `.tasks/plan.md` 최종 목표 도달 여부를 확인한다.
- [x] 미달성이면 local runtime과 association projection 연결을 최우선으로 평가한다.
- [x] Task 048 실제 결과 기준 다음 기능 2~3개를 선택한다.
- [x] `AGENTS.md`와 충돌하지 않는지 확인한다.
- [x] 다음 번호 task를 생성하고 즉시 실행한다.

## 14. Stop Conditions

- [ ] `.tasks/plan.md` 최종 목표에 도달했다.
- [ ] 기존 commit/journal port로 idempotency를 표현할 수 없다.
- [ ] 사용자 변경을 되돌려야 한다.
- [ ] 외부 권한/비밀값이 필요하다.
- [ ] 테스트 환경이 없어 검증할 수 없다.
- [ ] `AGENTS.md`와 충돌한다.
