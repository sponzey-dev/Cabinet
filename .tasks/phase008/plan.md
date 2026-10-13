# P0 Product, Search and External Access Contract Plan

작성일: 2026-08-16  
기준 문서: `AGENTS.md`, `PROJECT.md`, `ROADMAP.md`, `README.md`, `SCHEDULE.md`  
이전 활성 계획: `.tasks/phase007`

## 1. Goal and Scope

P0의 목표는 Sponzey Cabinet을 개인 로컬 제2의 두뇌와 단일 조직 회사 지식 저장소로 확장하기 전에, UI·REST API·MCP·LLM이 공유할 제품 mode, 지식 조회, 검색 성능, freshness, permission과 public boundary를 executable contract로 고정하는 것이다.

포함:

- `PersonalLocalWorkspace`와 `SharedWorkspace` capability 및 composition 계약
- `SearchKnowledge`, `ReadCurrentKnowledge`, `ListRelatedKnowledge`와 후속 `CaptureNote`의 transport-neutral application 경계
- current-only result, bounded citation/snippet, index/source revision, stable order, opaque resource handle/cursor와 permission fail-closed 의미
- local 10k·shared 100k fixture와 p95/freshness benchmark evidence 계약
- local stdio MCP, remote Streamable HTTP MCP, versioned REST/OpenAPI의 read/search-first 공개 계약
- 기준 문서, capability matrix, public schema와 변경 경계의 source documentation 동기화

제외:

- 검색 엔진 선정·도입과 현재 snapshot index 교체
- quick capture UI와 실제 Inbox 저장
- 신규 MCP/network listener, 기존 server runtime의 production 인증 및 회사용 deployment
- LLM provider 호출, embedding/vector index와 답변 UI
- 실시간 협업, SaaS 멀티테넌시, 과금, SSO/SCIM, 모바일과 Windows/Linux 인증

## 2. Current Plan Assessment

기존 Graph 계획은 완료됐고 root 항목 75개를 `.tasks/phase007`에 보관했다. `phase001`~`phase006`은 유지했다.

확정 요구:

- 검색·연결은 UI, API, MCP와 LLM에서 항상 빠르고 같은 권한 결과를 사용한다.
- 개인 로컬 메모, 제2의 두뇌, 단일 조직 회사 공유 지식을 같은 core 계약으로 지원한다.
- P0는 제품·아키텍처·성능·권한·public contract와 검증 기반까지만 구현한다.

위임된 가정:

- 회사 첫 배포는 단일 조직 self-host이고 personal local을 중단하지 않는다.
- API/MCP 첫 공개 범위는 read/search/query이며 write는 후속 decision gate다.
- P1 검색 엔진은 P0 fixture로 SQLite FTS5와 Tantivy를 비교한 뒤 선택한다.

승인된 연동·확장:

- local MCP는 stdio, remote MCP는 Streamable HTTP와 OAuth 2.1 계열 보안 경계를 사용한다.
- REST는 versioned public schema와 OpenAPI contract를 제공한다.
- SharedWorkspace, LLM Wiki와 connector는 `SCHEDULE.md`의 P4~P6 후속 목표다.

제외·후속 후보: 실시간 공동 편집, SaaS/과금, SSO/SCIM, 모바일, plugin marketplace, unrestricted MCP write.

미해결 decision gate: 없음. 검색 엔진과 remote identity provider는 후속 단계에서 evidence와 운영 요구로 선택한다.

현재 근거와 격차:

- `WorkspaceMode`, `TrustedAccessContext`, v2 current read/search/related port와 usecase, P0 performance evidence 및 REST/MCP read/search mapper는 구현·focused contract test가 존재한다. 이는 shared server, production identity, listener 또는 OpenAPI artifact의 구현 완료 증거가 아니다.
- `crates/cabinet-ports/src/search_index.rs`는 text/limit만 받고 raw `DocumentPath`를 결과에 포함하며 cursor, revision, citation 계약이 없다.
- `DurableLocalSearchIndex`는 query마다 snapshot 전체를 읽고 선형 scan하며 upsert/delete마다 전체를 다시 써 P1 교체 대상이다.
- permission-aware port/usecase와 REST형 search route는 있으나 production `PermissionAwareSearchIndex` 구현은 없고 server response도 raw path를 반환한다.
- server runtime은 actor를 composition의 auth context에서 사용하지만 `tool_mapper` 입력에는 caller-provided actor가 있어 외부 protocol의 trusted context 분리가 필요하다.
- retrieval/hybrid/tool/server 코드는 재사용 후보이지 MCP/OpenAPI 또는 shared production 완료 증거가 아니다.
- `README.md:3-13`, `ROADMAP.md:10-56`, `PROJECT.md:20-22`는 승인된 P0 contract와 macOS personal-local release scope를 함께 기록한다. 현재 P0 source index는 변경된 core, ports, usecases, adapters, platform과 server 범위에만 존재한다.
- REST/MCP는 read/search input/output mapper가 있으나 related-knowledge external input/output contract, OpenAPI artifact, JSON-RPC/HTTP framing과 listener는 아직 없다. 전자는 P0 contract task로, 나머지는 명시적 제외 범위로 유지한다.

