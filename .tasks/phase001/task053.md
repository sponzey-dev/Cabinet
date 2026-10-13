# Task 053. Desktop attachment revision command boundary

## 1. Task Purpose

- [x] Local authoritative attachment mutation runtime을 호출하는 desktop command boundary를 정의한다.
- [x] Link/unlink 입력에 operation ID와 expected current version token을 필수로 받아 stale overwrite를 차단한다.
- [x] 내부 version ID/path를 응답에 노출하지 않고 revision label과 stable outcome/error만 반환한다.

## 2. Current Context

- [x] Task 052는 local revision, association projection, current document projection의 durable flow를 완성했다.
- [x] 기존 `DesktopDocumentAssetsRuntime.link/unlink`는 legacy catalog-only usecase를 호출하고 expected-current가 없다.
- [x] 기존 TS transport도 workspace/document/asset/label만 보내므로 route 교체 전에 새 command DTO 계약이 필요하다.
- [x] Existing asset metadata catalog can validate that a linked asset object is known before revision mutation.

## 3. Scope

### Included

- [x] Link/unlink tagged desktop request DTO와 공통 typed response를 정의한다.
- [x] Asset metadata 존재 검증 후 mutex로 보호된 local mutation runtime을 호출한다.
- [x] Fresh/Replayed/NoChange, stale, missing asset, recovery/storage/legacy 오류 mapping과 durable readback을 Rust integration test한다.

### Excluded

- [x] Existing Tauri handler name 교체와 TS transport/controller 변경은 다음 태스크로 넘긴다.
- [x] File picker/import operation과 revision commit 결합은 후속 태스크로 넘긴다.
- [x] Document inspector UI는 다루지 않는다.

## 4. Functional Units

### Functional Unit 1

- [x] Link request는 operation/workspace/document/expected-current/asset/label을 명시한다.
- [x] Unlink request는 label 없이 같은 identity/guard 필드를 명시한다.
- [x] Empty/invalid values는 durable write 전에 InvalidInput으로 거부한다.

### Functional Unit 2

- [x] Link는 metadata catalog에서 asset 존재를 확인한 뒤 authoritative mutation runtime을 호출한다.
- [x] Unlink는 authoritative snapshot transition을 기준으로 실행하고 asset object를 삭제하지 않는다.
- [x] Mutex poisoning은 storage/recovery error로 변환하고 panic하지 않는다.

### Functional Unit 3

- [x] Success는 outcome kind, delta, revision number만 반환한다.
- [x] Conflict/missing/recovery/storage/legacy를 stable public error code로 mapping한다.
- [x] Response serialization에 version token, snapshot ref, path, body, asset content를 포함하지 않는다.

## 5. Architecture Notes

- [x] Desktop boundary는 DTO mapping과 error translation만 수행한다.
- [x] Attachment transition/commit/projection 규칙은 adapter/usecase를 재사용한다.
- [x] Metadata/filesystem 접근은 adapter에 위임한다.
- [x] Tauri-specific state type을 library runtime 내부에 사용하지 않는다.
- [x] Runtime synchronization은 composition boundary에 둔다.
- [x] UI가 domain version ID를 해석하지 않게 opaque expected token만 입력으로 취급한다.

## 6. Configuration Rules

- [x] Constructor는 app-data root와 max body bytes를 한 번 받는다.
- [x] 환경 변수/설정 파일을 추가하지 않는다.
- [x] Body policy 검증 실패는 bootstrap error로 반환한다.
- [x] Runtime 중 root/policy를 변경하지 않는다.
- [x] 테스트는 temp root와 deterministic seed를 사용한다.
- [x] 외부 서버/CLI가 필요하지 않다.

## 7. Logging Requirements

### Product Log

- [x] Boundary 내부에 console log를 추가하지 않는다.
- [x] Response/error에는 stable category만 포함한다.
- [x] Label/body/path/asset ID를 log event로 기록하지 않는다.

### Field Debug Log

- [x] 새 Field Debug Log를 추가하지 않는다.
- [x] 향후 진단은 outcome/revision/error category와 masked scope만 허용한다.

### Development Log

- [x] Serialization/readback test를 증거로 사용한다.
- [x] Production 기본 경로에 debug print를 추가하지 않는다.

## 8. State Machine Requirements

