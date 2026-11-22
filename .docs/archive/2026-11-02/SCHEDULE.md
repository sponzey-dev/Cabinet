> 보관본 · 2026-11-02 문서 이관 직전 내용. 현재 기준은 [문서 지도](../../README.md)를 따른다. 본문의 당시 상태·미완료 표현은 역사적 기록이다. Markdown 링크만 이 보관 위치에 맞췄으며, 코드·인라인 경로는 프로젝트 루트 기준 원문이다.

# Sponzey Cabinet Development Schedule

작성일: 2026-08-16
최종 갱신일: 2026-10-13
상태: 개인 로컬 첨부 수명주기 A1~A4와 최종 문서·색인·artifact/자원 감사를 완료했다. 기존 phase001~029는 보존하며 새 제품 기능·MCP·다른 컴퓨터·최종 RC는 자동 진행하지 않는다.
장기 제품 방향(현재 개발 범위 아님): 빠른 메모부터 승인 후 회사 공유 지식과 LLM 검색까지 하나의 지식 모델로 확장한다.

## 1. Product Direction

장기 비전은 다음 사용 경험을 같은 canonical Markdown, current/history, link, asset, permission 계약 위에서 제공한다. 현재 작업은 개인 로컬 경험만 검증한다.

1. 개인이 생각을 즉시 기록하는 빠른 메모와 로컬 제2의 두뇌
2. 회사가 검증된 문서를 공유하고 검색하는 단일 조직 지식 저장소
3. UI, REST API, MCP와 LLM이 같은 권한·최신성·인용 기준으로 지식을 조회하는 LLM Wiki

검색은 부가 기능이 아니라 모든 지식 접근의 공통 기반이다. UI, API, MCP와 LLM retrieval이 서로 다른 검색 구현이나 순위를 만들지 않는다. LLM 장애나 미설정 상태에서도 keyword search, 문서 작성, 링크와 로컬 데이터 소유권은 정상 동작해야 한다.

## 2. Product Modes

| Mode                     | 첫 인증 범위         | 핵심 특성                                                             |
| ------------------------ | --------------- | ----------------------------------------------------------------- |
| `PersonalLocalWorkspace` | macOS desktop   | 서버·외부 DB·검색 서버 없이 자동 초기화되는 개인 로컬 workspace                        |
| `SharedWorkspace`        | `deferred_future` | 사용자의 명시적 범위 변경과 별도 계획 전까지 구현·인증하지 않는 self-host 회사 공유 workspace |

두 mode는 장기적으로 같은 domain/usecase/port를 사용할 수 있도록 경계를 유지한다. `SharedWorkspace` 구현, 조직 UI, 원격 MCP, SaaS 멀티테넌시, 과금과 실시간 공동 편집은 별도 승인 전까지 포함하지 않는다.

## 3. Priority Schedule

2026-10-07 권장 보관 후 새 계획: 직전 활성 plan/state/task001~003 총 5개를 [phase029](../../../.tasks/phase029/plan.md)에 이동했고 phase001~028과 소스 변경은 유지했다. [활성 계획](../../../.tasks/phase030/plan.md)은 REQ-04의 남은 기능을 저장 경로 보호·알려진 실패 마감 → 삭제 runtime/중단 복구 → 기존 Assets 연결 → 같은 Mac 앱·성능·문서 인수 순서로 고정한다. D1을 유지하며 전체 writer gate 통과 전 삭제 action은 비활성이다. MCP·신규 API·타 컴퓨터·최종 RC는 제외한다.

현재 판정(2026-10-13): 개인 로컬 첨부 수명주기 계획 A1~A4를 완료했다. 저장 안전성은 task045, 삭제·복구/D1은 task046~049, 기존 Assets는 task050~054, 최신 실제 삭제 중단 UI 재시도·restart exact 저장 결과는 [task076](../../../.tasks/phase030/task076.md)이 소유한다. [Task077](../../../.tasks/phase030/task077.md)은 최종 문서/색인·전체TS·unsigned app/DMG receipt·공식5stage·actual WebView 규모·자원 정리와 요구별 증거 감사를 통과했다. Rust/storage unchanged 범위의 전체2677PASS(task069)와 조건별 성능(task057~067)을 구분해 승계하며 재실행하지 않은 과거 결과를 새 측정으로 주장하지 않는다. Source/app/DMG identity와 실제 조건은 [MVP_RELEASE](../../../MVP_RELEASE.md)가 소유한다. 완료는 승인된 same-Mac 자동 범위이며 clean-machine·사람 GUI·production Keychain·서명/공개 RC·host 안정성 인증이 아니다. 이전 실패·phase001~029를 보존하고 MCP·신규 API·타 컴퓨터·유예 플랫폼을 자동 활성화하지 않는다.





