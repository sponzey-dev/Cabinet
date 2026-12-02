# 작업 005: Knowledge Access Rate-Limit Contract
Status: Completed

## 목표와 범위
- [x] local REST와 MCP가 공통으로 사용할 transport-neutral rate-limit decision port와 bounded key/request value를 정의한다.
- [x] rate-limit denial이 knowledge data I/O 이전에 발생하도록 application usecase를 정의한다.
- 제외: durable counter adapter, credential identity, HTTP header/JSON-RPC mapper와 listener 구현

## 방법 선택
- 현재 순간: `ToolExecutionState`에는 rate-limited 상태가 있으나 public knowledge의 client-key/window/retry decision port가 없다.
- 대상 언어·실행 단위: Rust ports/usecases access policy contract
- 지배적 위험: token/URI/query를 key로 저장하거나 transport별 counter 정책이 서로 달라지는 것
- 선택한 방법론·패턴: TDD bounded opaque key/request → shared decision port → pre-I/O application guard
- 검증 근거·종료 기준: invalid key/window 거부, limited decision, port failure, downstream I/O 전 denial이 unit tests로 증명된다.

## 검증
- [x] RED: missing rate-limit policy contract test
- [x] GREEN: safe value objects, decision port와 typed error mapping
- [x] REFACTOR: key/window/retry bound 정리
- [x] DOCS: ports/usecases source index 갱신
- [x] REVIEW: token/query/URI/body, REST/MCP-specific counter와 runtime global state 비의존 확인

## 결과
- 변경: `knowledge_access_rate_limit` port와 pre-I/O decision usecase를 추가했다. opaque client key와 retry는 각각 bounded value object로 검증한다.
- 테스트: `cargo test -p cabinet-usecases --test check_knowledge_access_rate_limit_tests --locked --offline` -> PASS (3)
- 문서: ports/usecases source index 갱신
- 위험/다음: durable local counter와 access-audit/transport orchestration이 필요하다.
