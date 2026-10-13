# Task 052. Attachment projection in local mutation runtime

## 1. Task Purpose

- [x] Local attachment mutation runtime의 primary revision commit 뒤 Task 050/051 association projection을 실행한다.
- [x] 사용자 첨부 목록이 authoritative current version과 같은 full set/revision으로 수렴하게 한다.
- [x] Projection 중간 실패 후 같은 operation replay가 새 revision 없이 projection을 복구하게 한다.

## 2. Current Context

- [x] Task 049 runtime은 revision/pointer/journal/current document projection까지 연결했다.
- [x] Task 051 adapter는 Applying marker 기반 exact replacement와 restart resume을 제공한다.
- [x] 두 구현이 아직 조립되지 않아 attachment revision 성공 후 기존 asset 메뉴의 association 목록이 갱신되지 않는다.
- [x] Startup 전체 scan은 operation-triggered replay가 검증된 뒤 별도 태스크로 다룬다.

## 3. Scope

### Included

- [x] Runtime constructor에 local current attachment projection adapter를 조립한다.
- [x] Commit/readback 뒤 attachment projection usecase를 current document projection보다 먼저 실행한다.
- [x] Link/unlink/restart replay와 projection failure/retry에서 catalog/history/pointer를 통합 검증한다.

### Excluded

- [x] App startup 시 모든 stale projection 자동 scan은 후속 태스크로 넘긴다.
- [x] 파일 import/object existence validation은 다루지 않는다.
- [x] Tauri/client/UI는 후속 태스크로 넘긴다.

## 4. Functional Units

### Functional Unit 1

- [x] Fresh/Replayed/NoChange 결과의 authoritative record를 attachment projection usecase에 전달한다.
- [x] Known full set은 association catalog를 replace하고 LegacyUnknown은 기존 association을 보존한다.
- [x] Attachment projection 성공 뒤 현재 문서 title/body/path projection을 수행한다.

### Functional Unit 2

- [x] Attachment projection storage/corruption/conflict는 runtime `RecoveryRequired`로 반환한다.
- [x] Primary commit 이후 실패는 pointer/history를 rollback하지 않는다.
- [x] Same operation retry는 journal replay 후 Applying marker를 resume하고 history를 중복 생성하지 않는다.

### Functional Unit 3

- [x] Link는 association을 추가하고 unlink는 target만 제거하며 다른/shared association을 보존한다.
- [x] Restart readback에서 version snapshot과 association 목록이 동일하다.
- [x] Current document user path가 projection recovery 뒤에도 유지된다.

## 5. Architecture Notes

- [x] Runtime은 usecase와 adapter 조립만 수행한다.
- [x] Full-set mapping 규칙은 ProjectCurrentDocumentAttachmentsUsecase를 재사용한다.
- [x] Filesystem/catalog 접근은 local projection adapter 내부에만 둔다.
- [x] Mutation usecase에 association catalog를 주입하지 않는다.
- [x] Primary commit과 projection의 실패 의미를 분리한다.
- [x] Tauri/framework type을 추가하지 않는다.

## 6. Configuration Rules

- [x] 기존 app-data root와 body policy 외 설정을 추가하지 않는다.
- [x] Root는 constructor에서 한 번 전달하고 runtime 중 변경하지 않는다.
- [x] 환경 변수와 설정 파일을 읽지 않는다.
- [x] 테스트는 임시 app-data root만 사용한다.
- [x] 외부 서비스/CLI가 필요하지 않다.
- [x] Projection adapter는 명시적 field dependency로 보관한다.

## 7. Logging Requirements

### Product Log

- [x] 새 console/product log를 runtime에 추가하지 않는다.
- [x] 후속 command adapter가 RecoveryRequired와 stable operation result만 기록하게 한다.
- [x] Label/path/body/asset ID 원문을 로그에 남기지 않는다.

### Field Debug Log

- [x] 새 Field Debug Log를 추가하지 않는다.
- [x] 향후 diagnostic에는 projection state/revision/count만 허용한다.

### Development Log

- [x] Integration test readback을 로그 대신 증거로 사용한다.
- [x] Production 기본 경로에 debug print를 추가하지 않는다.

## 8. State Machine Requirements