충돌 결정:

- 기존 계약은 macOS 개인 로컬만 release scope로 두고 shared/server/RBAC를 명시 요구 전까지 유예했다.
- 새 요구는 회사 공유 지식과 API/MCP 검색을 명시적으로 활성화한다.
- 선택한 대안은 personal local을 보존하면서 단일 조직 self-host를 후속 공식 mode로 추가하는 것이다.
- 제외한 대안은 기존 local-only 유지와 즉시 SaaS 멀티테넌시 확장이다. 전자는 새 목표를 충족하지 못하고 후자는 P0 범위를 과도하게 넓힌다.

## 3. Architecture and Boundaries

```text
Desktop UI / Web / REST / MCP / LLM Retrieval
  -> authentication adapter -> TrustedAccessContext
  -> protocol mapper(untrusted payload + trusted context)
  -> SearchKnowledge / ReadCurrentKnowledge / ListRelatedKnowledge
  -> permission-aware query and command ports
  -> local embedded or shared server infrastructure adapters
  -> canonical current Markdown + rebuildable projections
```

- Domain은 transport, DB/index engine, OAuth, MCP와 LLM vendor type을 모른다.
- 외부 actor/workspace/audience/scope는 credential을 검증한 adapter/composition이 `TrustedAccessContext`로 만들며 request body, query와 MCP arguments가 선택하거나 덮어쓰지 못한다. local mode의 owner context도 composition root가 만든다.
- Usecase는 trusted context와 query/filter/bound를 분리해 받고 safe result DTO를 반환한다.
- current Markdown/current projection이 검색·인용의 authority이고 history는 별도 usecase로만 조회한다.
- search index와 embedding은 삭제 가능한 derived projection이며 canonical data가 아니다.
- permission은 후보 전체 조회 뒤 application memory에서만 후처리하지 않고 query port에 포함한다.
- `PersonalLocalWorkspace`는 embedded adapter와 local owner policy, `SharedWorkspace`는 server storage/search/identity adapter를 사용한다.
- REST/MCP는 core usecase를 우회하지 않고 protocol error와 domain/usecase error를 mapper에서 분리한다.
- query는 normalization, capability-declared source kind, bounded filter/limit와 opaque cursor를 가진다. P1 필수 source는 current document와 asset metadata이며 relation은 `ListRelatedKnowledge`로 조회한다.
- 결과는 score 내림차순과 stable opaque resource handle tie-break로 결정하고 title, bounded snippet/citation, safe breadcrumb, source/index revision과 `nextCursor`를 반환한다. stale revision, malformed/expired cursor와 unsupported source kind는 fail-closed다.
- machine DTO에는 scoped opaque resource handle/cursor를 허용하되 raw filesystem path, internal version pointer와 storage identity는 금지한다. UI·accessibility·로그에는 machine handle/cursor도 표시하지 않는다.
- 기존 `SearchIndex`/`SearchAccessibleDocuments`는 P0에서 제거·rename하지 않고 additive v2 계약과 compatibility mapper로 desktop 회귀를 막는다.
- `CaptureNote`는 P2를 위한 내부 application boundary만 고정하며 P0 REST/MCP schema에는 노출하지 않는다.

## 4. Cross-Cutting Rules

- **P0-TDD**: capability, usecase DTO, cursor/freshness, permission, schema mapping과 benchmark validator의 실패 테스트를 먼저 작성하고 최소 contract 구현 후 전체 회귀를 실행한다.
- **P0-TIDY**: 기존 search/retrieval/tool 이름과 중복 DTO 정리는 public 동작 변경과 분리하고 정리 후 기존 테스트를 통과시킨다.
- **P0-BOUNDARY**: 의존 방향은 adapter/infrastructure에서 usecase/domain으로만 향한다. public protocol과 engine type을 core에 import하지 않는다.
- **P0-IO-CONFIG**: filesystem, DB/index, network, environment와 secret access는 adapter/bootstrap에만 둔다. local 기본 실행에 외부 서비스나 수동 설정을 추가하지 않는다.
- **P0-LOG-PRIVACY**: query/prompt/body/title/path/token을 로그에 기록하지 않는다. query hash, masked scope, count, latency bucket, freshness와 stable error만 정책별로 기록한다.
- **P0-STATE**: P0에서 실제 구현하는 3단계 이상 실패·재시도 흐름만 pure transition으로 정의한다. 미래 MCP session, capture와 LLM retrieval 상태머신을 선설계하지 않는다.
- **P0-PERF**: local 10k p95 150ms, shared 100k p95 300ms, commit-to-search p95 1초 목표와 측정 조건을 versioned evidence schema에 고정한다. query-time body/history full scan은 실패이며 shared 수치는 P1 전까지 target contract이지 release evidence가 아니다.
- **P0-DOC**: 변경 범위의 의미 있는 디렉터리에만 `source.md` path·책임·boundary index를 생성·동기화한다. public port/schema와 비자명한 보안·상태 계약만 declaration 문서화하며 generated/vendor/build output은 제외한다.

