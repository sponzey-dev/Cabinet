# Task 054. Tauri and TypeScript attachment mutation route

## 1. Task Purpose
- [x] Existing link/unlink Tauri command names를 authoritative attachment mutation runtime으로 교체한다.
- [x] TS controller가 mutation 직전 current version을 조회하고 unique operation ID와 expected token을 전달한다.
- [x] 성공 뒤 attachment 목록을 readback하고 revision mutation 실패를 명시적 UI failure state로 유지한다.

## 2. Current Context
- [x] Task 053은 safe desktop request/response boundary를 제공한다.
- [x] Main handler와 TS transport/controller는 여전히 legacy association-only DTO를 사용한다.
- [x] Desktop client는 `getCurrentDocument`로 opaque current version token을 조회할 수 있다.
- [x] Bootstrap은 `crypto.randomUUID` operation source를 이미 사용한다.

## 3. Scope
### Included
- [x] Tauri handler/state 조립을 새 runtime/DTO로 변경한다.
- [x] TS request/result validator에 operation/expected/outcome/delta/revision 계약을 연결한다.
- [x] Asset controller link/unlink가 current query -> mutation -> list readback 순서를 따르고 tests를 갱신한다.
### Excluded
- [x] File import 후 자동 revision commit은 후속 태스크로 넘긴다.
- [x] Document inspector attachment tab은 후속 태스크로 넘긴다.
- [x] Startup reconciliation은 다루지 않는다.

## 4. Functional Units
### Functional Unit 1
- [x] Main은 query runtime과 mutation runtime을 별도 state로 관리한다.
- [x] Link/unlink command는 tagged request를 새 runtime execute로 전달한다.
- [x] 기존 query/detail/preview/workspace list는 legacy asset runtime에서 유지한다.
### Functional Unit 2
- [x] TS transport는 operationId/expectedCurrentVersionToken과 kind를 native payload에 보낸다.
- [x] Response outcome/delta/revision을 검증하고 malformed/internal token response를 거부한다.
- [x] Error retryable/repairRequired를 보존한다.
### Functional Unit 3
- [x] Controller는 current query 실패 시 mutation을 실행하지 않는다.
- [x] Mutation success 뒤 document asset list readback으로 완료를 검증한다.
- [x] Operation ID source가 없거나 빈 값을 반환하면 Failed로 종료한다.

## 5. Architecture Notes
- [x] UI는 version token을 표시/해석하지 않고 command guard로만 전달한다.
- [x] Transport는 domain 규칙을 구현하지 않는다.
- [x] Controller는 explicit query/mutation/readback orchestration만 담당한다.
- [x] Filesystem 접근은 Rust adapter 뒤에 유지한다.
- [x] Tauri state synchronization은 desktop boundary에 둔다.
- [x] Legacy direct link/unlink methods는 main handler에서 더 이상 호출하지 않는다.

## 6. Configuration Rules
- [x] 새 환경 변수/설정 파일을 추가하지 않는다.
- [x] Operation ID source는 bootstrap dependency로 명시적으로 전달한다.
- [x] Runtime은 app-data root/body policy를 startup 한 번만 받는다.
- [x] 동적 설정 변경을 만들지 않는다.
- [x] Tests는 deterministic operation source를 주입한다.
- [x] 외부 서버가 필요하지 않다.

## 7. Logging Requirements
### Product Log
- [x] 새 click log를 추가하지 않는다.
- [x] Native response는 stable error category만 포함한다.
- [x] Token/label/path/body를 로그에 남기지 않는다.
### Field Debug Log
- [x] 새 Field Debug Log를 추가하지 않는다.
- [x] 향후 진단은 outcome/revision/error category만 허용한다.
### Development Log
- [x] Invoke payload와 controller ordering을 fake assertion으로 검증한다.
- [x] Production console output을 추가하지 않는다.

## 8. State Machine Requirements
- [x] UI mutation state는 Idle -> Linking/Unlinking -> Idle | Failed를 유지한다.
- [x] Current query 실패는 mutation invoke 없이 Failed로 전이한다.
- [x] RecoveryRequired는 transport error에 repairRequired를 보존한다.
- [x] Stale completion은 selected asset/generation guard로 폐기한다.
- [x] Retry는 새 current query와 operation policy를 따른다.
- [x] Boolean loading flags를 추가하지 않는다.

