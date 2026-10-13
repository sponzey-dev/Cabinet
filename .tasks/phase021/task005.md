# 작업 005: 원본 삭제 operation lifecycle 계약
Status: Completed

## 목표와 범위
- [x] Stable `AssetOriginalDeletionOperationId`와 pure deletion operation state machine을 정의한다.
- [x] 첫 destructive side effect 전에 durable reservation을 요구하고, `RecoveryRequired`에서는 같은 operation의 checkpoint resume만 허용한다.
- [x] reference/stale conflict는 destructive write 없는 terminal result이며 reservation은 readback 이후에만 정리한다.
- 제외: journal/claim persistence, file/catalog/Search I/O, usecase command, Tauri/UI.

## 방법 선택
- 대상: `cabinet-domain` asset deletion operation value/state/event/side-effect API와 integration tests.
- 위험: 중간 실패 뒤 새 연결이 만들어지거나 새 operation이 같은 원본 삭제를 중복 수행하는 것.
- TDD: transition matrix를 실패 테스트로 먼저 고정하고 최소 pure transition/value 구현만 추가한다.
- 종료: forbidden transitions 거부, stable error/log labels, retry가 same operation resume로 제한되는지 검증한다.

## 검증
- [x] RED: operation contract test가 미정의 module로 실패.
- [x] GREEN: full transition, terminal/retry and operation-id tests PASS.
- [x] REVIEW: reservation 유지 중 ref-creating operations/backup은 후속 claim/journal adapter가 막아야 하며 history는 수정하지 않는다.
- [x] DOCS: domain `source.md`, state/context, this task 갱신.

## 결과
- 변경: stable operation ID/expected asset version과 reserve→object→metadata→Search→readback→finalize state machine을 추가했다. partial failure는 reservation을 유지한 `RecoveryRequired`; resume stage는 current refs 재검증과 same-operation checkpoint 확인 후에만 허용한다.
- 테스트: RED `cargo test -p cabinet-domain --test asset_original_deletion_operation_tests` — expected unresolved module. GREEN same target 5/5, policy 1/1, existing asset lifecycle 2/2 PASS; rustfmt 및 `git diff --check` PASS.
- 문서: domain `source.md`에 operation/test boundaries를 추가했다.
- 위험/다음: persistence/recovery checkpoint enforcement는 Phase 3; Phase 2 command가 fake ports로 모든 guard와 side-effect 순서를 검증한다.
