# 작업 033: Local Listener Lifecycle State Contract
Status: Completed

## 목표와 범위
- [x] opt-in local listener lifecycle의 state/event/guard/result를 pure model로 정의한다.
- [x] starting/running/rotate/stop, bind failure, shutdown failure와 recovery-required 전이를 unit test로 고정한다.
- [x] transition 결과가 external side effect request와 stable error code를 명시한다.
- 제외: socket bind/shutdown, Keychain/audit/rate I/O, desktop UI/setting, runtime config mutation.

## 방법 선택
- 현재 순간: Phase 2 audit에서 listener lifecycle contract가 없음을 확인했다.
- 대상 언어·실행 단위: framework-free usecase/core state transition module.
- 지배적 위험: boolean flag lifecycle, state transition 안의 I/O, and successful-state reporting before side effects complete.
- 선택한 방법론·패턴: input state + event + immutable context → next state + requested effect + product-safe event/error result.
- 검증 근거·종료 기준: every allowed and failed transition is deterministic and independently testable; transport executor can later perform only requested effects.

## 검증
- [x] RED: lifecycle type/state transition does not exist.
- [x] GREEN: pure transition tests cover success, failure and recovery; unsupported events retain state with `InvalidTransition`.
- [x] REFACTOR: no framework or configuration lookup imports.
- [x] DOCS: usecases source index records responsibility.
- [x] REVIEW: state machine does not claim runtime listener delivery or credential completion.

## 결과
- 변경: framework-free listener lifecycle state/event/effect/error transition model과 three focused transition tests.
- 테스트: `cargo test -p cabinet-usecases --test local_listener_lifecycle_tests --locked --offline` -> PASS (3); existing bearer -> PASS (2), audit -> PASS (3), rate limit -> PASS (3).
- 문서: usecases source index updated.
- 위험/다음: task034 must implement a concrete bounded rate-limit adapter or a lifecycle executor, but must not merge both external I/O concerns.
