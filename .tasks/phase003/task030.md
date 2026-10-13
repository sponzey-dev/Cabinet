# Task 030. Canvas text edit native 경계와 typed transport

## 1. Task Purpose
- [x] task029의 revisioned text edit usecase를 macOS Tauri command 경계에 연결한다.
- [x] TypeScript가 discriminated mutation draft로 command를 호출하고 fail-closed 응답을 검증하게 한다.
- [x] native 재시작 readback에서 편집된 text와 증가한 revision이 유지되어야 한다.

## 2. Current Context
- [x] core usecase는 bounded text, node kind, archived와 conflict를 검증한다.
- [x] `execute_desktop_canvas`는 다른 Canvas mutation의 단일 native 경계다.
- [x] TypeScript transport는 operation identity와 complete safe DTO를 검증한다.

## 3. Scope
### Included
- [x] `update_text_card` request DTO를 Rust와 TypeScript union에 추가한다.
- [x] runtime에서 core usecase를 실행하고 기존 projection/write acknowledgement를 재사용한다.
- [x] native runtime과 TS transport의 success/conflict/malformed 계약을 테스트한다.
### Excluded
- [x] React dialog와 카드 interaction은 task031로 둔다.
- [x] inline CodeMirror와 rich text는 추가하지 않는다.
- [x] 별도 설정이나 로그 mode는 추가하지 않는다.

## 4. Architecture Notes
- [x] native adapter는 DTO mapping만 수행하고 validation rule을 복제하지 않는다.
- [x] TypeScript client는 complete DTO만 controller에 반환한다.
- [x] filesystem access는 durable repository adapter 내부에 유지한다.

## 5. TDD and Validation
- [x] Rust runtime 실패 테스트를 먼저 작성한다.
- [x] TypeScript request/response 계약 테스트를 먼저 작성한다.
- [x] 최소 mapping 구현 후 native/TS Canvas 전체 회귀를 실행한다.
- [x] body 원문이 Product Log 또는 error response에 노출되지 않는지 확인한다.

## 6. Completion Report
- [x] Rust `DesktopCanvasRequestDto::UpdateTextCard`를 core usecase에 연결하고 operation acknowledgement와 Graph projection 후처리를 재사용했다.
- [x] TypeScript `DesktopCanvasRequest`에 `update_text_card` discriminant와 node/text fields를 추가했다.
- [x] native success, stale conflict, operation identity와 프로세스 재시작 readback을 검증했다.
- [x] native Canvas runtime 10건과 Canvas TypeScript 45건이 모두 통과했다.
- [x] 변경한 Rust 파일을 edition 2024로 포맷하고 whitespace 검증을 통과했다.
- [x] task031 UI 입력 계약은 text node 선택, 현재 display text 초깃값, 명시적 저장/취소와 `update_text_card` dispatch다.

## 7. Next Task Decision Hook
- [x] native 경계가 완료되어 dialog state와 accessible UI를 task031로 생성한다.
- [x] 관련 transport 실패가 남아 있지 않다.
