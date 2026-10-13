# Task 070. Authoritative restore preview native and client wiring

## 1. Task Purpose
- [x] Task 069의 authoritative preview를 macOS native command와 client transport에 연결한다.
- [x] client가 preview expected-current를 지정하는 신뢰 경계를 제거한다.
- [x] restore UI가 실제 title/body hunk/attachment delta를 받을 수 있는 typed preview 결과를 제공한다.

## 2. Current Context
- [x] native preview는 legacy repository를 사용하고 request의 expected-current를 response에 복사한다.
- [x] create/save/query/diff는 authoritative `document-versions`와 pointer를 사용한다.
- [x] client preview result는 flat line 목록만 제공한다.
- [x] Task 069에서 authoritative expected-current와 full diff를 반환하는 usecase가 완료됐다.

## 3. Scope
### Included
- [x] native preview request에서 expected-current를 제거하고 authoritative store/pointer를 사용한다.
- [x] native response에 typed rich diff를 포함하고 stable error를 mapping한다.
- [x] client/Tauri contract에서 expected-current를 response-only로 만들고 rich diff를 검증한다.
### Excluded
- [x] restore apply write 경로 교체는 다음 태스크로 넘긴다.
- [x] missing target asset 전체 검증은 restore apply 태스크로 넘긴다.
- [x] restore modal UI 변경은 후속 태스크로 넘긴다.

## 4. Functional Units
### Functional Unit 1
- [x] native preview는 authoritative pointer를 읽고 client expected 값을 받지 않는다.
- [x] target/expected token과 Complete/TooLarge rich diff를 반환한다.
- [x] invalid/not-found/storage/corrupt를 stable response로 mapping한다.
### Functional Unit 2
- [x] client query에는 target token만 존재한다.
- [x] transport는 native rich diff를 strict validation 후 `RestorePreviewResult.diff`로 mapping한다.
- [x] malformed diff, raw storage metadata, client expected injection을 거부한다.
### Functional Unit 3
- [x] desktop entry preview 호출에서 expected token 전송을 제거한다.
- [x] preview output expected token만 apply state에 보존한다.
- [x] 기존 compare mapper를 공유해 외부 DTO 규칙을 복제하지 않는다.

## 5. Architecture Notes
- [x] native adapter는 usecase를 조립하고 restore 규칙을 재구현하지 않는다.
- [x] transport는 validation/mapping만 수행한다.
- [x] UI는 token을 표시하지 않고 action state에만 보존한다.
- [x] filesystem 접근은 native adapter에만 둔다.

## 6. Configuration Rules
- [x] 기존 immutable body/diff policy를 constructor로 전달한다.
- [x] 환경 변수와 설정 파일을 추가하지 않는다.
- [x] runtime 중 policy를 변경하지 않는다.

## 7. Logging Requirements
### Product Log
- [x] preview 성공 로그를 추가하지 않는다.
### Field Debug Log
- [x] 추가하지 않는다.
### Development Log
- [x] DTO payload와 malformed response는 테스트 fixture로만 검증한다.

## 8. State Machine Requirements
- [x] preview는 read-only query 상태로 유지한다.
- [x] `Complete/TooLarge/Failed` 결과를 typed 상태로 전달한다.
- [x] restore apply 상태와 혼합하지 않는다.

## 9. TDD Plan
- [x] native authoritative expected-current와 rich diff RED 테스트를 먼저 작성한다.
- [x] client request 비신뢰 및 response validation RED 테스트를 먼저 작성한다.
- [x] desktop entry request 계약 RED 테스트를 먼저 작성한다.
- [x] 최소 wiring 후 Rust/Node/build/diff 검증을 실행한다.

## 10. Implementation Checklist
- [x] RED 테스트를 추가한다.
- [x] native runtime/DTO/error mapping을 구현한다.
- [x] shared client mapper와 preview types/transport를 구현한다.
- [x] entry 호출을 response-derived expected token으로 제한한다.
- [x] 관련 회귀와 bundle을 검증한다.

## 11. Validation Checklist
- [x] preview request에 expected-current가 없다.
- [x] response expected-current가 native pointer와 같다.
- [x] title/body hunk/attachment delta가 client까지 보존된다.
- [x] malformed native response가 bridge failure가 된다.
- [x] raw token은 visible/aria surface에 나타나지 않는다.

## 12. Completion Report
- [x] 변경 파일과 경계 계약을 기록한다.
- [x] RED/GREEN 결과를 기록한다.
- [x] restore apply와 UI 후속 범위를 기록한다.

### Verified Result

- [x] RED: preview request의 client expected-current 제거, rich diff 필수화, authoritative pointer 조회 테스트가 실패함을 확인했다.
- [x] GREEN: authoritative version store/pointer, attachment availability resolver, shared diff mapper를 native/client 경계에 연결했다.
- [x] 변경 파일: client-core restore contract, Tauri authoring/diff transport, desktop entry, native authoring runtime/DTO, 관련 Rust/Node 테스트.
- [x] 검증: Rust authoring runtime 13/13, transport/entry/diff 11/11, client/UI restore 계약 10/10, desktop asset build 통과.
- [x] 남은 범위: 실제 restore apply는 여전히 legacy store와 client-generated version metadata를 사용하므로 authoritative CAS commit으로 교체해야 한다.

## 13. Next Task Decision Hook
- [x] plan 최종 목표 달성 여부를 확인한다.
- [x] 미달성이면 authoritative restore apply/CAS를 다음 태스크로 정의한다.
- [x] 다음 태스크를 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] plan 최종 목표에 도달했다.
- [ ] native authoritative store와 pointer를 조립할 수 없다.
- [ ] client mapper가 rich diff를 안전하게 검증할 수 없다.
- [ ] 테스트 환경이 없다.
- [ ] AGENTS와 충돌한다.

