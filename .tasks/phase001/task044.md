# Task 044. Authoritative mutation projection fanout and recovery

## 1. Task Purpose

- [x] Authoritative create/update 뒤 home, link catalog, dependent reference, projection work를 갱신한다.
- [x] 첫 줄 제목 변경이 다른 UI에서 이전 제목으로 남지 않도록 `.tasks/plan.md`의 projection 일관성 목표에 기여한다.
- [x] Projection 실패를 저장 성공으로 숨기지 않고 동일 operation 재시도로 복구 가능하게 한다.

## 2. Current Context

- [x] Task 041 mutation이 immutable version, pointer, current projection까지만 갱신하던 상태를 확인했다.
- [x] Legacy desktop event sink가 legacy pointer root를 사용하는 경계를 확인했다.
- [x] Task 043 migration이 legacy 데이터를 authoritative roots로 옮기는 순서를 확인했다.
- [x] TypeScript 전환 전에 파생 projection 누락을 제거해야 함을 확인했다.

## 3. Scope

### Included

- [x] Authoritative pointer를 사용하는 document change sink를 조립했다.
- [x] Create/update 성공을 metadata를 포함한 typed document change event로 변환했다.
- [x] Home, link catalog, dependent fanout, projection work 및 recovery 재시도를 검증했다.

### Excluded

- [x] TypeScript transport/controller 전환은 Task 045로 넘겼다.
- [x] Projection worker 상태 알고리즘은 변경하지 않았다.
- [x] Restore/attachment mutation fanout은 후속 단계로 유지했다.

## 4. Functional Units

### Functional Unit 1

- [x] Create event는 workspace/document/version/title/hidden path를 current projection에서 읽는다.
- [x] Update event는 workspace/document/version과 최신 title/hidden path를 current projection에서 읽는다.
- [x] Client는 path/version/snapshot metadata를 제공하지 않는다.
- [x] Event 생성 실패는 primary commit 뒤 `DOCUMENT_REVISION_RECOVERY_REQUIRED`로 반환한다.

### Functional Unit 2

- [x] Sink는 authoritative pointer와 current document projection을 사용한다.
- [x] Home, catalog, dependent fanout, projection enqueue를 기존 usecase 순서로 실행한다.
- [x] 동일 operation 재실행은 이미 committed revision을 재사용하고 projection work 중복을 만들지 않는다.
- [x] Body/title/path를 로그나 command response에 노출하지 않는다.

### Functional Unit 3

- [x] Fanout 실패는 retryable/repair-required response로 반환한다.
- [x] 같은 operation 재시도는 새 history revision을 추가하지 않는다.
- [x] 성공 뒤 current/history/home/catalog/projection work가 같은 현재 revision으로 수렴한다.
- [x] 정상 mutation response 계약을 유지한다.

## 5. Architecture Notes

- [x] Domain/usecase mutation은 desktop UI에 의존하지 않는다.
- [x] Desktop adapter가 runtime 결과를 event와 projection ports에 연결한다.
- [x] Authoritative 저장소 존재 여부는 runtime composition 시 한 번 결정하고 version/pointer root를 함께 선택한다.
- [x] Filesystem 접근은 local/durable adapter 뒤에 유지했다.
- [x] Current record read는 `DocumentRepository` port를 사용한다.
- [x] Authoritative 저장소가 없는 legacy runtime 테스트는 기존 roots를 계속 사용한다.

## 6. Configuration Rules

- [x] App-data root와 body policy를 bootstrap 생성자에서 명시적으로 전달한다.
- [x] Command 실행 중 environment를 읽거나 변경하지 않는다.
- [x] Projection worker policy나 외부 설정 파일을 추가하지 않았다.
- [x] 테스트는 명시적인 temp root와 policy를 사용한다.
- [x] 외부 서비스 없이 검증했다.

## 7. Logging Requirements

### Product Log

- [x] 정상 저장마다 추가되는 로그를 만들지 않았다.
- [x] Failure response는 stable error code, retryable, repair-required만 반환한다.
- [x] Body/title/path/원문 event를 기록하지 않는다.

### Field Debug Log

- [x] 새 Field Debug Log를 추가하지 않았다.
- [x] 원문 event dump와 상시 활성화를 추가하지 않았다.
- [x] 기존 기본 비활성 정책을 유지했다.

### Development Log

