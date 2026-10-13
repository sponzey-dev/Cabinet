# Task 076. Startup restore projection recovery and authoritative convergence

## 1. Task Purpose
- [x] primary commit 뒤 중단된 restore projection을 앱 재시작 시 자동 복구한다.
- [x] `.tasks/plan.md` Phase 4의 startup recovery와 authoritative convergence 완료 기준을 구현한다.
- [x] 사용자가 복구 버튼을 누르지 않아도 현재 pointer, 문서 projection, 첨부 association, 파생 projection queue가 수렴한다.

## 2. Current Context
- [x] journal은 restore identity/result를 durable JSON으로 보존한다.
- [x] same-operation 수동 replay는 local projection을 복구할 수 있다.
- [x] startup의 committed restore journal 검색 누락을 확인했다.
- [x] Product Log는 primary commit과 recovery required를 구분한다.

## 3. Scope
### Included
- [x] local journal adapter에 bounded committed restore candidate 조회를 추가한다.
- [x] authoritative current와 일치하는 candidate만 current document/attachment projection으로 재생한다.
- [x] desktop authoring bootstrap이 recovery를 실행하고 파생 projection work를 idempotent하게 enqueue한다.
### Excluded
- [x] 모든 create/update journal의 범용 compaction은 후속 범위다.
- [x] 사용자용 recovery history 화면은 추가하지 않는다.
- [x] 외부 복구 서버나 background daemon은 추가하지 않는다.

## 4. Functional Units
### Functional Unit 1
- [x] journal scan은 schema를 구조적으로 파싱하고 restore+committed+result 존재 항목만 반환한다.
- [x] limit 1..1000을 강제하고 안정적인 순서로 반환한다.
- [x] 손상 record는 조용히 무시하지 않고 corrupted/storage error로 실패한다.
### Functional Unit 2
- [x] candidate version이 authoritative current와 같을 때만 projection을 갱신한다.
- [x] 더 오래된 restore result는 skip하고 현재를 되돌리지 않는다.
- [x] projection replay는 idempotent하며 새 revision/history를 만들지 않는다.
### Functional Unit 3
- [x] desktop bootstrap은 config/environment 재조회 없이 recovery runtime을 조립한다.
- [x] 복구된 current version의 search/link/graph projection work를 enqueue한다.
- [x] bootstrap 실패는 `DOCUMENT_RESTORE_STARTUP_RECOVERY_FAILED`로 반환한다.

## 5. Architecture Notes
- [x] JSON/filesystem scan은 local adapter에만 둔다.
- [x] candidate 선택과 projection orchestration은 명시적 local runtime 경계로 둔다.
- [x] domain/usecase는 Tauri나 filesystem path에 의존하지 않는다.
- [x] authoritative pointer를 선형화 기준으로 사용한다.

## 6. Configuration Rules
- [x] bootstrap scan limit은 안전 상한 1000으로 고정한다.
- [x] 환경 변수와 외부 설정 파일을 추가하지 않는다.
- [x] 실행 중 scan policy를 변경하지 않는다.

## 7. Logging Requirements
### Product Log
- [x] recovery 결과는 typed count/output과 stable startup code로만 외곽에 전달한다.
- [x] operation ID, 문서 본문, 파일명/path, asset label을 기록하지 않는다.
### Field Debug Log
- [x] 추가하지 않는다.
### Development Log
- [x] candidate/replay 횟수는 테스트 assertion으로 검증한다.

## 8. State Machine Requirements
- [x] scan 뒤 candidate별 replay를 수행하고 오류 시 즉시 typed failure로 종료한다.
- [x] stale candidate는 실패가 아니라 `skipped_stale_count`로 표현한다.
- [x] 일부 candidate 실패 시 전체 성공으로 보고하지 않는다.

## 9. TDD Plan
- [x] journal filter/order/limit/corruption RED 테스트를 먼저 작성한다.
- [x] projection failure 뒤 restart recovery와 no-new-history RED 테스트를 작성한다.
- [x] stale candidate skip과 idempotent second restart 테스트를 작성한다.
- [x] native bootstrap readback 및 projection queue 회귀를 실행한다.

## 10. Implementation Checklist
- [x] journal committed restore scan API와 tests를 추가한다.
- [x] local restore projection recovery runtime과 tests를 추가한다.
- [x] desktop bootstrap에 recovery와 projection enqueue를 연결한다.
- [x] journal 10, restore 4, recovery 2, native 15 테스트와 `git diff --check`를 실행했다.

## 11. Validation Checklist
- [x] recovery가 revision/history를 추가하지 않는다.
- [x] stale restore candidate가 authoritative current를 덮어쓰지 않는다.
- [x] current body와 attachment association projection이 committed snapshot으로 수렴한다.
- [x] 재시작을 반복해도 결과와 work queue가 중복 오염되지 않는다.
- [x] 외부 I/O는 adapter 경계에만 있다.

## 12. Completion Report
- [x] 변경 파일: local journal scan, restore recovery runtime/tests, native bootstrap/tests.
- [x] RED는 scanner/runtime 부재로 실패했고 GREEN은 관련 Rust 31개 테스트 통과로 확인했다.
- [x] 두 번째 restart queue 9건 유지와 stale candidate skip을 검증했다.
- [x] Phase 4 핵심 원자성/recovery 기준을 충족했고 Phase 5 full confirmation UI가 남았다.

## 13. Next Task Decision Hook
- [x] `.tasks/plan.md` Phase 4 Done Criteria를 다시 확인했다.
- [x] full restore diff confirmation UI를 다음 태스크로 선택했다.
- [x] 다음 태스크를 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] committed journal에서 workspace/document/result version을 복원할 수 없다.
- [ ] authoritative current를 확인할 수 없다.
- [ ] idempotent projection writer를 사용할 수 없다.
- [ ] AGENTS와 충돌한다.
