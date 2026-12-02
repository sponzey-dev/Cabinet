# Task 075. Restore lifecycle Product Log contract and runtime emission

## 1. Task Purpose
- [x] restore lifecycle의 운영상 중요한 상태만 안정적인 Product Log event로 정의한다.
- [x] `.tasks/plan.md` Phase 4 Logging Rules의 requested/conflict/primary_committed/completed/recovery_required/failed를 구현한다.
- [x] local/native 테스트가 성공, 충돌, 누락 자산, projection failure의 event sequence를 검증한다.

## 2. Current Context
- [x] restore core/local/native 경로와 typed recovery UI가 연결되어 있다.
- [x] restore runtime의 lifecycle Product Log 누락을 확인했다.
- [x] legacy document logger와 authoritative restore 의미를 분리했다.
- [x] Product Log에서 문서 본문, 파일명, asset label/path를 구조적으로 제외했다.

## 3. Scope
### Included
- [x] restore 전용 Product event와 logger port를 usecase 계층에 정의한다.
- [x] local runtime이 requested, primary committed와 typed failure event를 순서대로 발행한다.
- [x] native runtime이 파생 projection 완료 뒤 completed를 기록하고 안전한 event name accessor를 제공한다.
### Excluded
- [x] Field Debug 활성화/만료 session은 추가하지 않는다.
- [x] 로그 파일 rotation/export는 추가하지 않는다.
- [x] startup journal scanner는 다음 태스크로 넘긴다.

## 4. Functional Units
### Functional Unit 1
- [x] event는 stable name만 가진다.
- [x] body, diff, asset label, filename, path, target snapshot content를 event에서 금지한다.
- [x] logger port는 반환값이 없어 logger 결과가 restore 결과를 바꿀 수 없다.
### Functional Unit 2
- [x] preflight 전에 requested를 기록한다.
- [x] commit output 직후 primary_committed, 모든 native projection enqueue 성공 뒤 completed를 기록한다.
- [x] conflict, missing dependency, recovery required와 기타 failure를 서로 다른 event로 기록한다.
### Functional Unit 3
- [x] replay는 기존 idempotent commit 경로를 유지하며 동일 lifecycle logger를 사용한다.
- [x] native sink는 event name/count만 테스트에 노출한다.
- [x] payload 없는 enum으로 민감 원문이 Debug/serialization에 포함되지 않는다.

## 5. Architecture Notes
- [x] event/logger 계약은 usecase 계층에 둔다.
- [x] local runtime은 lifecycle orchestration 지점에서 logger port를 호출한다.
- [x] native sink는 adapter 구현이며 domain rule을 포함하지 않는다.
- [x] logger를 global/singleton으로 접근하지 않고 명시적 함수 인자로 전달한다.

## 6. Configuration Rules
- [x] 새 환경 변수와 설정 파일을 추가하지 않는다.
- [x] logger mode를 실행 중 변경하지 않는다.
- [x] 기본 local install에서 외부 logging service를 요구하지 않는다.

## 7. Logging Requirements
### Product Log
- [x] requested/conflict/blocked_missing_asset/primary_committed/completed/recovery_required/failed만 허용한다.
- [x] 원문 문서, 파일명, label, path, token, author를 기록하지 않는다.
### Field Debug Log
- [x] 추가하지 않는다.
### Development Log
- [x] fake logger event sequence assertion으로 대체한다.

## 8. State Machine Requirements
- [x] event sequence는 restore state progression과 일치한다.
- [x] primary_committed 이후 failure는 recovery_required로만 기록한다.
- [x] conflict/missing은 primary_committed event 전에 종료한다.

## 9. TDD Plan
- [x] success/conflict/missing/recovery event sequence 테스트를 작성한다.
- [x] 반환값 없는 logger port로 logging failure가 기능 결과에 결합되지 않게 했다.
- [x] native sink가 안전한 event name만 보존하는 테스트를 작성한다.
- [x] 기존 restore no-write와 idempotency 회귀를 실행한다.

## 10. Implementation Checklist
- [x] restore product event/logger 계약을 추가한다.
- [x] local runtime에 explicit logger dependency와 emission을 연결한다.
- [x] native sink와 검증 accessor를 추가한다.
- [x] adapter 4개와 native 14개 테스트 및 `git diff --check`를 실행했다.

## 11. Validation Checklist
- [x] success sequence가 requested -> primary_committed -> completed다.
- [x] missing/conflict는 primary commit event가 없다.
- [x] projection failure는 primary_committed -> recovery_required다.
- [x] 로그에 body, filename, label, path, author가 없다.
- [x] logger가 저장/복원 결과를 반환하거나 변경하지 않는다.

## 12. Completion Report
- [x] 변경 파일: restore product log 계약, local restore runtime/tests, native runtime/tests.
- [x] GREEN 결과는 adapter 4/4, native 14/14 통과다.
- [x] event payload를 제거해 민감 원문 비노출을 구조적으로 보장했다.
- [x] startup recovery scanner와 projection replay를 후속 범위로 기록했다.

## 13. Next Task Decision Hook
- [x] Phase 4 startup recovery gap을 재평가했다.
- [x] committed projection repair scanner를 다음 태스크로 정의한다.
- [x] 다음 태스크를 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] primary commit 전후 경계를 runtime에서 구분할 수 없다.
- [ ] logger failure를 기능 결과와 분리할 수 없다.
- [ ] event에서 민감 원문을 제거할 수 없다.
- [ ] AGENTS와 충돌한다.
