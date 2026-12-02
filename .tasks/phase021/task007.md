# 작업 007: workspace mutation claim Port 계약
Status: Completed

## 목표와 범위
- [x] document/Canvas/backup/delete mutation 전체에서 사용할 exclusive workspace claim Port와 RAII lease를 정의한다.
- [x] destructive reference read→recheck→write 흐름이 claim 수명 안에서 수행되고 claim 오류는 fail-closed 한다.
- 제외: OS lock adapter, pending reservation enforcement, caller wiring.

## 방법 선택
- 대상: `cabinet-ports` claim/lease/error contract와 fake lease contract tests.
- 위험: document별 lock을 workspace-wide 보장으로 오인하거나 오류 뒤 lease가 유지되는 것.
- TDD: missing lease/error API에 대한 테스트 후 최소 object-safe scoped contract를 만든다.
- 종료: RAII drop 해제, exclusive acquisition conflict, typed storage/corruption failure가 명시된다.

## 검증
- [x] RED: focused Port tests가 missing module로 실패.
- [x] GREEN: fake claim lifecycle/error tests PASS.
- [x] REVIEW: Port는 domain identifiers만 쓰며 path/lock implementation을 누출하지 않는다.
- [x] DOCS: ports `source.md`, state/context, this task 갱신.

## 결과
- 변경: Scoped `WorkspaceMutationClaimPort` lease와 typed Conflict/storage/corrupt errors를 추가했다. Lease Drop이 unlock boundary다; concrete OS lock은 adapter 책임.
- 테스트: RED `cargo test -p cabinet-ports --test workspace_mutation_claim_contract_tests` — expected unresolved module. GREEN same target 2/2 PASS; deletion repository contract 2/2 PASS; rustfmt PASS.
- 문서: `crates/cabinet-ports/src/source.md`에 shared claim boundary를 추가했다.
- 위험/다음: command/usecase는 모든 authoritative reads와 mutations 동안 lease를 보유해야 하며 local OS adapter 및 all mutation callers는 Phase 3에서 연결한다.
