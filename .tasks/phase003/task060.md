# Task 060. Packaged visual 200% 접근성 수집과 native report 연결

## 1. Task Purpose
- [x] packaged visual smoke의 200% viewport route 방문에서 실제 DOM 접근성 측정을 수집한다.
- [x] native summary와 initial smoke parser가 접근성 count 및 오류 0을 fail-closed로 검증하게 한다.
- [x] package evidence record가 검증된 접근성 수치를 포함하게 한다.

## 2. Current Context
- [x] visual smoke는 여섯 route와 200% viewport를 방문한다.
- [x] Task 058~059의 route collector와 실제 DOM measurement port를 사용한다.
- [x] native visual summary를 screenshot/renderer count와 접근성 수치를 함께 검증하도록 확장했다.

## 3. Scope
### Included
- [x] 200% route measurement를 route별 정확히 한 번 수집하고 strict aggregate한다.
- [x] native visual summary DTO, validation과 stdout marker에 접근성 numeric fields를 추가한다.
- [x] initial smoke parser/evidence/mapper가 새 필드를 필수 assertion한다.

### Excluded
- [x] 별도 route journey나 새 shell script를 추가하지 않는다.
- [x] DOM/label 원문과 screenshot path를 stdout/evidence에 넣지 않는다.
- [x] 제품 runtime의 일반 모드에서는 측정을 실행하지 않는다.

## 4. Functional Units
### Functional Unit 1. 200% DOM collection
- [x] zoom 200 viewport에서 각 primary route 측정값을 map에 저장한다.
- [x] route 중복/누락 없이 여섯 측정을 aggregate한다.
- [x] unnamed/focus/internal exposure 오류가 있으면 visual smoke를 실패시킨다.

### Functional Unit 2. Native summary validation
- [x] route focus 6, keyboard journey 6, focus restoration 6 이상을 요구한다.
- [x] visible control은 양수이고 named control과 같아야 한다.
- [x] text zoom 200과 keyboard/focus/internal exposure error 0을 요구한다.

### Functional Unit 3. Initial evidence parsing
- [x] stdout 새 필드를 required integer로 parsing한다.
- [x] 한 필드 누락/불일치/오류 1건도 initial Passed가 되지 않는다.
- [x] package evidence mapper가 numeric summary만 record에 포함한다.

## 5. Architecture Notes
- [x] DOM 측정은 packaged presentation adapter, native 검증은 Tauri boundary에 둔다.
- [x] evidence parser/mapper는 기존 release contract를 사용한다.
- [x] 일반 제품 domain/usecase와 durable data를 변경하지 않는다.
- [x] initial smoke의 keyboard journey와 restart durable readback의 pointer activation 책임을 분리한다.

## 6. Configuration Rules
- [x] 환경 변수와 외부 설정을 추가하지 않는다.
- [x] 200%와 여섯 route 기준은 immutable packaged policy에서 전달한다.

## 7. Logging Requirements
- [x] Product/Field Debug Log 변경은 없다.
- [x] stdout은 count와 stable failure code만 포함하고 사용자 원문을 포함하지 않는다.

## 8. State Machine Requirements
- [x] visual evidence 완료 전 accessibility aggregate가 성공해야 한다.
- [x] 접근성 실패 뒤 visual summary를 성공 상태로 보고하지 않는다.
- [x] restart verification은 문서, 첨부, 캔버스 readback 중 하나라도 실패하면 Failed를 보고한다.

## 9. TDD Plan
- [x] parser가 새 접근성 필드 누락을 실패시키는 테스트를 작성했다.
- [x] aggregate route 누락/중복 및 native validation tests를 추가했다.
- [x] restart background WebView가 focus를 얻지 못하는 실패를 재현하고 durable tab activation을 분리했다.
- [x] 최소 구현 후 packaged/evidence/desktop 전체 tests를 실행했다.

## 10. Implementation Checklist
- [x] route measurement aggregate contract를 추출했다.
- [x] packaged visual 200% DOM measurement를 연결했다.
- [x] native summary DTO/validation/stdout을 확장했다.
- [x] packaged smoke parser/evidence/mapper/tests를 확장했다.
- [x] TS tests, Rust tests, desktop asset build와 macOS app packaging을 실행했다.

## 11. Validation Checklist
- [x] 여섯 route accessibility measurement가 package run에 포함된다.
- [x] unnamed control/focus 실패/내부 노출 1건도 report가 통과하지 않는다.
- [x] parser는 marker와 모든 접근성 field를 검증한다.
- [x] 일반 UI와 evidence에 원문 DOM/label/path가 없다.
- [x] clean initial 뒤 같은 profile restart에서 첨부와 캔버스 readback이 모두 유지된다.

## 12. Completion Report
- [x] `node --test --experimental-strip-types apps/desktop/tests/packaged_ui_smoke_tests.ts`: 25/25 통과.
- [x] `node --test --experimental-strip-types apps/desktop/tests/*.ts`: 578/578 통과.
- [x] Rust native bin tests: 4/4 통과.
- [x] desktop assets build와 isolated target macOS `.app` debug package 생성에 성공했다.
- [x] visual-only package run은 route focus 6, keyboard journey 6, focus restoration 6, visible/named control 155/155, 접근성 오류 0을 기록했다.
- [x] clean initial package run은 p95 24ms, visible/named control 172/172, 접근성 오류 0과 전체 initial workflow 성공을 기록했다.
- [x] 같은 clean profile restart는 `attachment_restart_readback_verified=true`, `canvas_text_restart_readback_verified=true`, `error_count=0`으로 통과했다.
- [x] 변경 파일은 접근성 collector/contract/measurement port, packaged smoke/evidence mapper, authoring/exploration 접근성 label, Tauri native summary와 관련 tests다.

## 13. Next Task Decision Hook
- [x] `.tasks/plan.md`의 최종 release evidence 목표는 아직 남아 있다.
- [x] actual packaged initial/restart 결과를 현재 source/app/build identity와 결합하는 Task 061을 다음 우선순위로 선택한다.
- [x] Task 061은 fingerprint 재산출, exact package evidence receipt, stale artifact 거부의 세 기능 단위로 제한한다.

## 14. Stop Conditions
- [x] 실제 200% route focus measurement가 가능함을 package run으로 확인했다.
- [x] native summary schema 변경 후 package startup과 restart가 정상임을 확인했다.
- [x] 진행을 막는 외부 권한 또는 사용자 결정은 없다.
