# 작업 018: MCP Read/Search Protocol-neutral Mapper
Status: Completed

## 목표와 범위
- [x] stdio/HTTP MCP adapter가 공통 search/current-read usecase를 소비할 수 있는 protocol-neutral read/search request-response mapper를 정의한다.
- [x] tool argument authority override, unbounded search, raw locator와 write operation을 fail-closed로 contract test한다.
- 제외: MCP server/listener 실행, OAuth, streamable HTTP transport, write tool과 production deployment.

## 방법 선택
- 현재 순간: v1 REST search/read mappers는 있으나 MCP resource/tool schema를 protocol-neutral common DTO에 연결하는 safe adapter boundary가 없다.
- 대상 언어·실행 단위: Rust, cabinet-adapters or server protocol mapper plus focused contract test.
- 지배적 위험: MCP tool argument가 actor/workspace/scope를 선택하거나 REST/MCP response parity가 갈라지는 것.
- 선택한 방법론·패턴: TDD, explicit trusted context input + read/search-only tool arguments + common v2 usecases.
- 검증 근거·종료 기준: no authority payload, opaque handle round-trip, bounds/error parity와 write absence가 tests로 증명된다.

## 검증
- [x] RED: MCP protocol mapper API 부재를 확인했다.
- [x] GREEN: minimal read/search-only mapper and focused tests passed.
- [x] REFACTOR: legacy tool mapper와 P0 MCP input mapper를 additive하게 분리했다.
- [x] DOCS: affected source index와 declaration docs를 동기화했다.
- [x] REVIEW: no listener/network, raw locator/body/token/log leakage와 scope boundary를 확인했다.

## 결과
- 변경: trusted-context-only MCP read/search input mapper를 추가했다.
- 테스트: focused 2, `cargo test -p cabinet-adapters --locked --offline` PASS; `git diff --check` PASS.
- 문서: adapters source index 및 declaration comments 동기화 완료.
- 위험/다음: MCP output mapper/schema snapshot과 actual listener는 후속 범위다.
