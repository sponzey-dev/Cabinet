# 작업 006: 삭제 예약 journal Port 계약
Status: Completed

## 목표와 범위
- [x] Domain deletion operation을 durable 저장하는 repository Port를 정의한다.
- [x] operation id replay는 기존 동일 대상만 반환하고 workspace+asset당 active reservation은 하나만 허용한다.
- [x] `RecoveryRequired`/중간 state enumeration은 bounded이며 storage/corruption/schema errors를 typed 처리한다.
- 제외: local persistence adapter, lock implementation, command orchestration and mutation wiring.

## 방법 선택
- 대상: `cabinet-ports` operation repository contract와 independent contract tests.
- 위험: 중복 operation이 같은 원본을 두 번 처리하거나 pending deletion reservation을 숨기는 것.
- TDD: missing port/outcome/error API를 테스트에서 먼저 사용한 뒤 최소 interface와 values를 추가한다.
- 종료: same-operation idempotency, asset reservation conflict, expected-state replacement와 bounded recovery scan 계약이 명시된다.

## 검증
- [x] RED: focused contract tests가 missing module로 실패.
- [x] GREEN: outcomes/error code tests PASS.
- [x] REVIEW: interface는 Domain values만 받고 storage format/lock/UI를 알지 않는다.
- [x] DOCS: ports `source.md`, state/context, this task 갱신.

## 결과
- 변경: Atomic `Reserving` create, same-op replay, expected-state replace, per-asset active reservation lookup, and fail-closed bounded active listing contract를 추가했다.
- 테스트: RED `cargo test -p cabinet-ports --test asset_original_deletion_operation_repository_contract_tests` — expected unresolved module. GREEN same target 2/2 PASS; rustfmt PASS.
- 문서: `crates/cabinet-ports/src/source.md`에 durable reservation repository boundary를 추가했다.
- 위험/다음: local atomic adapter와 actual claim enforcement는 후속 Phase 3; command은 query/revision validation 뒤 `reserve`를 object write보다 먼저 부른다.