## 9. TDD Plan
- [x] Rust handler/runtime registration contract test를 먼저 갱신한다.
- [x] TS transport exact payload/success/error/malformed test를 먼저 작성한다.
- [x] Controller current-query ordering and expected token test를 작성한다.
- [x] Query failure/empty operation ID/no readback test를 작성한다.
- [x] Link/unlink UI controller 회귀를 실행한다.
- [x] Desktop asset Rust/TS 관련 회귀를 실행한다.

## 10. Implementation Checklist
- [x] Tests를 새 DTO 기대값으로 변경해 RED를 확인한다.
- [x] Main handlers/state registration을 교체한다.
- [x] TS interfaces/transport validator를 변경한다.
- [x] Controller 함수에 current query/operation source를 주입한다.
- [x] Desktop entry call sites를 연결한다.
- [x] Success readback과 failure state를 유지한다.
- [x] Targeted/build/format/diff checks를 실행한다.

## 11. Validation Checklist
- [x] Native mutation request에 operation/expected token이 항상 있다.
- [x] UI에서 internal token이 렌더링되지 않는다.
- [x] Link/unlink가 document revision을 만든다.
- [x] Stale current는 conflict로 실패한다.
- [x] Controller current query 실패 시 catalog/history가 변경되지 않는다.
- [x] Same operation native retry가 idempotent다.
- [x] Response validator가 malformed payload를 거부한다.
- [x] Existing asset query/detail/preview가 유지된다.

## 12. Completion Report
- [x] `main.rs`, `tauri_asset_import_transport.ts`, `desktop_asset_controller.ts`, `desktop_entry.ts`와 관련 Rust/TS tests를 변경했다.
- [x] 새 계약 적용 직후 current query/operation source 및 native response mismatch RED를 확인하고 fixture/구현을 갱신했다. 후속 복구 신호 회귀를 포함한 TS 21개가 GREEN이다.
- [x] Controller가 `getCurrentDocument`를 먼저 호출하고 operation ID와 opaque expected token을 tagged Link/Unlink payload에 전달한 뒤 document asset list를 readback함을 검증했다.
- [x] Tauri main의 기존 command names는 새 mutation runtime state를 호출하며 query/detail/preview는 기존 read runtime에 유지했다.
- [x] Transport는 Fresh/Replayed/NoChange, delta, positive revision만 허용하고 versionToken/snapshotRef/path-bearing success를 거부한다. Native error의 `retryable`/`repairRequired`를 오류 객체에 보존하는 회귀 테스트를 통과했다.
- [x] Operation ID source가 없으면 반복 가능한 placeholder를 만들지 않고 빈 값을 반환해 controller가 mutation invoke 전에 실패하도록 고정했다.
- [x] Rust desktop mutation/assets 통합 테스트 8개, TS controller/transport 테스트 21개, binary check, desktop asset build, format/diff check가 통과했다.
- [x] 다음 태스크는 file import 완료 시 legacy direct association을 authoritative attachment revision으로 전환하는 orchestration을 설계한다. 그 뒤 document inspector attachment UI를 연결한다.

## 13. Next Task Decision Hook
- [x] `.tasks/plan.md` 최종 목표 도달 여부를 확인한다.
- [x] 미달성이면 file import와 attachment revision의 operation flow를 최우선 평가한다.
- [x] Task 054 실제 결과 기준 다음 기능 2~3개만 선택한다.
- [x] `AGENTS.md`와 충돌하지 않는지 확인한다.
- [x] 다음 번호 task를 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] `.tasks/plan.md` 최종 목표에 도달했다.
- [ ] Current document client cannot provide expected token.
- [ ] 사용자 변경을 되돌려야 한다.
- [ ] 외부 권한/비밀값이 필요하다.
- [ ] 테스트 환경이 없어 검증할 수 없다.
- [ ] `AGENTS.md`와 충돌한다.
