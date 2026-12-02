# Task 058. 여섯 route 접근성 측정 collector

## 1. Task Purpose
- [x] 실제 UI adapter가 제공하는 route별 접근성 측정값을 bounded 순서로 수집한다.
- [x] 여섯 primary route의 focus, keyboard, accessible name과 200% zoom 결과를 Task 056 evidence로 변환한다.
- [x] route 누락, 중복, mismatch와 무응답을 stable failure로 처리한다.

## 2. Current Context
- [x] Task 056에서 strict accessibility evidence와 release mapper를 구현했다.
- [x] Task 057에서 전체 desktop gate 566개 통과를 확인했다.
- [x] DOM/browser 경계를 직접 import하지 않고 교체 가능한 collector port가 필요하다.

## 3. Scope
### Included
- [x] `Home`, `Document`, `Graph`, `Canvas`, `Assets`, `Backup`을 고정 순서로 측정하는 port/collector를 구현한다.
- [x] route별 visible/named control, main focus, keyboard journey, focus restoration과 오류 count를 합산한다.
- [x] 각 route measurement에 bounded timeout을 적용하고 stable collector error를 반환한다.
### Excluded
- [x] DOM query와 keyboard event 구현은 port adapter에 남긴다.
- [x] Search를 sidebar primary route로 추가하지 않는다.
- [x] 외부 접근성 라이브러리나 새 script를 추가하지 않는다.

## 4. Functional Units
### Functional Unit 1. Deterministic route collection
- [x] 여섯 route를 한 번씩 고정 순서로 요청한다.
- [x] 반환 route가 요청 route와 다르거나 중복이면 실패한다.
- [x] 모든 route는 200% zoom에서 main focus와 keyboard journey를 검증한다.

### Functional Unit 2. Bounded aggregate
- [x] route measurement의 control/error/focus count를 안전한 정수로 합산한다.
- [x] 무응답 route는 지정 deadline 후 stable timeout code로 실패한다.
- [x] 합산 결과를 strict accessibility evidence factory에 전달한다.

## 5. Architecture Notes
- [x] collector는 presentation/release adapter port에만 의존한다.
- [x] timer, DOM과 browser는 주입된 port 뒤에 둔다.
- [x] domain/usecase/runtime 설정을 변경하지 않는다.

## 6. Configuration Rules
- [x] 환경 변수와 설정 파일을 추가하지 않는다.
- [x] timeout과 accessibility policy는 immutable 인자로 전달한다.

## 7. Logging Requirements
- [x] Product/Field Debug Log 변경은 없다.
- [x] collector error에는 stable route name과 code만 포함하고 DOM/label 원문을 포함하지 않는다.

## 8. State Machine Requirements
- [x] route 순차 수집은 `Pending -> Measuring -> Completed/Failed`의 명시적 loop로 구현한다.
- [x] timeout 또는 invalid route 뒤 다음 route를 계속 측정하지 않는다.

## 9. TDD Plan
- [x] collector module 부재 RED를 먼저 확인한다.
- [x] 정상 고정 순서, route mismatch, unnamed control 전달과 timeout을 테스트한다.
- [x] 최소 구현 후 accessibility/evidence 및 전체 desktop focused tests를 통과시킨다.

## 10. Implementation Checklist
- [x] collector port/type/test를 먼저 작성한다.
- [x] route 순서와 bounded operation을 구현한다.
- [x] measurement aggregate와 evidence factory 연결을 구현한다.
- [x] timeout/error sanitization을 검증한다.
- [x] focused tests와 desktop build를 실행한다.

## 11. Validation Checklist
- [x] 여섯 route가 정확히 한 번 정해진 순서로 측정된다.
- [x] main focus 또는 keyboard journey 누락이 Passed가 되지 않는다.
- [x] visible/named control mismatch와 오류 count가 strict contract에서 실패한다.
- [x] timeout 뒤 추가 route I/O가 없다.

## 12. Completion Report
- [x] collector module 부재 `ERR_MODULE_NOT_FOUND` RED를 먼저 확인했다.
- [x] 고정 여섯 route port, 순차 collector, bounded timing과 strict evidence aggregate를 구현했다.
- [x] 정상 순서, route mismatch 즉시 중단, unnamed control strict failure와 stalled Graph 10ms timeout을 테스트했다.
- [x] accessibility collector/evidence/current receipt focused 테스트 10개 통과, 실패 0개와 desktop build 성공을 확인했다.
- [x] collector는 DOM, label 원문과 path를 알지 않고 숫자/boolean measurement만 소비한다.
- [x] 다음 gap은 packaged UI의 실제 DOM measurement port 구현이다.

## 13. Next Task Decision Hook
- [x] packaged UI DOM accessibility port를 Task 059로 선택했다.
- [x] plan 목표가 남으므로 Task 059를 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] 현재 primary route 집합이 shell contract와 불일치한다.
- [ ] browser adapter에서 focus/keyboard 결과를 안전한 숫자로 제공할 수 없다.
