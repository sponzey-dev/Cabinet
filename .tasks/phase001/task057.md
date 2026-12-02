# Task 057. Desktop import revision guard request contract

## 1. Task Purpose
- [x] 파일 가져오기 command가 attachment operation ID와 expected-current token을 명시적으로 전달하게 한다.
- [x] plan Phase 6의 attach command guard를 UI controller와 Tauri transport 경계에 적용한다.
- [x] 완료 후 각 선택 파일은 import 직전에 current를 조회하며 guard가 없으면 native invoke를 실행하지 않는다.

## 2. Current Context
- [x] Task 056에서 revision-backed imported asset linker가 검증됐다.
- [x] 현재 TS import request에는 workspace/document/handle/label만 있다.
- [x] 다중 파일은 각 파일 연결마다 새 문서 revision을 만들므로 current token도 파일마다 갱신해야 한다.
- [x] native DTO/runtime 배선은 다음 태스크에서 수행한다.

## 3. Scope
### Included
- [x] import request에 `attachmentOperationId`와 `expectedCurrentVersionToken`을 추가한다.
- [x] controller가 파일별 operation ID 생성과 current query를 수행한다.
- [x] desktop entry가 UUID source와 full query client를 명시적으로 주입한다.
### Excluded
- [x] Rust DTO와 linker adapter 배선은 Task 058로 넘긴다.
- [x] import state schema와 UI 레이아웃은 변경하지 않는다.
- [x] 파일 저장 정책은 변경하지 않는다.

## 4. Functional Units
### Functional Unit 1
- [x] transport는 path 없이 두 guard 필드를 그대로 native payload에 전달한다.
- [x] operation/token을 사용자 표시 모델에 반환하지 않는다.
- [x] 빈 guard는 controller에서 command 전에 실패한다.
### Functional Unit 2
- [x] controller는 file마다 operation ID 생성 -> current query -> import 순서를 지킨다.
- [x] 다중 파일 다음 iteration은 current를 다시 조회한다.
- [x] current query 실패 시 해당 import invoke와 readback을 수행하지 않는다.
### Functional Unit 3
- [x] desktop entry는 bootstrap UUID가 없거나 desktop client가 없으면 명시적 Failed 상태를 만든다.
- [x] 전역 환경이나 runtime 동적 설정을 추가하지 않는다.

## 5. Architecture Notes
- [x] UI controller는 orchestration만 수행하고 revision 규칙을 구현하지 않는다.
- [x] opaque expected token은 표시·해석하지 않고 command guard로만 전달한다.
- [x] filesystem은 Tauri adapter 뒤에 유지한다.
- [x] 의존성은 entry composition -> controller -> transport이다.

## 6. Configuration Rules
- [x] 환경 변수를 추가하지 않는다.
- [x] UUID source와 query client는 명시적 인자로 전달한다.
- [x] UUID source 부재를 placeholder ID로 대체하지 않는다.
- [x] 런타임 중간 설정 변경을 만들지 않는다.

## 7. Logging Requirements
### Product Log
- [x] UI click log를 추가하지 않는다.
- [x] token, 파일명, 경로를 기록하지 않는다.
### Field Debug Log
- [x] 추가하지 않는다.
### Development Log
- [x] fake call ordering assertion으로 대체한다.

## 8. State Machine Requirements
- [x] 기존 Selecting -> Importing -> Completed/Failed/Cancelled를 유지한다.
- [x] guard 실패는 native side effect 없이 Failed로 전이한다.
- [x] boolean flag를 추가하지 않는다.

## 9. TDD Plan
- [x] controller payload/order test를 먼저 변경해 21개 중 1개 RED를 확인했다.
- [x] transport exact payload test를 변경했다.
- [x] 최소 interface/controller/entry 구현을 작성했다.
- [x] controller/transport/entry 회귀와 asset build를 실행했다.

## 10. Implementation Checklist
- [x] 실패 테스트를 먼저 작성한다.
- [x] request interface와 controller signature를 변경한다.
- [x] desktop entry dependency를 연결한다.
- [x] malformed/path exposure 검사를 유지한다.
- [x] 관련 TS tests와 build/diff check를 실행한다.

## 11. Validation Checklist
- [x] current query가 import invoke보다 먼저 실행된다.
- [x] 두 guard가 exact native payload에 포함된다.
- [x] 빈 operation ID/current failure는 write 없이 실패한다.
- [x] 내부 token/path가 UI output에 노출되지 않는다.
- [x] 설정과 의존성이 명시적으로 전달된다.
- [x] 로그 정책과 계층 방향을 지킨다.

## 12. Completion Report
- [x] `tauri_asset_import_transport.ts`, `desktop_asset_controller.ts`, `desktop_entry.ts`와 controller/transport/entry tests를 변경했다.
- [x] RED 1개 확인 후 guard ordering, empty operation, multi-file current refresh를 포함한 TS 24개가 통과했다.
- [x] `node scripts/build_desktop_assets.mjs`와 `git diff --check`가 통과했다.
- [x] Rust DTO가 두 guard를 역직렬화하고 Task 056 linker를 사용하는 배선은 Task 058에 남는다.

## 13. Next Task Decision Hook
- [x] plan 목표에 아직 도달하지 않았음을 확인한다.
- [x] Rust DTO와 revision linker runtime 배선을 Task 058로 생성한다.
- [x] 다음 태스크를 즉시 실행한다.

## 14. Stop Conditions
- [ ] plan 최종 목표에 도달했다.
- [ ] 사용자 결정이 필요한 guard 정책이 발견됐다.
- [ ] 외부 권한/비밀값이 필요하다.
- [ ] 테스트 환경이 없다.
- [ ] AGENTS와 충돌한다.
