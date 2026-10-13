# 개발 루프 컨텍스트
Plan-SHA256: e08dda4af29709bc5e30cbabb781ff314117645e40ba629e92484b9bd0abedc9
Agents-SHA256: 7a54a829bf9e96f2e548f2d047787fad4e0f376667e2ef2a85d363b5c24d0041
목표: P0의 personal/shared workspace, 공통 지식 접근, 성능 evidence와 외부 read/search 계약을 구현한다.
현재 단계: Phase 5. Cross-Document Validation and P1 Handoff
다음 우선순위: 완료된 P0 plan을 archive하고, P1 embedded-engine 비교를 새 계획으로 시작한다.
인수 기준:
- PersonalLocalWorkspace는 외부 server, identity, REST/MCP 없이 macOS local workflow를 보장한다.
- SharedWorkspace는 후속 공식 mode이며 현재 release-certified 또는 구현 완료로 표시되지 않는다.
- 두 mode는 platform·transport type 없이 core capability policy로 표현된다.
- 현재 macOS personal-local release scope가 암묵적으로 확대되지 않는다.
- 공통 knowledge access는 trusted context와 request payload를 분리한다.
- current/history와 canonical/derived index 경계가 보존된다.
- permission filtering은 query port에서 fail-closed로 수행된다.
- public DTO는 raw path/version/storage identity를 노출하지 않는다.
- P0 성능 evidence는 10k/100k fixture, p95, freshness를 fail-closed로 검증한다.
- REST/MCP는 read/search-first, bounded schema와 호환성 계약을 가진다.
- REST/MCP related input은 opaque resource와 bounded limit만 받고 common usecase로 매핑된다.
- REST/MCP/OpenAPI v1은 read-only search/current/related schema, stable errors와 opaque pagination envelope를 공유한다.
적용 규칙:
- Domain은 외부 framework, network, filesystem, environment에 의존하지 않는다.
- Usecase는 명시적 DTO와 port만 사용하고 platform rule을 복제하지 않는다.
- TDD로 RED, 최소 GREEN, REFACTOR 순서를 지킨다.
- local 기본 실행에 외부 DB/search server/수동 설정을 추가하지 않는다.
- 현재 release certification은 macOS personal local로 유지한다.
- 로그에 query, title, body, path, token을 기록하지 않는다.
- public contract와 책임 변경은 source.md 및 declaration 문서를 동기화한다.
문서 계약:
- PROJECT.md, ROADMAP.md, README.md, AGENTS.md, SCHEDULE.md는 current certification과 approved deferred target으로 동기화됐다.
- 변경 범위의 의미 있는 source 디렉터리에 source.md를 만든다.
미확정:
- P1 검색 엔진은 SQLite FTS5와 Tantivy evidence 비교 후 선택한다.
- remote identity provider는 후속 운영 요구와 evidence 후 선택한다.
