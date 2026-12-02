# 작업 077: Endpoint-Bearing Local Listener Lifecycle
Status: Completed

## 목표와 범위

- [x] credential 준비, `127.0.0.1:0` bind와 실제 endpoint 획득이 모두 끝나기 전에는 lifecycle이 `Running`을 보고하지 않는다.
- [x] partial-start 실패는 socket/새 credential 정리 effect를 요청하고 정리 실패는 `RecoveryRequired`로 남긴다.
- 제외: HTTP route, socket 구현, Keychain 구현, desktop UI, MCP.

## 방법 선택

- 현재 순간: lifecycle은 `Disabled -> Starting -> Running`이고 bind executor는 `Result<()>`만 반환한다.
- 대상 언어·실행 단위: Rust `cabinet-usecases`의 pure lifecycle과 effect-executor port.
- 지배적 위험: endpoint가 `Running`과 분리되어 stale endpoint 또는 credential 없는 listener가 표시되는 것.
- 선택한 방법론·패턴: RED-GREEN-REFACTOR; typed endpoint effect outcome과 명시적 rollback state machine.
- 검증 근거·종료 기준: focused lifecycle/executor tests가 endpoint, ordering, bind failure rollback, rollback failure를 결정적으로 증명한다.

## 검증

- [x] RED: credential-ready guard와 `BoundLocalEndpoint`가 없는 현재 API의 컴파일 실패를 확인했다.
- [x] GREEN: 최소 lifecycle/effect outcome 구현과 focused tests를 통과시켰다.
- [x] REFACTOR: 기존 rotate/stop recovery 회귀를 포함한 focused tests를 통과시켰다.
- [x] DOCS: `crates/cabinet-usecases/src/source.md`와 public contract documentation을 동기화했다.
- [x] REVIEW: usecase에는 socket, Keychain, framework, 환경 조회나 debug output이 없음을 확인했다.

## 결과

- 변경: `BoundLocalEndpoint`, credential preparation/start rollback states·events·effects, endpoint-returning bind executor port.
- 테스트: `cargo test -p cabinet-usecases --test local_listener_lifecycle_tests --test local_listener_lifecycle_executor_tests --locked --offline` -> PASS (7 + 1).
- 문서: `crates/cabinet-usecases/src/source.md` updated.
- 위험/다음: 실제 socket/Keychain composition은 task078 이후 adapter 단계에서만 연결한다.
