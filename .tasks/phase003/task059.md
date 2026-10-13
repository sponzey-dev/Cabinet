# Task 059. Packaged UI DOM 접근성 measurement port

## 1. Task Purpose
- [x] packaged UI의 실제 shell DOM에서 route별 접근성 숫자 측정값을 생성한다.
- [x] visible interactive control의 accessible name, 실제 focus 이동과 main focus 복귀를 검증한다.
- [x] DOM, label 원문과 내부 identity를 collector 결과 밖으로 내보내지 않는다.

## 2. Current Context
- [x] Task 058에서 여섯 route bounded collector와 strict evidence 변환을 완료했다.
- [x] shared shell은 `data-shell-route`와 `data-workspace-route-main` 계약을 제공한다.
- [x] packaged visual 흐름은 실제 route를 열고 200% zoom viewport까지 방문한다.

## 3. Scope
### Included
- [x] current document와 expected route를 받는 synchronous DOM measurement 함수를 구현한다.
- [x] visible control, accessible name, focusability, main focus와 exposure issue count를 계산한다.
- [x] 실제 DOM-like test double로 정상, unnamed, focus failure와 route mismatch를 검증한다.
### Excluded
- [x] route navigation과 viewport 설정은 기존 packaged visual port 책임으로 유지한다.
- [x] DOM 원문이나 control label 목록을 evidence에 저장하지 않는다.
- [x] native report command 변경은 후속 태스크로 넘긴다.

## 4. Functional Units
### Functional Unit 1. DOM control audit
- [x] shell 내부 interactive selector를 bounded list로 수집한다.
- [x] hidden control을 제외하고 aria-label, aria-labelledby 또는 visible text로 accessible name을 판정한다.
- [x] visible/named count와 internal exposure issue count만 반환한다.

### Functional Unit 2. Focus journey
- [x] enabled tab target을 DOM 순서로 focus하고 activeElement 일치를 확인한다.
- [x] 마지막에 route main target을 focus하고 복귀를 확인한다.
- [x] route mismatch, shell/main target 부재와 focus failure를 numeric error 또는 stable error로 표현한다.

## 5. Architecture Notes
- [x] DOM 접근은 packaged presentation adapter에만 둔다.
- [x] strict collector/domain-like evidence는 DOM 타입에 의존하지 않는다.
- [x] 외부 I/O와 runtime 설정을 추가하지 않는다.

## 6. Configuration Rules
- [x] 환경 변수와 설정 파일을 추가하지 않는다.
- [x] expected route는 호출 인자로 전달한다.

## 7. Logging Requirements
- [x] Product/Field Debug Log 변경은 없다.
- [x] 오류에는 stable code만 사용하고 DOM/label 원문을 기록하지 않는다.

## 8. State Machine Requirements
- [x] 단일 route 측정의 `Audit -> FocusTraversal -> MainRestore -> Completed` 순서를 유지한다.

## 9. TDD Plan
- [x] DOM port module 부재 RED를 먼저 확인한다.
- [x] 정상 count/focus, unnamed control, focus failure, route mismatch를 테스트한다.
- [x] 최소 구현 후 collector와 packaged UI focused tests를 통과시킨다.

## 10. Implementation Checklist
- [x] DOM measurement test double과 tests를 먼저 작성한다.
- [x] safe accessible-name 판정과 visibility filter를 구현한다.
- [x] focus traversal/main restore 및 exposure audit를 구현한다.
- [x] collector 호환 measurement shape를 반환한다.
- [x] focused tests와 desktop build를 실행한다.

## 11. Validation Checklist
- [x] route별 결과에 숫자/boolean과 stable route만 존재한다.
- [x] unnamed visible control 수가 strict evidence에서 실패를 유발한다.
- [x] focus 불가 control과 main restore 실패가 Passed가 되지 않는다.
- [x] DOM/label 원문과 내부 ID가 반환되지 않는다.

## 12. Completion Report
- [x] packaged DOM port module 부재 `ERR_MODULE_NOT_FOUND` RED를 먼저 확인했다.
- [x] bounded interactive selector, safe accessible-name 판정, visibility filter와 focus traversal/main restore를 구현했다.
- [x] 정상 route count, unnamed control, control/main focus failure, route mismatch와 missing shell을 테스트했다.
- [x] DOM port/collector/evidence/exposure focused 테스트 14개 통과, 실패 0개와 desktop build 성공을 확인했다.
- [x] 반환 결과는 route와 numeric/boolean만 포함하며 DOM, labels, path와 internal identity를 포함하지 않는다.
- [x] 다음 gap은 packaged visual 200% route 방문과 native visual summary에 이 측정값을 연결하는 것이다.

## 13. Next Task Decision Hook
- [x] packaged visual/native summary integration을 Task 060으로 선택했다.
- [x] plan 목표가 남으므로 Task 060을 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] current shell에 stable route/main focus selector가 없다.
- [ ] 실제 WebView focus 동작을 testable adapter 경계로 표현할 수 없다.
