# 작업 080: Personal-Local REST Request Gate
Status: Completed

## 목표와 범위

- [x] personal-local endpoint와 일치하지 않는 Host, 모든 browser Origin, missing/malformed bearer를 body/usecase I/O 전에 거부한다.
- [x] request header와 body 크기 제한을 typed, content-free boundary error로 적용한다.
- 제외: credential store lookup, rate/audit port 실행, operation JSON mapper, socket, CORS response emission.

## 방법 선택

- 현재 순간: exact route/OpenAPI는 있으나 HTTP request boundary와 local endpoint gate가 없다.
- 대상 언어·실행 단위: Rust `cabinet-server` transport-neutral REST request validator.
- 지배적 위험: browser/legacy route request가 trusted context나 body parser에 도달하는 것.
- 선택한 방법론·패턴: RED-GREEN-REFACTOR; immutable validated endpoint input과 closed error enum.
- 검증 근거·종료 기준: valid local request만 sanitized bearer/body metadata를 반환하고 모든 거부 test는 parser/usecase callback 없이 끝난다.

## 검증

- [x] RED: request gate symbol 부재의 컴파일 실패를 확인했다.
- [x] GREEN: Host/Origin/auth/header/body validation을 구현하고 focused tests를 통과시켰다.
- [x] REFACTOR: validated metadata는 redacted bearer와 declared body size만 보유하도록 제한했다.
- [x] DOCS: `crates/cabinet-server/src/source.md`와 public security contract를 동기화했다.
- [x] REVIEW: raw body/token Debug·log·error, CORS emission, socket/runtime import가 없음을 확인했다.

## 결과

- 변경: personal-local Host/Origin/bearer/size request gate와 stable errors.
- 테스트: `cargo test -p cabinet-server --test personal_local_rest_contract_tests --test personal_local_rest_request_gate_tests --locked --offline` -> PASS (2 + 3).
- 문서: `crates/cabinet-server/src/source.md` updated.
- 위험/다음: next task wires the validated bearer to credential/rate/audit guard before JSON operation mapping.
