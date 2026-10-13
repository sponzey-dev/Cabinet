# Task 033. Local create revision runtime and restart flow

## 1. Task Purpose

- [x] local create revision dependencies를 bootstrap에서 한 번 조립할 수 있는 runtime adapter를 제공한다.
- [x] `.tasks/plan.md` Phase 2의 clean workspace create, durable commit, restart idempotency를 실제 filesystem 경계에서 증명한다.
- [x] 완료 후 desktop transport가 단일 runtime command를 호출할 수 있는 경계가 준비되어야 한다.

## 2. Current Context

- [x] task031은 fake ports로 create revision usecase를 검증했다.
- [x] task032는 concrete local fingerprint/metadata/allocator를 구현했다.
- [x] allocator와 guarded commit은 같은 root의 독립 read handle과 write handle로 조립해야 한다.
- [x] 현재 desktop command는 기존 non-atomic create API를 사용한다.

## 3. Scope

### Included

- [x] app-data root와 immutable body policy로 local create revision runtime을 조립한다.
- [x] clean root create 후 pointer, snapshot, history, journal terminal 상태를 readback한다.
- [x] process-equivalent restart replay와 같은 operation의 changed payload conflict를 검증한다.

### Excluded

- [x] desktop/Tauri command를 변경하지 않는다.
- [x] current document projection이나 path/title/search를 생성하지 않는다.
- [x] update revision runtime을 구현하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2개 단위로만 구성한다.

### Functional Unit 1

- [x] runtime은 version store, current pointer, operation journal, fingerprint, metadata source, allocator, guarded commit을 조립한다.
- [x] app-data 하위 디렉터리는 runtime 내부 고정 기본값으로 자동 결정한다.
- [x] body policy는 constructor에서 받아 불변으로 보관한다.
- [x] execute는 create revision input과 typed output/error만 노출한다.

### Functional Unit 2

- [x] clean create는 revision 1, pointer, known-empty snapshot, history 1개, Committed journal을 남긴다.
- [x] runtime 재생성 후 같은 command는 같은 version/revision을 replay하고 history를 늘리지 않는다.
- [x] 같은 operation ID의 changed body는 conflict이며 pointer/history/snapshot을 변경하지 않는다.
- [x] restart는 환경 변수나 수동 설정 없이 같은 app-data root만 사용한다.

## 5. Architecture Notes

- [x] 변경 계층은 local adapter composition과 integration tests다.
- [x] runtime은 usecase를 호출할 뿐 도메인 규칙을 재구현하지 않는다.
- [x] filesystem은 local store/journal/pointer adapter에만 존재한다.
- [x] allocator는 cloned read handles, commit은 owned mutable handles를 사용한다.
- [x] typed input/output/error가 presentation 경계를 유지한다.
- [x] projection은 후속 task의 별도 port/usecase로 둔다.

## 6. Configuration Rules

- [x] app-data root와 body policy만 constructor 인자로 받는다.
- [x] 환경 변수는 읽지 않는다.
- [x] 하위 store 경로는 최초 execute에서 자동 생성된다.
- [x] runtime 중간에 root/body policy를 변경하지 않는다.
- [x] 외부 DB, Git CLI, Node.js, 별도 서버를 요구하지 않는다.
- [x] restart는 동일 constructor input만 사용한다.

## 7. Logging Requirements

### Product Log

- [x] 이 runtime slice에 logger를 추가하지 않는다.
- [x] usecase stable error/outcome을 상위 경계에 보존한다.
- [x] body/fingerprint/internal ID를 출력하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] 향후 recovery 진단은 operation state와 step만 허용한다.
- [x] 기본 비활성 정책을 유지한다.
- [x] filesystem path 원문을 기록하지 않는다.

### Development Log

- [x] integration assertion으로 durable state를 검증한다.
- [x] runtime print를 추가하지 않는다.
- [x] production 기본 경로에 개발 로그를 포함하지 않는다.

## 8. State Machine Requirements

- [x] runtime은 기존 generic revision mutation과 journal state를 재사용한다.
- [x] fresh create는 Claimed -> Committed로 종료한다.
- [x] restart replay는 Committed terminal result를 읽고 mutation을 건너뛴다.
- [x] changed payload는 terminal record를 덮어쓰지 않고 conflict다.
- [x] incomplete Claimed는 RecoveryRequired로 보존한다.
- [x] 별도 boolean progress state를 추가하지 않는다.

## 9. TDD Plan