### 최근 완료 작업: 문서·첨부 무손실 기능 계약

[완료 계획](../../../.tasks/phase014/plan.md): REQ-04/06/13과 관련 이력·지원 migration 범위의 공유 첨부→복원→백업/복구 흐름을 task004의 동일 source/app/DMG receipt로 검증했다. 합성 fixture의 두 문서 공유 asset, 한쪽 unlink 후 원본/다른 참조 보존, 과거 version 복원, workspace backup/restore, process restart 뒤 current에서 파생한 두 문서 제목 readback을 통과했다. 관련 Rust/Tauri 회귀와 release/serial 성능도 통과했다. 이는 해당 수직 기능 계획의 완료이며 다른 부분 구현 요구, 최종 RC, 사람 GUI·clean-machine 승인 완료가 아니다. 이전 문서/RC 계획은 `.tasks/phase013/`에 보관했다. task027은 별도 Quick Capture/topology/P1 historical baseline이다. [PROJECT](../../../PROJECT.md)는 요구 상태, [MVP_RELEASE](../../../MVP_RELEASE.md)는 artifact별 검증 근거를 소유한다.

### 최근 완료된 기능 계획: 개인용 로컬 핵심 기능

[보관된 완료 계획](../../../.tasks/phase020/plan.md)은 문서 작성·revision, 첨부, Graph/Canvas, 검색/local REST, Quick Capture/Inbox, 최초 실행/migration, workspace backup/restore와 same-Mac 통합 흐름을 검증했다. Task 018 migration 36/36, Task 019 backup/restore 115/115, Task 020 package contracts 124/124 및 동일 receipt의 app/DMG probe가 통과했다. 각 test count·receipt는 당시 identity에 귀속된다. 요구 상태는 [PROJECT](../../../PROJECT.md), artifact receipt는 [MVP_RELEASE](../../../MVP_RELEASE.md)가 소유한다.

### 현재 활성 기능 계획: 개인 로컬 첨부 수명주기 완결

현재 macOS 개인 로컬 첨부 원본 삭제 계획은 기능·같은 Mac 인수·문서/자원 감사까지 완료했다. D1: current Document와 archived 포함 current Canvas 참조 0에서만 삭제하고 history·기존 backup/export를 보존한다. 원본 없는 restore는 BlockedMissingAssets no-write이며 이후 backup에 삭제 bytes를 포함하지 않는다. 요구 상태는 [PROJECT](../../../PROJECT.md), artifact별 근거는 [MVP_RELEASE](../../../MVP_RELEASE.md), 완료 범위/조건은 [계획](../../../.tasks/phase030/plan.md)을 따른다. 별도 설치·수동 GUI·공개 릴리스/다음 제품 범위는 새로운 승인 전 자동 진행하지 않는다.

아래 P0~P3의 날짜·수치는 당시 구현/검증 기록이지 최신 RC 통과가 아니다. P4~P6은 자동 다음 작업으로 활성화되지 않는다. 

현재 MCP 범위: 사용자의 최신 결정에 따라 MCP는 이번 개발·릴리스 범위에서 제외/유예한다. P0/P4 이후의 API·MCP 항목은 기존 계약 또는 장기 목표의 기록이며 새 기능 작업·전용 release gate를 자동으로 활성화하지 않는다. worktree에 관련 source/tests가 있다는 사실도 제품 지원이나 RC 인증을 뜻하지 않는다. 현재 범위는 README, PROJECT 요구사항 상태표, ROADMAP의 현재 상태, MVP_RELEASE를 따른다.

### P0. Product, Search and External Access Contracts

목표: 개인/회사 mode, 공통 지식 조회, 검색 SLO, 권한, API/MCP 공개 범위를 실행 가능한 계약과 테스트 기준으로 고정한다.

산출물:

