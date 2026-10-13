# 작업 002: Current and Approved Scope Documentation
Status: Completed

## 목표와 범위
- [x] 기준 문서가 현재 macOS personal-local release와 승인된 P0 shared/API/MCP contract 목표를 구분한다.
- [x] 기존 Graph 완료 계획 참조를 새 P0 plan 및 capability contract로 정정한다.
- 제외: server, MCP, API, search engine 및 UI 구현.

## 방법 선택
- 현재 순간: README/ROADMAP은 current local-only와 종료된 Graph plan을 서술하며 P0 approved target 구분이 없다.
- 대상 언어·실행 단위: Markdown 기준 문서와 deterministic scope search.
- 지배적 위험: shared/API/MCP를 현재 released 또는 production-ready로 잘못 표현하는 것.
- 선택한 방법론·패턴: documentation contract TDD, current state와 approved deferred target의 명시적 분리.
- 검증 근거·종료 기준: scope validation이 모든 기준 문서에서 current certification, deferred target, P0 plan reference를 확인한다.

## 검증
- [x] RED: scope search가 P0 reference와 approved deferred target 누락을 보였다.
- [x] GREEN: 네 기준 문서를 current/deferred 분리로 동기화하고 scope validation을 통과시켰다.
- [x] REFACTOR: 중복 release claim 없이 P0와 archive 상태를 분리해 재검증했다.
- [x] DOCS: 이 task 자체가 기준 문서 동기화다; source.md는 code path 변경이 없어 Not required.
- [x] REVIEW: current/release/deferred wording, links와 계획 일치를 확인했다.

## 결과
- 변경: PROJECT.md, ROADMAP.md, README.md, AGENTS.md.
- 테스트: `scope-doc-contract` -> PASS (4 documents); `git diff --check` -> PASS.
- 문서: current macOS certification, P0 approved deferred target, prior Graph archive를 동기화했다.
- 위험/다음: P0 contract를 server/MCP implementation evidence로 오표시하지 않는다; task003에서 trusted access core contract를 시작한다.
