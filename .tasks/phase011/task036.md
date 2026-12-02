# 작업 036: Listener Lifecycle Effect Executor Contract
Status: Completed

## 목표와 범위
- [x] lifecycle effect를 boundary method로 실행하고 matching success/failure event로 변환한다.
- [x] bind/rotate/stop error가 running/disabled 상태를 직접 주장하지 않음을 fake executor test로 고정한다.
- 제외: socket, Keychain implementation, lifecycle state persistence, desktop UI.

## 방법 선택
- 현재 순간: pure transition이 effect를 요청하지만 executor boundary가 없다.
- 대상 언어·실행 단위: usecase port and effect-event mapper.
- 지배적 위험: executor가 state를 직접 바꾸거나 effect failure를 success event로 바꾸는 것.
- 선택한 방법론·패턴: consumer-owned effect port, typed result → lifecycle event only.
- 검증 근거·종료 기준: fake boundary produces exact event for all three effects and leaves state transition ownership to existing pure model.

## 검증
- [x] RED: no executor contract exists.
- [x] GREEN: focused mapper tests pass.
- [x] REFACTOR: no socket/config/framework imports.
- [x] DOCS: usecases source index updated.
- [x] REVIEW: no runtime completion claim.

## 결과
- 변경: consumer-owned bind/rotate/stop executor port와 effect result→event mapper.
- 테스트: `cargo test -p cabinet-usecases --test local_listener_lifecycle_executor_tests --locked --offline` -> PASS (1); lifecycle -> PASS (3).
- 문서: usecases source index updated.
- 위험/다음: task037 inventories bearer generator and concrete desktop composition; socket binding remains Phase 3.