- [x] Repository/readback assertion으로 검증했다.
- [x] Production print를 추가하지 않았다.
- [x] 임시 진단 출력은 최종 코드에 남기지 않았다.

## 8. State Machine Requirements

- [x] Primary commit 이후 fanout 성공은 completed response, 실패는 recovery-required response로 구분한다.
- [x] Retry는 같은 operation의 committed revision을 재사용한다.
- [x] 여러 boolean 대신 stable error category와 response flags를 사용한다.
- [x] Projection 실패 시 primary commit을 rollback하지 않는다.
- [x] Success, conflict, recovery-required terminal response를 테스트했다.

## 9. TDD Plan

- [x] Home/projection work 누락 RED를 먼저 확인했다.
- [x] Projection worker가 legacy root를 읽어 ready count가 0인 RED를 확인했다.
- [x] 제목 변경 뒤 catalog가 이전 제목을 유지하는 RED를 확인했다.
- [x] Authoritative pointer dependent fanout, blocked boundary recovery, same-operation retry를 검증했다.
- [x] Legacy authoring, query, migration, projection 회귀를 실행했다.
- [x] Binary check, rustfmt check, diff check를 실행했다.

## 10. Implementation Checklist

- [x] Desktop integration tests를 먼저 작성하고 실패를 확인했다.
- [x] Authoritative sink constructor와 current read 경계를 연결했다.
- [x] `DocumentUpdated`에 최신 title/path metadata를 추가했다.
- [x] Link catalog와 reference fanout이 update event를 처리하게 했다.
- [x] Projection runtime이 authoritative version/pointer roots를 한 쌍으로 선택하게 했다.
- [x] Fanout failure recovery 및 same-operation retry를 구현했다.
- [x] Targeted tests와 관련 회귀/check를 통과시켰다.

## 11. Validation Checklist

- [x] Create/update 후 home 제목이 첫 줄 제목과 일치한다.
- [x] Projection work가 authoritative version으로 enqueue되고 worker가 처리한다.
- [x] 제목 변경이 link catalog를 갱신하고 authoritative dependent 3건을 재색인한다.
- [x] Fanout failure는 success가 아니라 RecoveryRequired다.
- [x] Retry가 새 revision을 만들지 않는다.
- [x] Legacy authoring 경로와 기존 projection runtime 테스트가 유지된다.
- [x] Runtime 중간 environment 조회와 민감 로그가 없다.

## 12. Completion Report

- [x] 변경: authoritative event sink, projection root selection, update metadata event, catalog/dependent fanout을 구현했다.
- [x] 주요 파일: `apps/desktop/src-tauri/src/lib.rs`, `document_mutation_runtime_tests.rs`, document event/catalog/fanout usecase와 테스트를 수정했다.
- [x] RED: worker ready `0 != 6`, catalog title `Old title != New title` 실패를 각각 확인했다.
- [x] GREEN: mutation 7, authoring 12, query 4, migration 5, projection 3, 관련 usecase 14 테스트가 통과했다.
- [x] Check: desktop binary check, `cargo fmt --check`, `git diff --check`가 통과했다.
- [x] Recovery: blocked home projection 재시도 뒤 history 1건 유지와 최신 home title을 확인했다.
- [x] 잔여: TypeScript client가 아직 legacy command와 client-generated storage metadata를 사용한다.

## 13. Next Task Decision Hook

- [x] `.tasks/plan.md` 최종 목표에 아직 도달하지 않았음을 확인했다.
- [x] 가장 높은 다음 우선순위를 TypeScript mutation/query transport 전환으로 결정했다.
- [x] Client-generated path/version/snapshot 제거와 operation ID 재시도 보존을 우선한다.
- [x] UI save/readback 상태와 current/history query 전환을 함께 검증한다.
- [x] Task 045를 기능 3개 이하의 리뷰 가능한 범위로 생성한다.
- [x] `AGENTS.md`와 충돌이 없음을 확인했다.
- [x] Task 045 생성 후 즉시 실행을 시작한다.

## 14. Stop Conditions

- [ ] `.tasks/plan.md` 최종 목표에 도달했다.
- [ ] Primary commit rollback이 필요하다.
- [ ] Legacy data overwrite가 필요하다.
- [ ] 사용자 변경을 되돌려야 한다.
- [ ] `AGENTS.md`와 충돌한다.
- [ ] 외부 권한/비밀값이 필요하다.
- [ ] 안전한 검증이 불가능하다.