- `PersonalLocalWorkspace`와 `SharedWorkspace` capability 계약
- UI/API/MCP/LLM이 공유할 `SearchKnowledge`, `ReadCurrentKnowledge`, `ListRelatedKnowledge`, `CaptureNote` 경계
- current-only 검색, citation anchor, freshness revision, opaque cursor, fail-closed permission 계약
- 로컬 10k·회사 100k fixture와 p95 성능·index freshness 측정 계약
- local stdio MCP와 remote Streamable HTTP MCP, REST/OpenAPI의 read/search-first scope
- `PROJECT.md`, `ROADMAP.md`, `AGENTS.md`, `README.md`의 새 범위 동기화

완료 기준: 구현 엔진을 선택하지 않고도 P1 후보를 동일 fixture로 비교하고, 어떤 client도 core usecase를 우회하지 못하는 계약 테스트가 존재한다.

### P1. Incremental High-Performance Search Core

목표: 현재 snapshot 전체 read/write와 선형 본문 scan을 rebuild 가능한 증분 검색 projection으로 교체한다.

범위:

- 실제 한글/영문 corpus에서 SQLite FTS5와 Tantivy를 같은 benchmark로 비교
- 선택 엔진을 `SearchIndexPort` 뒤의 embedded local adapter로 구현
- 저장·삭제·복원·제목·태그·asset 변경의 idempotent upsert/delete
- stable ranking, bounded snippet, pagination, index revision과 손상 재구축
- permission filter를 전체 결과 조회 후 메모리에서 적용하지 않는 query adapter

게이트:

- local 10k 문서 UI search p95 150ms 이하
- shared 100k 문서 API/MCP search p95 300ms 이하
- durable commit 후 검색 반영 p95 1초 이하
- 검색 시 canonical body/history 전체 scan 0회
- 삭제·권한 철회 결과 fail-closed

현재 evidence: 2026-08-18 actual release probe가 FTS5/Tantivy를 같은 local-10k/shared-100k corpus fingerprint와 12 scenario로 비교했다. FTS5는 local p95 search/freshness 1/0ms, shared 11/4ms, 14 packages·14,794,752/78,921,728 bytes였고 Tantivy는 2/2ms, 13/134ms, 103 packages·60,686,336/195,182,592 bytes였다. approved GPLv3/별도 서면 commercial compatibility gate와 resource-first rule로 FTS5를 선택했다. shared 결과는 listener·server deployment 인증이 아니라 offline mapper capability evidence다. Latest task025 acceptance on macOS 27.0 arm64 measures selected `DesktopV2KnowledgeSearchRuntime`/safe mapper local-10k UI search p95 15.073ms (10,000 documents·5,000 asset metadata·20 warm-up/200 samples, ≤150ms) and actual loopback REST local-10k search/read p95 12.265/6.522ms (10,000 documents·20 warm-up/200 samples, each ≤300ms). The dev-only candidate freshness measurement (<1ms; integer display 0) is historical. Detailed source identity and host/package boundaries are in `MVP_RELEASE.md` Current Release Evidence; these do not certify packaged WebView on clean macOS 26.

### P2. Quick Capture and Inbox

목표: 앱 어느 route에서도 생각을 즉시 Markdown 문서로 저장한다.

범위:

- 앱 전역 단축키와 menu-bar quick capture
- 한 줄/짧은 Markdown, URL과 선택 텍스트 입력
- 기본 `Inbox` 분류와 `capture_origin`, `captured_at` metadata
- 즉시 durable save, 검색 반영, 재시작 readback
- 기존 Milkdown 문서에서 이어 편집

별도 메모 저장 모델을 만들지 않으며 Canvas text node를 Inbox 문서의 대체 저장소로 사용하지 않는다.

현재 evidence: 2026-08-18에 unsigned macOS package에서 `⌥⌘N`, status-bar entry, main-window hide와 explicit quit을 사용자 확인했다. CaptureNote는 canonical Markdown과 Inbox metadata를 idempotent하게 저장하며 draft recovery, restart·backup/restore, 10k Inbox p95 300ms, capture durable-success p95 300ms와 existing FTS5 freshness 경로를 검증했다. signing/notarization, login item, REST/MCP write와 타 플랫폼 package는 포함하지 않는다.

### P3. Personal-Local REST API Read/Search

목표: local machine의 명시적으로 허용된 client가 desktop UI와 같은 current 검색·읽기·연결 결과를 사용한다.

범위:

- versioned REST API와 OpenAPI contract
- desktop-owned `127.0.0.1:0` listener와 actual bound endpoint
- one-time Keychain bearer, audit/rate/size bound와 current-only REST routes
- document/asset resource URI와 structured output/resource link
- read/search/query 최소 scope, audit, rate/size bound와 안전한 오류

