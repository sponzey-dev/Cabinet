# Task 088. 패키지 문서 핵심 흐름의 키보드 검증과 증적 강제

## 1. Task Purpose

- [x] `.tasks/plan.md` Definition of Done 34의 keyboard-only 문서 흐름을 실제 packaged smoke 계약으로 검증한다.
- [x] 새 문서, 저장, 이력 비교, 복원 취소, 첨부 열기가 focus와 keyboard event 경계를 통과했음을 명시적 결과로 만든다.
- [x] keyboard 증거가 없거나 false인 native/report 결과를 release gate가 거부하게 한다.

## 2. Current Context

- [x] 기존 package journey의 pointer 중심 새 문서/저장 경계와 keyboard 전용 증거 누락을 확인했다.
- [x] 서버, SaaS, 타 OS와 멀티 사용자 범위를 변경하지 않았다.

## 3. Scope

### Included

- [x] packaged smoke의 핵심 문서 action을 keyboard activation과 macOS save shortcut 경계로 실행한다.
- [x] TS runner와 Rust report validator에 `keyboardDocumentWorkflowVerified` 계약을 추가한다.
- [x] packaged artifact와 final evidence가 keyboard 검증 false/missing을 거부하게 한다.

### Excluded

- [x] Graph, Canvas와 Backup의 모든 pointer action을 keyboard 전용으로 변경하지 않았다.
- [x] OS-level accessibility automation 의존성을 추가하지 않았다.
- [x] 제품 도메인과 유스케이스에 smoke 전용 분기를 추가하지 않았다.

## 4. Functional Units

### Functional Unit 1. Keyboard action boundary

- [x] focus된 button의 Enter activation과 CodeMirror host에서 bubble되는 `Meta+S` production handler를 사용한다.
- [x] focus 실패, disabled control, shortcut 미처리와 terminal timeout을 smoke 실패로 처리한다.

### Functional Unit 2. Native and runner report contract

- [x] native report가 keyboard workflow false를 stable error로 거부한다.
- [x] native stdout과 TS parser는 `keyboard_document_workflow_verified=true`만 통과시킨다.
- [x] report에서 원문, selector, 내부 ID와 local path를 제외한다.

### Functional Unit 3. Release evidence propagation

- [x] packaged JSON/Markdown과 final report에 keyboard workflow 결과를 기록한다.
- [x] packaged validator가 missing/false를 거부한다.
- [x] package rebuild와 clean-profile smoke로 현재 app fingerprint를 생성한다.

## 5. Architecture Notes

- [x] keyboard driver를 presentation smoke adapter에만 두었다.
- [x] Rust native report는 boolean과 stable error code만 받고 DOM 타입에 의존하지 않는다.
- [x] smoke mode는 bootstrap에서만 활성화되며 일반 mode의 자동화 금지 테스트가 유지된다.

## 6. Configuration Rules

- [x] 새 환경 변수나 설정 파일을 추가하지 않았다.
- [x] 기존 process-start packaged smoke mode만 사용했다.
- [x] 실행 중 config mutation과 hidden global lookup을 추가하지 않았다.

## 7. Logging Requirements

### Product Log

- [x] 새 Product Log를 추가하지 않고 stable smoke result만 stdout boundary에 기록했다.

### Field Debug Log

- [x] Field Debug를 활성화하지 않았다.

### Development Log

- [x] selector나 keyboard event 상세를 production report에 기록하지 않았다.

## 8. State Machine Requirements

- [x] 기존 packaged smoke 상태 전이를 유지했다.
- [x] keyboard action 실패가 현재 stage의 `Failed` terminal로 이동한다.
- [x] keyboard boolean은 상태를 대체하지 않고 완료 report 검증 결과로만 사용한다.

## 9. TDD Plan

- [x] packaged validator가 missing keyboard evidence를 허용하는 RED를 확인했다.
- [x] Rust report에 필드/오류 variant가 없어 compile 실패하는 RED를 확인했다.
- [x] keyboard helper의 focus/event/failure 테스트를 추가했다.
- [x] 최소 구현 뒤 TS, Rust, package와 final validator를 재실행했다.

## 10. Implementation Checklist

- [x] keyboard action helper와 문서 workflow 연결을 구현했다.
- [x] TS runner, Rust report/error와 native stdout을 갱신했다.
- [x] packaged product report와 final evidence validator를 갱신했다.
- [x] 관련 테스트와 package clean-profile gate를 실행했다.

## 11. Validation Checklist

- [x] 새 문서 control이 focus/keyboard activation 경계를 통과한다.
- [x] 저장이 macOS `Meta+S` production shortcut 경계를 통과한다.
- [x] 이력 비교, 복원 취소와 첨부 열기가 focus/keyboard activation 경계를 통과한다.
- [x] keyboard evidence false/missing은 TS, Rust와 packaged validator에서 실패한다.
- [x] 일반 실행 mode는 keyboard smoke automation을 수행하지 않는다.
- [x] durable readback과 기존 package action coverage가 유지된다.

## 12. Completion Report

- [x] RED: packaged validator 1개 실패, Rust report compile 8개 오류로 누락을 재현했다.
- [x] GREEN: 관련 Node 16/16, Rust native contract 17/17, shortcut/entry 3/3이 통과했다.
- [x] `sh scripts/run_phase013_packaged_product_gate.sh`가 exit 0으로 통과했다.
- [x] package 결과는 p95 14ms, action 107회, durable readback 37회, keyboard workflow true다.
- [x] app fingerprint는 `e5ba94a47139818086079c93c01b9ea2d655f80c351f0dc3e0325f54c10fa8a8`다.
- [x] final source fingerprint는 `cb91399098677c3aa92ec9363f8132b09b85e5d1e418094ab04146f3cf5094e5`다.
- [x] workspace `cargo fmt --check`는 이번 변경과 무관한 기존 `local_asset_external_opener_tests.rs` 포맷 차이로 실패했으며 관련 Rust 3개 파일의 rustfmt check는 통과했다.

## 13. Next Task Decision Hook

- [x] DoD 34의 직접 package keyboard 증거를 확보했다.
- [x] current-source Rust 테스트와 architecture/config/log evidence가 약하므로 Task 089에서 release gate를 강화한다.
- [x] 전체 완료 감사 전에는 active goal을 완료 처리하지 않는다.

## 14. Stop Conditions

- [ ] packaged macOS WebView 실행 권한이 없다.
- [ ] production keyboard event 경계를 smoke adapter에서 호출할 수 없다.
- [ ] test/package 환경 손상으로 결과를 판정할 수 없다.