## 5. Implementation Phases

### Phase 1. Scope Reset and Capability Baseline

- 목표/경계: 두 workspace mode와 현재·후속 release scope를 capability policy로 고정하고 기준 문서가 current 구현과 approved target을 구분하게 한다.
- 실패 테스트/최소 구현: mode별 local server dependency, shared identity/API/MCP, deferred feature matrix가 모순되면 실패하는 contract test와 최소 capability DTO를 추가한다.
- 검증: 관련 Rust/TypeScript capability tests, 문서 scope 검색, 기존 macOS capability 회귀.
- 완료: personal local은 현재 유일한 release-certified mode로 남고 shared는 승인된 후속 mode지만 구현 완료로 표시되지 않는다.
- 중단: shared mode가 local domain을 오염시키거나 현재 macOS release gate를 암묵적으로 확대하면 composition/capability 경계를 먼저 수정한다.
- 규칙: `P0-TDD`, `P0-BOUNDARY`, `P0-IO-CONFIG`, `P0-DOC`.

### Phase 2. Common Knowledge Access Contracts

- 목표/경계: additive v2 DTO/port가 trusted context, query normalization/source/filter, current knowledge, stable order, safe presentation, citation, freshness와 pagination 의미를 소유하게 한다.
- 실패 테스트/최소 구현: consumer별 query/rank가 달라짐, request actor 위조, current/history 혼합, raw path/version 노출, unbounded snippet, stale/expired cursor와 unsupported source kind를 실패시키는 contract를 먼저 추가한다.
- 검증: domain/usecase/port tests, import boundary tests, current/history separation tests.
- 완료: 네 consumer가 같은 ordered `SearchKnowledgeResult`와 current read/link contract를 소비하고 구 desktop search는 compatibility mapper로 유지되며 transport type이 core에 없다.
- 중단: 기존 `SearchIndex` 변경이 current desktop을 깨뜨리면 v2 port를 병행하고 P1 migration 전 구 계약을 제거하지 않는다.
- 규칙: `P0-TDD`, `P0-TIDY`, `P0-BOUNDARY`, `P0-LOG-PRIVACY`, `P0-DOC`.

### Phase 3. Performance, Freshness and Recovery Evidence

- 목표/경계: 10k/100k corpus, 한글/영문/짧은 query, permission density, zero-result, incremental update와 corruption recovery를 재현하는 benchmark/evidence schema를 만든다.
- 실패 테스트/최소 구현: sample 부족, simulated 결과의 release 사용, fingerprint 불일치, full scan, stale/deleted leak와 완화된 자체 budget을 validator가 거부하게 한다.
- 검증: evidence validator tests와 현재 snapshot index baseline 측정. baseline 실패는 예상 격차로 기록하고 완료 성능 주장으로 사용하지 않는다.
- 완료: P1 후보 엔진을 같은 입력·SLO·freshness·resource budget으로 비교할 수 있고 현재/shared 미구현 결과를 release 통과로 승격할 수 없다.
- 중단: 100k fixture가 실제 회사 corpus 특성을 대표하지 못하면 engine 선택을 멈추고 corpus/permission 분포를 먼저 확정한다.
- 규칙: `P0-TDD`, `P0-STATE`, `P0-PERF`, `P0-LOG-PRIVACY`, `P0-DOC`.

### Phase 4. REST and MCP Read/Search and Related Contract

