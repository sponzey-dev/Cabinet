# 작업 081: REST Credential, Rate and Audit Guard
Status: Completed

## 목표와 범위

- [x] validated REST bearer가 shared local credential/rate/audit guard를 통해 operation callback보다 먼저 검증된다.
- [x] denied·limited 요청은 callback 전에, audit-unavailable 요청은 성공 result serialization 전에 stable REST boundary error로 끝난다.
- 제외: operation JSON mapper, socket, Keychain implementation, UI.

## 방법 선택

- 현재 순간: request gate의 sanitized bearer를 shared guard에 연결한 adapter와 focused test가 작업 트리에 있다. focused GREEN 결과와 boundary review 기록은 아직 없다.
- 대상 언어·실행 단위: Rust `cabinet-server` REST authorization adapter와 `cabinet-usecases` local knowledge access guard.
- 지배적 위험: denied request가 search/read port 또는 response body에 도달하는 것.
- 선택한 방법론·패턴: RED-GREEN-REFACTOR; injected shared guard와 callback-free denial proof.
- 검증 근거·종료 기준: credential deny/rate limit의 callback count 0, audit fail의 success-result suppression과 stable status/error mapping을 focused test로 확인한다.

## 검증

- [x] RED: REST guard adapter symbol 부재를 확인했다.
- [x] GREEN: validated request를 shared guard에 연결하고 focused tests를 통과시켰다.
- [x] REFACTOR: adapter-owned fixed rate key/correlation과 stable error mapping을 유지하고 unused import 및 test heap leak을 제거했다.
- [x] DOCS: `crates/cabinet-server/src/source.md`와 public security contract documentation을 동기화했다.
- [x] REVIEW: token/query/URI/body log, raw Debug/error, network/config import가 없음을 targeted scan으로 확인했다.

## 결과

- 변경: `PersonalLocalRestAccessGuard`가 validated bearer를 shared local guard와 fixed trusted rate key/correlation으로 연결하고 content-free boundary error를 반환한다.
- 테스트: `cargo test -p cabinet-server --test personal_local_rest_contract_tests --test personal_local_rest_request_gate_tests --test personal_local_rest_access_guard_tests --locked --offline --quiet` -> PASS (2 + 3 + 2).
- 문서: `crates/cabinet-server/src/source.md` updated; public constructor/execute/error contract documented.
- 위험/다음: next task maps five allowed REST operations to safe JSON DTO/error responses before socket ownership.
