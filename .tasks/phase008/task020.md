# 작업 020: MCP Current-Read Output and Protocol Parity
Status: Completed

## 목표와 범위
- [x] MCP current-read output mapper를 safe fixed schema로 추가한다.
- [x] REST v1와 MCP read/search가 opaque resource/title/markdown/revision 및 error meaning에서 공통 usecase contract를 유지하는 cross-check를 추가한다.
- 제외: listener, HTTP/stdio framing, OpenAPI and production deployment.

## 방법 선택
- 현재 순간: MCP search output is fixed but current-read output and REST/MCP parity proof are absent.
- 대상 언어·실행 단위: Rust, adapter output mapper and focused cross-contract test.
- 지배적 위험: MCP current read가 history/path/version locator를 누출하거나 REST와 error meaning이 분기되는 것.
- 선택한 방법론·패턴: TDD, fixed safe DTO + common usecase response fixture.
- 검증 근거·종료 기준: output field snapshot and safe-handle parity are explicit tests.

## 검증
- [x] RED: current-read output mapper API 부재를 확인했다.
- [x] GREEN: minimal mapper와 focused parity snapshot tests를 통과시켰다.
- [x] REFACTOR: search/read output mappers가 transport coupling 없이 safe naming을 공유한다.
- [x] DOCS: adapters source index와 declaration docs를 동기화했다.
- [x] REVIEW: raw locator/history/log leakage와 no-listener scope를 확인했다.

## 결과
- 변경: fixed safe MCP current-read output mapper를 추가했다.
- 테스트: focused 2 PASS; `git diff --check` PASS.
- 문서: adapters source index 및 declaration comments 동기화 완료.
- 위험/다음: REST/MCP full common fixture parity와 public schema version catalog는 후속 범위다.