- [x] clean create durable readback integration test를 먼저 작성한다.
- [x] restart replay가 history/pointer를 중복 변경하지 않는 테스트를 작성한다.
- [x] changed payload conflict 후 durable state 불변 테스트를 작성한다.
- [x] body policy failure가 store directory를 만들지 않는 테스트를 작성한다.
- [x] actual local adapters를 사용하고 외부 service는 사용하지 않는다.
- [x] RED 후 최소 runtime composition을 구현한다.
- [x] existing local flow/recovery/version tests를 회귀 실행한다.
- [x] source boundary와 diff 검증을 실행한다.
- [x] test temp root를 종료 시 정리한다.
- [x] 통과 후 composition naming과 root constants만 정리한다.

## 10. Implementation Checklist

- [x] local runtime integration test를 먼저 작성한다.
- [x] RED 결과를 기록한다.
- [x] runtime struct/new/execute를 구현한다.
- [x] store 하위 root와 cloned read handles를 조립한다.
- [x] clean create readback을 통과시킨다.
- [x] restart replay를 통과시킨다.
- [x] changed payload conflict 불변성을 통과시킨다.
- [x] invalid input no-write를 통과시킨다.
- [x] rustfmt/회귀/diff 검증을 실행한다.
- [x] completion evidence를 기록한다.

## 11. Validation Checklist

- [x] create 결과가 revision 1이다.
- [x] pointer와 history/snapshot version이 같다.
- [x] attachment state가 Known(empty)다.
- [x] journal이 Committed terminal state다.
- [x] restart replay가 같은 result를 반환한다.
- [x] replay 뒤 history entry는 1개다.
- [x] changed payload가 conflict이고 durable state가 불변이다.
- [x] invalid input이 filesystem mutation을 만들지 않는다.
- [x] runtime이 env/global singleton을 사용하지 않는다.
- [x] 관련 테스트가 모두 통과한다.

## 12. Completion Report

- [x] 구현한 runtime composition을 요약한다.
  - app-data root 아래 version/pointer/journal 경계를 자동 조립하고 local fingerprint/metadata/allocator/guarded commit을 create usecase에 주입한다.
  - allocator는 cloned read handles, commit은 runtime-owned mutable handles를 사용한다.
- [x] 생성/수정 파일을 기록한다.
  - 생성: `local_create_document_revision_runtime.rs`, restart integration test.
  - 수정: adapter module export와 `.tasks/task033.md`.
- [x] RED/GREEN과 회귀 결과를 기록한다.
  - RED: runtime module 부재로 compile failure했다.
  - GREEN: runtime integration 2 passed.
  - 회귀: local runtime/metadata/flow/recovery 9 passed, create/commit/metadata usecase 20 passed, adapter lib check 통과.
- [x] restart/readback/no-write 증거를 기록한다.
  - create 후 pointer/history/snapshot/journal이 같은 version revision 1을 가리켰다.
  - restart replay 뒤 history는 1개였고 changed payload conflict 뒤 body/pointer가 유지됐다.
  - invalid body는 app-data root 아래 어떤 store directory도 만들지 않았다.
- [x] desktop projection/update 잔여 위험을 기록한다.
  - runtime은 authoritative revision만 commit하며 current document/title/path/search/link/graph projection은 아직 생성하지 않는다.
  - desktop command는 아직 이 runtime을 호출하지 않고 update용 동일 경로도 없다.
- [x] 후속 태스크 범위를 기록한다.
  - task034는 expected-current snapshot을 읽어 attachment state를 보존하는 idempotent update revision usecase를 구현한다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표 도달 여부를 확인한다.
- [x] 미달성이면 update revision의 authoritative snapshot preservation을 평가한다.
- [x] 다음 기능을 2~3개 단위로 제한한다.
- [x] expected-current, attachment preservation, retry conflict를 포함한다.
- [x] presentation 변경 전 core/local E2E를 우선한다.
- [x] `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 파일명을 `task034.md`로 결정한다.
- [x] task033 완료 후 task034를 생성한다.
- [x] task034 생성 후 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] clean create가 durable readback과 일치하지 않으면 중지한다.
- [ ] restart replay가 revision을 중복 생성하면 중지한다.
- [ ] composition에 runtime env mutation이 필요하면 중지한다.
- [ ] 사용자 변경을 덮어써야 하면 중지한다.
- [ ] AGENTS 원칙과 충돌하면 중지한다.
- [ ] 외부 권한/비밀값/범위 밖 플랫폼 결정이 필요하면 중지한다.