- [x] Runtime 순서를 PrimaryCommitted -> Associating(Applying) -> Ready -> CurrentProjecting -> Completed로 유지한다.
- [x] Association failure는 RecoveryRequired이며 same operation retry를 허용한다.
- [x] Replayed result가 projection 완료를 의미한다고 가정하지 않는다.
- [x] LegacyPreserved는 destructive empty replacement 없이 다음 projection으로 진행한다.
- [x] Boolean flag 조합을 추가하지 않는다.
- [x] State evidence는 durable operation journal과 projection marker에 남는다.

## 9. TDD Plan

- [x] Existing runtime에서 association이 갱신되지 않는 failing integration test를 먼저 작성한다.
- [x] Link/restart replay catalog readback test를 작성한다.
- [x] Unlink/other-reference preservation test를 작성한다.
- [x] Applying marker failure 후 same operation resume/no duplicate history test를 작성한다.
- [x] LegacyUnknown 기존 association 보존 회귀를 유지한다.
- [x] Task 049와 Task 051 회귀를 실행한다.

## 10. Implementation Checklist

- [x] Runtime projection integration tests를 먼저 추가하고 실패를 확인한다.
- [x] Runtime에 attachment projection field를 추가한다.
- [x] Authoritative record를 attachment projection usecase에 전달한다.
- [x] Error를 RecoveryRequired로 mapping한다.
- [x] Current document projection 순서를 유지한다.
- [x] Failure/restart tests를 GREEN으로 전환한다.
- [x] Targeted/regression/format/diff checks를 실행한다.

## 11. Validation Checklist

- [x] Link/unlink revision과 catalog full set이 일치한다.
- [x] Restart same operation이 history를 중복 생성하지 않는다.
- [x] Partial projection failure가 성공으로 반환되지 않는다.
- [x] Same operation retry가 association marker/catalog를 복구한다.
- [x] Other/shared asset association은 삭제되지 않는다.
- [x] Current pointer/version/current document path가 일관된다.
- [x] LegacyUnknown을 empty로 projection하지 않는다.
- [x] External I/O는 adapter 경계에만 있다.

## 12. Completion Report

- [x] `LocalMutateDocumentAttachmentsRuntime`에 `LocalCurrentDocumentAttachmentProjection`을 field dependency로 조립하고 authoritative record readback 뒤 `ProjectCurrentDocumentAttachmentsUsecase`를 실행하도록 변경했다.
- [x] 기존 runtime test를 association catalog까지 확장해 link/unlink가 빈 목록으로 남고 blocked association 경로가 잘못 성공하는 3개 RED를 확인한 뒤 최소 조립으로 5개 test를 GREEN으로 전환했다.
- [x] Link/restart replay와 unlink에서 version snapshot과 catalog full set이 같고 다른 attachment가 보존되며 history가 중복되지 않음을 검증했다.
- [x] Applying marker 이후 catalog write failure는 RecoveryRequired이고, blocker 제거 후 same operation Replayed가 history count 2를 유지한 채 association/current projection을 복구함을 검증했다.
- [x] Stale/LegacyUnknown 무변경, current path 보존, current projection failure replay 회귀를 유지했다.
- [x] Task 049/050/051, create/update runtime, adapter check, format/diff checks가 통과했다.
- [x] 다음 태스크는 기존 desktop asset link/unlink command가 legacy association-only usecase를 호출하는 경로를 authoritative revision runtime으로 교체한다. Startup 전체 scan은 command operation identity와 expected-current가 연결된 뒤 수행한다.

## 13. Next Task Decision Hook

- [x] `.tasks/plan.md` 최종 목표 도달 여부를 확인한다.
- [x] 미달성이면 startup projection reconciliation 또는 desktop command 연결 중 선행 의존성을 평가한다.
- [x] Task 052 실제 결과 기준 다음 기능 2~3개만 선택한다.
- [x] `AGENTS.md`와 충돌하지 않는지 확인한다.
- [x] 다음 번호 task를 생성하고 즉시 실행한다.

## 14. Stop Conditions

- [ ] `.tasks/plan.md` 최종 목표에 도달했다.
- [ ] Runtime cannot distinguish primary commit from projection failure.
- [ ] 사용자 변경을 되돌려야 한다.
- [ ] 외부 권한 또는 비밀값이 필요하다.
- [ ] 테스트 환경이 없어 검증할 수 없다.
- [ ] `AGENTS.md`와 충돌한다.
