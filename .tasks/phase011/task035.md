# 작업 035: Local Knowledge Access Execution Guard
Status: Completed

## 목표와 범위
- [x] bearer verify → rate check → callback → audit-before-success ordering을 transport-free usecase로 구현한다.
- [x] denied/limited/audit failure가 callback result를 공개하지 않음을 fake-port test로 고정한다.
- 제외: HTTP/MCP framing, socket, Keychain mutation, listener side effect, request parsing.

## 방법 선택
- 현재 순간: credential, rate, audit의 independent contracts are complete but no shared execution ordering exists.
- 대상 언어·실행 단위: usecase generic execution guard over existing ports.
- 지배적 위험: audit failure after successful callback leaks payload, or denied/limited request reaches knowledge I/O.
- 선택한 방법론·패턴: explicit safe request facts plus closure callback; failure outcome audit is attempted without user content and success is returned only after audit succeeds.
- 검증 근거·종료 기준: fake ports prove exact order and payload suppression on every fail-closed branch.

## 검증
- [x] RED: no shared ordered guard exists.
- [x] GREEN: focused usecase tests pass.
- [x] REFACTOR: no transport/framework type or secret exposure.
- [x] DOCS: usecases source index updated.
- [x] REVIEW: callback remains outside credential/rate/audit policy and all audit facts stay content-free.

## 결과
- 변경: generic local access guard가 bearer/rate 검증 뒤에만 callback을 호출하고, success는 content-free audit append 이후에만 반환한다.
- 테스트: `cargo test -p cabinet-usecases --test local_knowledge_access_guard_tests --locked --offline` -> PASS (2).
- 문서: usecases source index updated.
- 위험/다음: callback failure의 public error mapping과 actual REST executor는 Phase 3 transport task에서 각 operation usecase와 함께 정한다.
