# Task 051. Durable attachment projection exact replacement

## 1. Task Purpose

- [x] Task 050의 full-set projection port를 local filesystem adapter로 구현한다.
- [x] Revision-tagged `Applying -> Ready` marker와 idempotent reconcile로 link/unlink 중간 실패를 재시도 가능하게 만든다.
- [x] 같은 revision 재시작은 중복/충돌 없이 수렴하고 stale revision은 최신 projection을 덮어쓰지 못하게 한다.

## 2. Current Context

- [x] Task 050은 Known full set, revision number, LegacyUnknown 보존 계약을 완성했다.
- [x] 기존 durable association catalog는 asset-document 개별 link 파일만 저장하고 document projection revision을 모른다.
- [x] 여러 association 변경 도중 실패하면 catalog 일부만 새 snapshot을 반영할 수 있다.
- [x] Runtime과 startup repair 연결은 durable adapter 자체의 실패 복구 계약이 검증된 뒤 수행해야 한다.

## 3. Scope

### Included

- [x] Document별 revision/full-set/state를 가진 durable projection marker serializer를 구현한다.
- [x] 기존 association 집합을 desired full set으로 remove/relabel/link하는 idempotent reconcile을 구현한다.
- [x] Restart idempotency, stale conflict, relabel/remove, partial failure resume, corrupted marker를 integration test한다.

### Excluded

- [x] Mutation runtime 조립과 startup scan/recovery는 후속 태스크로 넘긴다.
- [x] Asset object 존재/metadata 검증은 다루지 않는다.
- [x] Tauri/client/UI 연결은 다루지 않는다.

## 4. Functional Units

### Functional Unit 1

- [x] Marker는 schema version, Applying/Ready state, revision number, 정렬된 asset ID/label 전체 집합을 저장한다.
- [x] Marker는 document/workspace를 opaque encoded directory로 격리하고 atomic text write를 사용한다.
- [x] Invalid schema/state/revision/reference는 CorruptedProjection으로 반환한다.

### Functional Unit 2

- [x] 새 revision은 Applying marker를 먼저 저장한 뒤 catalog를 desired full set으로 reconcile하고 Ready marker를 마지막에 저장한다.
- [x] Remove, label change, link를 멱등하게 수행하고 shared asset object는 삭제하지 않는다.
- [x] 중간 실패 후 같은 request는 Applying marker를 읽고 남은 reconcile을 재개한다.

### Functional Unit 3

- [x] Ready marker와 catalog가 모두 같으면 AlreadyCurrent를 반환한다.
- [x] Ready marker와 catalog가 어긋나면 같은 request가 repair 후 Applied를 반환한다.
- [x] 더 낮은 revision 또는 같은 revision의 다른 full set은 Conflict로 거부한다.

## 5. Architecture Notes

- [x] 변경 계층은 infrastructure adapter와 adapter integration test다.
- [x] Adapter는 Task 050 port를 구현하고 usecase/domain을 import해 규칙을 복제하지 않는다.
- [x] Filesystem과 serializer는 adapter 내부에만 존재한다.
- [x] Association catalog의 공개 port를 통해 link/unlink/list를 수행한다.
- [x] Marker는 infrastructure schema이며 domain/version store에 누출하지 않는다.
- [x] Asset bytes/object storage를 변경하지 않는다.

## 6. Configuration Rules

- [x] Adapter는 constructor로 app-data root를 한 번 받는다.
- [x] 환경 변수와 외부 config를 읽지 않는다.
- [x] 최대 reference 수는 local catalog의 bounded query 한계와 일치하는 내부 불변 정책으로 고정하고 초과 입력을 거부한다.
- [x] Runtime 중 root 또는 policy를 변경하지 않는다.
- [x] 테스트는 임시 app-data root를 명시적으로 전달한다.
- [x] 외부 DB/서버가 필요하지 않다.

## 7. Logging Requirements

### Product Log

- [x] Adapter 내부 console 로그를 추가하지 않는다.
- [x] Marker에는 민감 로그가 아니라 복구에 필요한 projection state만 저장한다.
- [x] 문서 body/path/제목과 파일 content를 저장하지 않는다.

### Field Debug Log

- [x] 새 Field Debug Log를 추가하지 않는다.
- [x] 향후 진단은 state/revision/count와 masked scope만 허용한다.

### Development Log

- [x] Failure injection 결과는 filesystem readback assertion으로 검증한다.
- [x] Production 기본 출력에 개발 로그를 포함하지 않는다.

## 8. State Machine Requirements