완료 evidence: actual HTTP contract/lifecycle tests, unsigned macOS same-receipt enable/search/read/disable smoke, and task004 latest-source loopback HTTP local-10k performance (search/read p95 21.258/7.006ms, 20 warm-ups/200 samples, ≤300ms). task003 15.115/7.946ms, task027 14.617/8.856ms and 38/14ms values remain historical. MCP, remote Streamable HTTP, shared server, write API와 AI client integration은 별도 승인 전까지 deferred다.

### P4. Single-Organization Shared Knowledge Store

목표: 한 회사가 자체 운영할 수 있는 공유 지식 저장소를 제공한다.

범위:

- server composition의 production adapter와 migration
- 사용자·그룹·역할·service account
- workspace/collection/document/asset/canvas permission
- permission-aware Web search/read/quick capture
- audit, backup/restore, optimistic concurrency와 recovery
- HTTPS 원격 API/MCP, OAuth 2.1 resource/audience 검증

실시간 공동 편집, SaaS 멀티테넌시, 과금과 관리자 플랫폼은 포함하지 않는다.

### P5. LLM Wiki

목표: 권한이 허용된 current knowledge만 사용해 인용과 최신성이 확인되는 답변을 생성한다.

범위:

- stable heading/block citation projection
- keyword와 semantic candidate 병합 및 context budget
- answer job state machine, provider port와 optional provider setup
- 문서별 citation, source freshness, stale/deleted/denied source 제거
- 답을 찾지 못할 때의 근거 있는 refusal
- 한글/영문 retrieval quality와 citation accuracy evaluation

LLM은 검색 코어의 소비자이며 keyword search의 availability와 latency를 막지 않는다.

### P6. Knowledge Operations and Connectors

목표: 저장된 지식의 신뢰도와 활용도를 지속적으로 관리한다.

범위:

- owner/reviewer와 검증됨·검토 필요·오래됨 상태
- 중복·고아·깨진 링크·지식 gap 탐지
- 검색 실패와 사용 빈도의 privacy-safe 분석
- Slack, Teams, Drive, Confluence 등 connector ingestion
- source freshness, 원본 링크, sync failure/retry/recovery

connector별 원본은 외부 source authority를 보존하고 Cabinet canonical document와 동기화 상태를 명시적으로 구분한다.

## 4. Dependency and Promotion Rules

```text
P0 contracts
  -> P1 fast search
       -> P2 quick capture
       -> P3 local REST (MCP deferred)
            -> current unsigned RC hardening
                 -> [new explicit approval required] P4 shared workspace
                      -> P5 permission-aware LLM Wiki
                           -> P6 knowledge operations/connectors
```

- P2와 P3는 P1 검색 contract가 안정된 뒤 독립 진행할 수 있다.
- P4는 production permission-aware search adapter 없이 시작하지 않는다.
- P5는 citation anchor, index freshness와 permission revocation gate가 통과하기 전 회사 범위로 승격하지 않는다.
- 각 우선순위의 release claim은 같은 source/app/server artifact에서 자동·수동 evidence를 다시 생성한다.

## 5. Global Constraints

- canonical 저장 형식은 Markdown source다.
- current 조회와 history 조회를 분리한다.
- local 기본 실행에 외부 DB, 외부 검색 서버, Git CLI, Node.js, 수동 환경 설정을 요구하지 않는다.
- public API/MCP DTO에 내부 파일 경로, snapshot path, version pointer와 원문 로그를 노출하지 않는다.
- 검색과 permission은 query port에서 함께 적용하고 전체 후보를 application memory에서 후처리하지 않는다.
- 데이터 write, projection, index 갱신과 recovery는 idempotent operation과 명시적 상태 전이를 사용한다.
- TDD, Tidy First, Layered/Clean Architecture와 `AGENTS.md`의 로그·설정·보안 정책을 모든 단계에 적용한다.

## 6. Explicitly Deferred

- SaaS 멀티테넌시와 과금
- 실시간 공동 편집
- SSO/SCIM과 범용 관리자 콘솔
- iOS/Android 제품과 Windows/Linux native 인증
- plugin marketplace
- 무제한 write-capable MCP agent
- MCP listener, remote/shared REST deployment와 write API
- Graph 외형 효과의 추가 확장

