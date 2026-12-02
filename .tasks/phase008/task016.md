# 작업 016: Versioned REST Search Surface Audit and Safe Mapper
Status: Completed

## 목표와 범위
- [x] existing REST-style search surface의 raw workspace/document/path response leakage를 v2 safe search DTO mapper로 분리한다.
- [x] bounded request, opaque handle/result, trusted context-only authority와 stable error mapping의 contract test를 추가한다.
- 제외: HTTP listener deployment, production server certification, write API, OpenAPI generation과 MCP listener.

## 방법 선택
- 현재 순간: existing server e2e search response는 raw workspace/document IDs와 path를 포함하고 P0 safe public knowledge contract와 맞지 않는다.
- 대상 언어·실행 단위: Rust, cabinet-server adapter mapper and focused boundary test.
- 지배적 위험: legacy search route를 깨거나 public response에 raw path/ID 또는 payload authority가 다시 노출되는 것.
- 선택한 방법론·패턴: TDD, additive `/api/v1` protocol mapper to SearchKnowledge usecase DTO; legacy route remains untouched.
- 검증 근거·종료 기준: invalid/bounded input, opaque output, trusted context injection and error parity are testable without a listener.

## 검증
- [x] RED: safe REST mapper/schema API 부재를 확인했다.
- [x] GREEN: minimal search mapper and focused tests passed.
- [x] REFACTOR: legacy server response를 additive v1 mapper와 분리했다.
- [x] DOCS: server source index and public declaration documentation을 동기화했다.
- [x] REVIEW: raw locator/token/body/log leakage, scope and no-listener boundary를 확인했다.

## 결과
- 변경: trusted-context-only v1 knowledge search mapper를 추가했다.
- 테스트: focused 2, `cargo test -p cabinet-server --locked --offline` PASS; `git diff --check` PASS.
- 문서: server source index 및 declaration comments 동기화 완료.
- 위험/다음: v1 current-read mapper와 protocol schema snapshot은 후속 범위다.
