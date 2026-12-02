# Task 056. Keyboard와 접근성 release evidence 계약

## 1. Task Purpose
- [x] keyboard-only navigation, route focus, modal focus restoration과 accessible name 검증을 current fingerprint evidence로 만든다.
- [x] 단순 테스트 존재 여부가 아니라 측정 count와 오류 0건을 release gate가 assertion하게 한다.
- [x] 접근성 evidence를 통합 receipt에 매핑할 수 있게 한다.

## 2. Current Context
- [x] route focus, modal keyboard/focus, topology semantic navigation과 accessible label focused tests가 존재한다.
- [x] Task 055에서 package/visual/query evidence를 current receipt로 통합했다.
- [x] 접근성 결과를 fingerprint와 requirement record에 연결하는 strict contract와 mapper가 없다.

## 3. Scope
### Included
- [x] 여섯 route, keyboard journey, focus restoration, visible/named control count와 200% text zoom 결과 계약을 구현한다.
- [x] keyboard/focus/internal exposure 오류가 0일 때만 Passed evidence를 생성한다.
- [x] verified metadata를 사용하는 accessibility evidence mapper를 추가한다.
### Excluded
- [x] UI 컴포넌트 디자인과 runtime keyboard 동작을 변경하지 않는다.
- [x] 외부 접근성 도구 설치나 새 script를 추가하지 않는다.
- [x] 실제 측정 collector는 후속 태스크로 넘긴다.

## 4. Functional Units
### Functional Unit 1. Accessibility measurement validation
- [x] route focus coverage는 정확히 6, text zoom은 정확히 200%를 요구한다.
- [x] visible interactive control 수는 양수이며 named control 수와 같아야 한다.
- [x] keyboard journey/focus restoration 수는 양수이고 모든 오류 count는 0이어야 한다.

### Functional Unit 2. Fingerprinted evidence mapping
- [x] evidence는 source/app fingerprint와 numeric/boolean summary만 가진다.
- [x] mapper는 verified metadata와 fingerprint가 일치할 때만 requirement records를 만든다.
- [x] 원문 label, DOM, path와 사용자 데이터는 record에 포함하지 않는다.

## 5. Architecture Notes
- [x] 순수 contract와 release mapper에만 변경을 제한한다.
- [x] DOM/Playwright 접근은 collector adapter 책임으로 남긴다.
- [x] runtime product logging과 상태를 변경하지 않는다.

## 6. Configuration Rules
- [x] 외부 설정과 환경 변수를 추가하지 않는다.
- [x] expected route/text zoom 값은 contract 입력 policy로 명시한다.

## 7. Logging Requirements
- [x] Product/Field Debug Log 변경은 없다.
- [x] Development 오류는 stable code만 반환한다.

## 8. State Machine Requirements
- [x] 측정 결과의 결정적 검증으로 상태머신 대상이 아니다.

## 9. TDD Plan
- [x] contract 부재 RED를 먼저 확인한다.
- [x] 정상, route/zoom mismatch, unnamed control, keyboard/focus/internal exposure 오류를 테스트한다.
- [x] mapper fingerprint/metadata 검증과 기존 evidence 회귀를 테스트한다.

## 10. Implementation Checklist
- [x] accessibility evidence contract와 test를 추가한다.
- [x] strict policy 및 measurement validation을 구현한다.
- [x] release mapper에 accessibility mapping을 추가한다.
- [x] focused evidence tests와 desktop build를 실행한다.

## 11. Validation Checklist
- [x] 모든 측정 assertion을 만족해야만 Passed가 생성된다.
- [x] unnamed control 또는 focus 오류 1건도 통과하지 않는다.
- [x] current fingerprint 불일치가 mapper에서 거부된다.
- [x] evidence와 record에 DOM/path/label 원문이 없다.

## 12. Completion Report
- [x] accessibility contract module 부재 `ERR_MODULE_NOT_FOUND` RED를 먼저 확인했다.
- [x] `accessibility_evidence_contract.ts`에 route/zoom/control name/keyboard/focus/error strict validation을 구현했다.
- [x] verified metadata와 current fingerprint를 요구하는 `mapAccessibilityEvidence`를 추가했다.
- [x] 접근성/evidence focused 테스트 19개 통과, 실패 0개와 desktop asset build 성공을 확인했다.
- [x] evidence와 requirement record에는 numeric count와 fingerprint만 있으며 DOM, label 원문과 path가 없다.
- [x] 다음 gap은 실제 UI에서 이 measurement를 생성하는 bounded collector adapter다.

## 13. Next Task Decision Hook
- [x] current UI accessibility collector adapter를 Task 057로 선택했다.
- [x] plan 목표가 남으므로 Task 057을 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] 여섯 primary route 범위가 current plan과 불일치한다.
- [ ] visible/named control count를 안전한 numeric evidence로 표현할 수 없다.
