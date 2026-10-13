# 작업 051: P1 durable search-generation state contract
Status: Completed

## 목표와 범위
- [x] selected-index recovery lifecycle state를 restart 뒤에도 fail-closed로 보존할 repository port를 설계·TDD한다.
- 제외: desktop bootstrap orchestration, selected index recreation, candidate decision.

## 방법 선택
- 현재 순간: pure `SearchProjectionGeneration` transition은 있지만 durable owner가 없다.
- 대상 언어·실행 단위: ports/usecase contract and isolated tests.
- 지배적 위험: corrupt index를 empty healthy state로 보이게 하거나 process-local state만으로 recovery를 잃는 것.
- 선택한 방법론·패턴: generation state + optimistic expected state replacement behind consumer-owned port; adapter persistence follows later.
- 검증 근거·종료 기준: absent/get, create, compare-and-replace and corrupt/unavailable errors are typed without engine/path leakage.

## 검증
- [x] RED: usecase test initially failed because the generation-state usecase module did not exist.
- [x] GREEN: repository contract has get/create/expected-state replace and typed errors; usecase advances the existing pure lifecycle, creates only from absent, and maps conflict/unavailable/corrupt records fail-closed.
- [x] REFACTOR: no lifecycle transition was duplicated; `SearchProjectionGeneration` remains transition authority.
- [x] DOCS: ports/usecases source indexes updated.
- [x] REVIEW: no engine/path/storage type crosses the port; automatic repair is still absent.

## 결과
- 변경: durable selected-search generation-state repository contract and compare-and-replace usecase boundary added.
- 테스트: `cargo test --locked --offline -p cabinet-usecases --test search_projection_generation_state_tests` -> PASS (3); targeted `git diff --check` -> PASS.
- 위험/다음: task052 implements the local durable adapter and restart/corruption characterization before desktop bootstrap may orchestrate recovery.