- [x] Boundary success는 Fresh/Replayed/NoChange를 구분한다.
- [x] RecoveryRequired를 retryable+repairRequired로 표시한다.
- [x] Conflict와 LegacyBaselineRequired를 일반 storage failure와 구분한다.
- [x] Mutex acquisition failure를 성공으로 위장하지 않는다.
- [x] Operation state는 durable journal/marker에 위임하고 boundary boolean으로 복제하지 않는다.
- [x] Same operation retry 결과를 Replayed로 유지한다.

## 9. TDD Plan

- [x] 존재하지 않는 desktop runtime/DTO를 참조하는 RED integration test를 먼저 작성한다.
- [x] Link Fresh/restart Replayed/history/catalog readback test를 작성한다.
- [x] Unlink와 NoChange output test를 작성한다.
- [x] Stale expected current와 missing asset no-write test를 작성한다.
- [x] Response JSON non-exposure/error mapping test를 작성한다.
- [x] Local mutation runtime 회귀를 실행한다.

## 10. Implementation Checklist

- [x] Rust desktop integration test를 먼저 추가하고 RED를 확인한다.
- [x] Request/response DTO와 serde 계약을 정의한다.
- [x] Desktop mutation runtime constructor를 구현한다.
- [x] Metadata validation과 local runtime 호출을 연결한다.
- [x] Outcome/delta/error mapper를 구현한다.
- [x] Stable public error code와 retry/repair flags를 정의한다.
- [x] Targeted/regression/format/diff checks를 실행한다.

## 11. Validation Checklist

- [x] Link/unlink가 revision/history/catalog를 함께 변경한다.
- [x] Same operation retry가 revision을 중복 생성하지 않는다.
- [x] Stale expected current가 어떤 projection도 덮어쓰지 않는다.
- [x] Missing asset가 history를 만들지 않는다.
- [x] Response JSON에 internal version/snapshot/path/body가 없다.
- [x] RecoveryRequired가 사용자 후속 action 가능 상태로 전달된다.
- [x] External I/O는 adapter 경계에만 있다.
- [x] Runtime env를 읽거나 변경하지 않는다.

## 12. Completion Report

- [x] `apps/desktop/src-tauri/src/lib.rs`에 `DesktopDocumentAttachmentMutationRuntime`, tagged Link/Unlink request DTO, 공통 response/error mapper를 추가하고 별도 integration test를 작성했다.
- [x] 존재하지 않는 runtime/DTO import RED를 확인한 뒤 metadata validation, mutex-protected local runtime call, outcome/delta/revision mapping 최소 구현으로 3개 test를 GREEN으로 전환했다.
- [x] Link Fresh/restart Replayed가 history count 2와 exact association set을 유지하고 unlink가 revision 3을 만들되 asset metadata object는 삭제하지 않음을 검증했다.
- [x] Stale expected-current와 missing metadata asset은 새 revision을 만들지 않고 각각 stable conflict/not-found code를 반환함을 검증했다.
- [x] Success JSON에 version/snapshot/path/body가 포함되지 않고 revision number/outcome/delta만 노출됨을 검증했다.
- [x] Existing document assets, phase gate, local mutation runtime/usecase, desktop shell check, format/diff 회귀가 통과했다.
- [x] 후속 태스크는 Tauri `link_desktop_asset`/`unlink_desktop_asset` handler state를 새 runtime으로 교체하고 TS transport/controller가 current query + operation ID + expected token을 전달하게 한다.

## 13. Next Task Decision Hook

- [x] `.tasks/plan.md` 최종 목표 도달 여부를 확인한다.
- [x] 미달성이면 Tauri handler와 TS transport/controller를 새 command 계약으로 교체한다.
- [x] Task 053 실제 결과 기준 다음 기능 2~3개만 선택한다.
- [x] `AGENTS.md`와 충돌하지 않는지 확인한다.
- [x] 다음 번호 task를 생성하고 즉시 실행한다.

## 14. Stop Conditions

- [ ] `.tasks/plan.md` 최종 목표에 도달했다.
- [ ] Existing UI cannot provide an authoritative expected-current token.
- [ ] 사용자 변경을 되돌려야 한다.
- [ ] 외부 권한 또는 비밀값이 필요하다.
- [ ] 테스트 환경이 없어 검증할 수 없다.
- [ ] `AGENTS.md`와 충돌한다.