- 목표/경계: 기존 server/tool 경계를 감사해 versioned REST/OpenAPI와 MCP resources/tools의 read/search/related-first schema, auth context, scope, bounds, pagination과 error mapping을 고정한다.
- 실패 테스트/최소 구현: anonymous/insufficient scope, payload actor override, workspace/audience mismatch, unsafe path/body, invalid cursor/schema와 credential passthrough를 거부하는 mapper/security contract를 추가한다. related query는 opaque resource와 bounded limit만 받고 `ListRelatedKnowledge`에 trusted context를 별도 전달한다.
- 검증: schema snapshot/backward compatibility tests, REST/MCP mapper tests, read/search/related permission parity와 opaque handle round-trip tests. OpenAPI artifact는 transport-neutral schema catalog와 일치하는 declaration test로 검증하며, 신규 listener나 실제 MCP server는 실행하지 않는다.
- 완료: local stdio와 remote HTTP adapter가 구현할 protocol-neutral application request가 read/search/related에 대해 확정되고 write operation은 노출되지 않는다.
- 중단: MCP spec version 차이가 core DTO를 바꾸게 하면 version negotiation을 adapter에 격리할 때까지 public contract 확정을 멈춘다.
- 규칙: `P0-TDD`, `P0-BOUNDARY`, `P0-IO-CONFIG`, `P0-LOG-PRIVACY`, `P0-STATE`, `P0-DOC`.

### Phase 5. Cross-Document Validation and P1 Handoff

- 목표/경계: P0 contract와 문서를 동기화하고 P1 engine selection의 입력, 중단 조건과 migration 책임을 확정한다.
- 실패 테스트/최소 구현: requirement evidence, capability, public schema, source index와 기준 문서 사이 누락·모순을 gate가 거부하게 한다.
- 검증: desktop TypeScript 전체, Rust workspace 전체, asset build, source documentation/path/link 검사와 plan evidence 검증.
- 완료: P0 Definition of Done이 current fingerprint에서 통과하고 P1은 engine 비교부터 시작할 수 있다.
- 중단: 기존 macOS workflow 회귀 또는 canonical/current/history 계약 변화가 있으면 문서 완료 표시를 하지 않는다.
- 규칙: 모든 P0 규칙.

## 6. Risks and Decisions

- 검색 엔진을 P0에서 고정하지 않는다. P1에서 동일 fixture로 측정하고 선택한다.
- server/RBAC/AI 관련 기존 domain/usecase/route는 재사용 후보지만 production adapter, MCP/OpenAPI와 release evidence가 없으므로 완료로 승계하지 않는다.
- 회사 mode는 단일 조직 self-host부터 시작해 권한·감사·복구를 검증하고 SaaS 확장을 분리한다.
- external read/search를 먼저 열고 write scope는 데이터 손실, 승인, audit와 idempotency 계약을 별도 확인한다.
- `path`는 public breadcrumb나 resource identity로 재사용하지 않는다. 논리적 표시 위치, opaque scoped handle과 내부 저장 locator를 구분한다.
- SLO는 정상 index 조건의 목표이며 stale/corrupt 상태를 빠른 빈 결과로 숨기지 않고 명시적 degraded/recovery 상태로 반환한다.

## 7. Definition of Done

- [x] personal/shared workspace mode와 capability가 같은 core 위에서 검증된다.
- [x] 기존 macOS personal local 설치·편집·검색·Graph workflow 계약이 유지된다.
- [x] 공통 knowledge access DTO/port가 trusted context를 request payload와 분리하고 UI, REST, MCP와 LLM consumer를 수용한다.
- [x] current/history, canonical/derived index와 visible/internal locator 경계가 테스트된다.
- [x] permission-aware query가 application memory 전체 후처리를 금지한다.
- [x] local 10k/shared 100k, p95와 commit-to-search evidence schema가 fail-closed다.
- [x] REST/OpenAPI와 MCP read/search/related-first schema, bounded input/output, scope와 error mapping이 호환성 테스트를 통과한다.
- [x] machine DTO에는 opaque scoped handle/cursor만 허용되고 raw path/version/storage identity는 없으며 UI·accessibility·로그에는 handle, cursor, body, prompt와 secret이 노출되지 않는다.
- [x] 검색 엔진, production server, LLM과 quick capture가 구현 완료로 잘못 표시되지 않는다.
- [x] `PROJECT.md`, `ROADMAP.md`, `README.md`, `AGENTS.md`, `SCHEDULE.md`, capability/evidence와 변경 범위 `source.md`가 일치한다.
- [x] desktop TypeScript, Rust workspace, asset build와 관련 contract gate가 current fingerprint에서 통과한다.

## 8. Next Actions

1. 완료: Phase 4의 related REST/MCP mapper, scope parity, opaque handle/limit/schema compatibility와 OpenAPI declaration contract를 TDD로 검증했다.
2. 완료: Phase 5의 current-fingerprint desktop/Rust/asset/source-documentation gate를 실행하고, shared/listener 완료 주장을 제거했다.
3. 다음: 이 완료된 P0 계획을 archive하고 `SCHEDULE.md` P1의 embedded-engine 비교·migration 계획을 새 활성 plan으로 작성한다.
