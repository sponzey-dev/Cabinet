# 작업 078: Personal-Local REST Allowlist and OpenAPI
Status: Completed

## 목표와 범위

- [x] personal-local REST registry는 search, document read, asset metadata read, related, recent의 다섯 operation만 정확히 제공한다.
- [x] OpenAPI contract가 같은 registry를 표현하고 legacy write/shared/MCP route를 포함하지 않는다.
- 제외: HTTP socket, JSON request/response mapper, bearer 검증, desktop UI, MCP.

## 방법 선택

- 현재 순간: generic legacy server composition에는 shared/write route가 있고 REST v2 registry/OpenAPI는 없다.
- 대상 언어·실행 단위: Rust `cabinet-server`의 transport-neutral public route/OpenAPI contract.
- 지배적 위험: legacy registry를 재사용해 개인 로컬 listener에 write/shared surface가 노출되는 것.
- 선택한 방법론·패턴: RED-GREEN-REFACTOR; 별도 closed operation enum과 registry-derived OpenAPI document.
- 검증 근거·종료 기준: exact route list, per-operation bearer security, unknown/write/shared/MCP negative tests가 통과한다.

## 검증

- [x] RED: 개인 로컬 registry/OpenAPI symbol 부재의 컴파일 실패를 확인했다.
- [x] GREEN: closed allowlist와 OpenAPI 최소 contract를 구현하고 focused test를 통과시켰다.
- [x] REFACTOR: closed operation enum 하나에서 route/OpenAPI를 파생해 중복을 제거했다.
- [x] DOCS: `crates/cabinet-server/src/source.md`와 public contract documentation을 동기화했다.
- [x] REVIEW: 새 module에 legacy composition·write route·MCP transport·socket I/O import가 없음을 확인했다.

## 결과

- 변경: `personal_local_rest_contract` module, closed five-operation registry, bearer-required OpenAPI.
- 테스트: `cargo test -p cabinet-server --test personal_local_rest_contract_tests --locked --offline` -> PASS (2).
- 문서: `crates/cabinet-server/src/source.md` updated.
- 위험/다음: HTTP runtime과 JSON/auth mapper는 별도 task에서 구현한다.