- [x] Marker state를 Applying과 Ready로 명시한다.
- [x] `Absent/Ready(old) -> Applying(new) -> Ready(new)` 전이를 구현한다.
- [x] `Applying(same) -> Ready(same)` resume을 허용한다.
- [x] Stale revision과 same-revision/different-payload를 Conflict 종료로 처리한다.
- [x] Catalog 또는 marker write 실패는 StorageUnavailable이며 Applying marker가 복구 근거가 된다.
- [x] Corrupted marker는 자동 빈 상태로 대체하지 않는다.

## 9. TDD Plan

- [x] 존재하지 않는 adapter를 참조하는 integration RED를 먼저 작성한다.
- [x] Initial apply/restart AlreadyCurrent/readback test를 작성한다.
- [x] Relabel/remove/full set replacement와 stale conflict test를 작성한다.
- [x] Link write failure 뒤 same request resume test를 작성한다.
- [x] Corrupted marker가 catalog mutation 전에 거부되는 test를 작성한다.
- [x] Existing durable association catalog 회귀를 실행한다.

## 10. Implementation Checklist

- [x] Integration test와 failure fixture를 먼저 작성하고 RED를 확인한다.
- [x] Marker path/schema/state codec를 구현한다.
- [x] Request/marker revision 및 payload guard를 구현한다.
- [x] Current-vs-desired exact reconciliation을 구현한다.
- [x] Applying/Ready atomic writes와 resume을 구현한다.
- [x] Port implementation과 module export를 추가한다.
- [x] Targeted/regression/format/diff checks를 실행한다.

## 11. Validation Checklist

- [x] Initial apply가 정확한 association set을 만든다.
- [x] Restart same request가 AlreadyCurrent이며 파일을 중복 생성하지 않는다.
- [x] Relabel/remove/link가 exact desired set으로 수렴한다.
- [x] Stale revision이 current association을 바꾸지 않는다.
- [x] Partial failure same request가 Ready로 복구된다.
- [x] Corrupted marker가 association을 삭제하거나 빈 상태로 덮어쓰지 않는다.
- [x] Shared asset object storage를 건드리지 않는다.
- [x] Filesystem I/O가 adapter 밖으로 누출되지 않는다.

## 12. Completion Report

- [x] `local_current_document_attachment_projection.rs`와 integration test를 추가하고 adapter module을 export했다. Marker schema는 version/state/revision/sorted references를 JSON으로 저장한다.
- [x] 존재하지 않는 adapter import RED를 확인한 뒤 `Absent/Ready(old) -> Applying(new) -> Ready(new)`와 `Applying(same) -> Ready(same)` 최소 구현으로 4개 integration test를 GREEN으로 전환했다.
- [x] Initial full-set apply 뒤 재시작 same request가 `AlreadyCurrent`이고, newer request가 remove/relabel/link를 정확히 적용하며 stale request는 Conflict로 association을 바꾸지 않음을 검증했다.
- [x] Asset association directory를 파일로 막아 Applying marker 이후 catalog write를 실패시킨 뒤 blocker 제거/restart/same request로 Ready와 exact desired set에 수렴함을 검증했다.
- [x] Corrupted marker는 catalog mutation 전에 CorruptedProjection으로 중단되고 기존 association을 보존함을 검증했다.
- [x] durable catalog, Task 050 port/usecase, adapter check, format/diff 회귀가 통과했다.
- [x] 후속 태스크는 local mutation runtime에서 primary revision commit 뒤 이 projection을 실행하고, projection failure의 same-operation replay repair를 검증한다. Startup 전체 scan은 그 다음 범위로 남긴다.

## 13. Next Task Decision Hook

- [x] `.tasks/plan.md` 최종 목표 도달 여부를 확인한다.
- [x] 미달성이면 mutation runtime에 projection을 연결하고 replay repair를 검증한다.
- [x] Task 051 실제 결과 기준 다음 기능 2~3개만 선택한다.
- [x] `AGENTS.md`와 충돌하지 않는지 확인한다.
- [x] 다음 번호 task를 생성하고 즉시 실행한다.

## 14. Stop Conditions

- [ ] `.tasks/plan.md` 최종 목표에 도달했다.
- [ ] Existing catalog cannot support idempotent reconciliation without destructive migration.
- [ ] 사용자 변경을 되돌려야 한다.
- [ ] 외부 권한 또는 비밀값이 필요하다.
- [ ] 테스트 환경이 없어 검증할 수 없다.
- [ ] `AGENTS.md`와 충돌한다.
