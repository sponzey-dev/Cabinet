# P1 Incremental High-Performance Search Core Plan

작성일: 2026-08-16  
기준 문서: `AGENTS.md`, `PROJECT.md`, `ROADMAP.md`, `README.md`, `SCHEDULE.md`  
이전 계획: `.tasks/phase008/plan.md` (P0 완료)

## 1. Goal and Scope

P1은 `DurableLocalSearchIndex`의 snapshot 전체 I/O와 선형 본문 scan을 자동 초기화·증분 갱신·손상 재구축 가능한 embedded projection으로 교체한다. macOS 검색 UI와 P0 v2 `KnowledgeSearchPort`는 같은 엔진을 사용하고 후속 consumer도 core 계약을 우회하지 않는다.

포함:

- FTS5와 Tantivy를 동일한 10k/100k, 한글·영문·Unicode, relevance·permission·증분 fixture로 비교해 하나를 선택
- current Markdown 문서의 제목·본문·태그와 current asset metadata의 증분 upsert/delete
- 승인된 제목·본문·태그·asset metadata 부분 문자열 검색, stable ranking, bounded snippet, opaque resource/cursor, source/index revision
- 저장·삭제·복원·제목·태그·asset 변경과 권한 철회의 commit-to-search, idempotency와 fail-closed freshness
- shadow rebuild, 검증, 원자적 활성화, crash recovery와 자동 rebuild
- engine-side permission filter, macOS desktop legacy/v2 search 전환, shared 100k 오프라인 evidence

제외:

- shared server, production identity/RBAC, HTTP/MCP listener와 network deployment
- LLM 호출, embedding/vector/semantic search, fuzzy/오타 교정
- history, 첨부 원본 bytes와 raw/logical filesystem path를 검색 content·snippet·public result로 사용
- Web/iOS/Android/Windows/Linux 구현·인증, SaaS와 실시간 협업

## 2. Current Plan Assessment

- P0 root 항목 55개를 `.tasks/phase008`에 보관했고 기존 phase는 유지했다. P0 trusted context, current-only DTO, opaque locator/cursor, 성능 evidence와 REST/MCP schema는 P1 입력이다.
- `durable_local_search_index.rs`는 query마다 snapshot을 선형 scan하고 write마다 전체 snapshot을 다시 쓴다. `SearchProjectionWriter`는 이미 durable `ProjectionWorkRepository`/worker를 통해 document change를 처리하지만 parser의 tag metadata를 버린다. P1은 이 경로를 확장하며 중복 work repository를 만들지 않는다.
- asset 검색은 `DesktopAssetSearchRuntime`이 매 요청마다 `DurableAssetMetadataCatalog` 전체를 page 순회해 in-memory `LocalAssetSearchIndex`를 만든다. asset metadata용 durable projection write/event identity는 없어 P1에서 additive contract가 필요하다.
- P0 evidence contract는 P1 task001에서 sample count, warm-up, consumer latency boundary와 environment를 보존하도록 확장됐고, required scenario는 12개다. 이 contract는 측정값의 유효성을 검사할 뿐 candidate engine의 실제 p95·resource·gold ranking evidence나 후보 선택을 만들지는 않는다.
- P1 task002는 10k document/5k asset의 deterministic synthetic fixture와 12개 scenario catalog를 추가했고, 이후 candidate runner는 두 engine의 ingest·visibility·disk/resource 측정을 수행한다. 다만 현재 scorecard decision test는 완성된 evidence와 hard-gate 결과를 caller가 공급한 값으로 받아 검증한다. 실제 같은 runner/probe 결과로 hard gate를 도출해 두 후보를 한 번에 선택하는 계약은 아직 없다.
- FTS5 adapter는 durable document/asset projection, relevance tier, bounded snippet, revision-bound opaque cursor를 구현했고 desktop v2 및 in-process MCP mapper에서 사용된다. 2026-08-18 actual release probe는 FTS5/Tantivy의 local-10k와 shared-100k 같은 fingerprint·12-scenario evidence를 비교했고, approved dual-license record까지 포함해 FTS5를 selected engine으로 결정했다. Tantivy는 benchmark-only deferred candidate이며 production composition은 FTS5를 유지한다.
- 기존 legacy test는 logical path-only match와 path snippet fallback을 요구하지만 승인된 P1 검색 content는 title/body/tag/asset metadata다. Phase 2에서 path는 navigation callback에만 남기고 path-only 검색과 snippet fallback을 제거하되 v2/public DTO 안전성을 회귀한다.
- 기준 문서는 P1을 active plan으로 갱신돼 있다. README의 selected FTS5 performance statement는 provisional implementation의 measured evidence일 뿐 MCP listener/server deployment 또는 candidate selection 인증이 아님을 유지한다. `SCHEDULE.md:49`의 `SearchIndexPort`는 literal symbol이 아니므로 실제 `SearchIndex`, `KnowledgeSearchPort`, `PermissionAwareSearchIndex`, `AssetSearchIndex` 계약으로 구현한다.
- corrupt selected SQLite file은 desktop runtime에서 `PROJECTION_SEARCH_INDEX_UNAVAILABLE`로 fail-closed한다. fixture-level rebuild/reconcile seam은 존재하지만 desktop bootstrap은 workspace를 열거하거나 durable recovery status를 소유하지 않는다. 따라서 실제 앱 시작 자동 rebuild는 아직 완료되지 않았다.

확정 요구:

- macOS local 검색을 선택된 embedded engine으로 실제 전환하고 shared 100k는 오프라인 성능·권한 검증까지만 수행한다.
- 문서 current 제목·본문·태그와 asset metadata를 검색하며 기존 부분 문자열 검색을 유지한다.
- 두 후보가 필수 정확성·보안·성능 gate를 통과한 뒤 배포·복구·운영 비용이 낮은 후보를 선택한다.
- shadow rebuild 후에만 활성화하고 stale/corrupt 상태를 canonical/history full scan으로 숨기지 않는다.

위임된 가정:

- 별도 RAM·disk 절대 상한 대신 package/index 크기, peak memory와 build/rebuild 시간을 측정해 선택 점수에 포함한다.
- 두 후보가 동률이면 macOS runtime·패키징 의존성이 단순한 후보를 선택한다.

승인된 연동·확장: desktop legacy `SearchIndex` compatibility와 v2 `KnowledgeSearchPort`, future shared/API/MCP/LLM query가 선택 engine adapter를 공유한다.

제외·후속 후보: semantic/vector/fuzzy 검색, production shared permission/identity, 원격 transport와 다른 플랫폼 인증.

라이선스/선택 결정: 저작권자는 GPLv3 오픈소스 배포와 별도 서면 상용 라이선스를 병행하는 듀얼 라이선스를 승인했다. root `LICENSE`, Cargo `GPL-3.0-only` metadata와 `COMMERCIAL-LICENSE.md` 고지가 이를 일관되게 표현한다. 2026-08-18 actual release probe에서 두 후보는 같은 local-10k/shared-100k fingerprint, 12 scenario, license/Rust gate를 통과했다. FTS5는 local p95 search/freshness 1/0ms, shared 11/4ms, 14 packages·14,794,752/78,921,728 bytes였고 Tantivy는 2/2ms, 13/134ms, 103 packages·60,686,336/195,182,592 bytes였다. resource-first rule로 FTS5를 selected, Tantivy를 deferred로 기록한다. shared 수치는 offline mapper capability evidence이며 listener/server release claim이 아니다.

## 3. Architecture and Boundaries

```text
Canonical current document / asset metadata / permission change
  -> durable projection work + idempotent operation identity
  -> projection lifecycle usecase
  -> search projection write/query ports
  -> selected embedded engine adapter
  -> SearchIndex compatibility + KnowledgeSearchPort safe page

Desktop / future REST·MCP·LLM
  -> TrustedAccessContext -> SearchKnowledge -> permission-aware query port
```

- Domain/usecase는 SQLite, Tantivy, filesystem, tokenizer와 engine query type을 모른다. 후보·선택 engine, durable files와 migration은 infrastructure adapter가 소유한다.
- canonical current Markdown과 current asset metadata가 authority다. 검색 index, permission terms, snippets와 revision은 삭제·재구축 가능한 projection이며 history는 별도 경계를 유지한다.
- document change는 기존 `ProjectionWorkIdentity`/repository/worker/`SearchProjectionWriter`를 재사용한다. asset metadata는 `DocumentId`/`VersionId`로 위장하지 않고 `AssetId`와 metadata digest 또는 tombstone operation으로 식별하는 additive work contract를 사용한다.
- canonical commit 이후 projection handoff의 성공/실패를 typed outcome으로 확인하고 durable work 또는 recovery journal 중 하나가 남았음을 검증한다. 기존 fire-and-forget `DocumentChangeEventPublisher::publish`와 desktop `publish_checked` 사이에서 enqueue 오류가 유실되지 않게 하되 projection 실패로 canonical save를 rollback하지 않는다.
- create/update는 canonical commit 뒤 idempotent work를 처리한다. current 삭제는 expected-version guard 아래 current projection 삭제 -> `DocumentDeleted` fan-out/work durability -> current pointer 삭제 순서를 보존하고, 중간 실패는 `RecoveryRequired`로 같은 operation을 재개한다. restore는 새 version/current 전환뿐 아니라 검색·링크·Graph·attachment projection의 새 version readback까지 일치해야 `Completed`다.
- document tag는 UI DOM이나 engine parser가 아니라 기존 canonical Markdown parser의 bounded metadata를 projection record로 전달한다. asset은 current durable catalog의 안전한 filename/media-type metadata만 index한다.
- query는 index와 permission 조건을 함께 제한한다. 전체 candidate를 반환한 뒤 application memory에서만 권한을 적용하는 구현은 금지한다.
- mixed document/asset ranking은 engine-neutral relevance tier로 고정한다: exact primary label(document title/asset safe display name), partial primary label, normalized tag exact/partial, body 또는 safe media-type match 순이다. 같은 tier는 normalized visible label, source kind, opaque stable resource key로 결정하고 engine raw score를 public 계약이나 cursor에 노출하지 않는다.
- snippet은 engine HTML/highlight가 아닌 Unicode-safe bounded plain text다. document는 canonical Markdown의 일치 문맥, asset은 승인된 safe metadata만 사용하며 path·내부 ID·version/storage locator를 합성하거나 fallback으로 노출하지 않는다.
- engine commit과 함께 opaque source/index revision 및 current-reference manifest를 원자적으로 갱신한다. query는 content 전체 hash를 다시 계산하지 않고 O(1) manifest를 읽으며 cursor는 이 revision에 결합한다.
- pagination은 revision-bound opaque search-after cursor를 사용하고 offset/skip 기반 deep-page scan을 금지한다. rebuild·mutation 이후 이전 cursor는 fail-closed하고 같은 revision의 page 연속 조회는 중복·누락 없이 bounded cost를 유지하며 public DTO에 raw path, document/asset/version/storage identity가 없다.
- current-reference catalog는 source kind를 포함해 document와 asset handle 충돌을 막는다. document handle만 기존 `ReadCurrentKnowledge` Markdown 경계로 해석하고 asset handle은 macOS asset metadata/open presenter로 보낸다. P1 외부 mapper는 asset을 검색할 수 있지만 P3의 versioned asset-read 계약 전에는 asset handle을 Markdown current-read 가능하다고 주장하지 않는다.
- rebuild 중에는 current revision과 일치하는 검증된 projection만 읽을 수 있다. 그렇지 않으면 degraded/recovery 상태를 반환하고 body/history scan으로 fallback하지 않는다.
- local app data directory와 schema는 최초 실행에 자동 초기화한다. runtime 설정은 bootstrap에서 한 번 검증해 주입하고 외부 DB/search service·수동 환경 설정을 요구하지 않는다.

## 4. Cross-Cutting Rules

- **P1-TDD**: ranking, Unicode, permission, revision, idempotency, crash/rebuild와 adapter contract의 실패 테스트를 먼저 작성하고 최소 구현 후 회귀한다.
- **P1-TIDY**: legacy snapshot seam 정리, 이름 변경과 fixture 추출은 동작 변경과 분리하고 각각 기존 테스트를 통과시킨다.
- **P1-BOUNDARY**: 의존 방향은 infrastructure/adapter -> port/usecase/domain이다. engine type·query·error는 port/public DTO에 누출하지 않는다.
- **P1-IO-CONFIG**: DB/index/filesystem I/O는 adapter, 경로·engine config 조립은 bootstrap에 둔다. 기본 실행에 외부 서비스나 수동 설정을 추가하지 않는다.
- **P1-LOG**: Product Log에는 operation, 상태, count, latency bucket과 stable error만 기록한다. query/title/body/path/token은 금지하고 상세 benchmark는 Development Log로만 남긴다.
- **P1-STATE**: 기존 item work의 `Pending/Indexing/Ready/RetryScheduled/Failed`는 유지한다. 별도 generation lifecycle은 `Absent -> Building -> ShadowReady -> Validating -> Active`와 `Degraded/Rebuilding/RecoveryRequired`를 pure transition으로 두고 bounded 자동 재시도 소진 후 명시적 repair만 허용한다.
- **P1-PERF**: candidate/engine·schema·corpus/source/app fingerprint, OS/arch, release profile, latency boundary와 sample count를 evidence에 둔다. scenario별 warm-up 20회 후 query 200회, mutation 100회를 측정하고 first/deep page 및 concurrent reader+single-writer를 분리한다. local UI action→render-model p95 150ms, shared offline REST/MCP payload mapper→safe response p95 300ms, commit-to-search p95 1초, query canonical/history/catalog full scan 0회와 offset 비례 비용 0회가 hard gate다.
- **P1-DOC**: 변경한 의미 있는 source 디렉터리의 `source.md`, public port와 비자명한 lifecycle/security declaration을 같은 변경에서 동기화한다. `source.md`는 탐색 캐시이며 source/test/schema로 검증하고 generated/vendor/build output은 제외한다.

## 5. Implementation Phases

### Phase 1. Measured Evidence Contract and Candidate Decision

- 목표/범위: P0 descriptor를 versioned realistic content generator와 gold query/rank corpus로 materialize하고 FTS5/Tantivy evidence를 같은 fingerprint에서 생성해 하나를 선택한다. 실제 사용자 원문은 사용하지 않는다.
- 변경 경계: core evidence/relevance policy, platform runner와 feature-gated candidate infrastructure를 보완한다. 이미 존재하는 provisional FTS5 composition과 public DTO를 최종 선택으로 승격하지 않는다.
- RED/GREEN: 먼저 task003의 `measure_resources` 누락을 compile-failing test로 고정하고 ephemeral disk build/rebuild, index bytes, elapsed time와 typed failure를 구현한다. 이어 descriptor-only/simulated evidence, sample·boundary·environment 누락, fingerprint 불일치, 한글 NFC/영문 case/1자·부분 문자열, mixed document/asset gold rank, deep cursor, asset permission, zero result, mutation, corruption·concurrent read/write scenario 누락을 실패시킨다. 후보 결과는 raw engine score/order가 아니라 gold relevance tier와 revision-bound search-after page를 비교하는 engine-neutral assertion으로 변환한다.
- 검증/완료: 10k와 100k의 같은 corpus fingerprint에서 두 후보 모두 12개 scenario를 실행하고 local UI/shared offline mapper boundary별 evidence를 생성한다. 각 후보에 package footprint, disk index bytes, peak memory, initial/rebuild time, first/deep p95, mutation p95, permission/delete correctness, license와 Rust 1.94/macOS release build compatibility를 기록한다. 실제 runner/probe output에서 hard gate를 계산하고, 그 입력 fingerprint와 resource probe를 decision record에 결합한다. compile/test failure, caller-supplied scorecard 값 또는 raw engine order 비교만으로는 선택할 수 없다. hard gate 통과 후보만 최종 선택할 수 있으며 그 전의 composition은 provisional이다.
- 중단: corpus fingerprint가 다르거나 결과 정확성·삭제·권한 gate가 실패하면 성능 수치로 선택하지 않는다.
- 규칙: `P1-TDD`, `P1-BOUNDARY`, `P1-IO-CONFIG`, `P1-LOG`, `P1-PERF`, `P1-DOC`.

### Phase 2. Selected Embedded Projection Adapter

- 목표/범위: 최종 선택 engine으로 document/tag/asset metadata를 증분 저장하고 legacy/v2 query 계약을 만족하는 embedded adapter를 완결한다. 현재 FTS5 adapter는 이 phase의 provisional implementation이며 Phase 1 decision record 없이 탈락 후보 제거·최종 selected 표기를 하지 않는다.
- 변경 경계: projection write/query port, infrastructure adapter와 mapper만 변경하며 domain과 public REST/MCP schema는 유지한다.
- RED/GREEN: idempotent document/asset upsert/delete, parser tag 전달, source-kind filter, engine-neutral mixed rank, plain-text snippet, search-after page, path-only non-match, stale cursor, O(1) revision manifest, kind-aware opaque locator, concurrent reader/writer, restart와 no-full-scan을 먼저 실패시키고 schema/analyzer/query mapping을 구현한다.
- 검증/완료: current revision에서 legacy/v2 결과 의미가 일치하고 path는 navigation callback에만 남는다. document/asset mutation은 전체 rewrite 없이 반영되고 first/deep query path는 indexed projection이며 reader는 crash 중에도 이전 또는 새 verified generation만 본다.
- 중단: engine locator/score가 public DTO에 누출되거나 부분 문자열 호환성을 위해 query-time canonical scan이 필요하면 adapter schema/analyzer를 재설계한다.
- 규칙: `P1-TDD`, `P1-TIDY`, `P1-BOUNDARY`, `P1-IO-CONFIG`, `P1-LOG`, `P1-DOC`.

### Phase 3. Incremental Lifecycle, Cutover and Recovery

- 목표/범위: 저장·삭제·복원·제목·태그·asset 변경을 durable projection work로 연결하고 shadow build·검증·원자적 activation·자동 rebuild를 구현한다. bootstrap이 canonical current catalog를 안전하게 열거할 수 있는 workspace enumeration port와 durable recovery status/operation ownership을 명시한다.
- 변경 경계: 기존 document projection enqueue/repository/worker와 desktop checked handoff를 확장하고 asset import·metadata archive/delete 성공 경계에 additive asset work를 연결한다. fallible dispatch/recovery record, generation manifest/state machine과 selected adapter를 조립하며 canonical commit ownership은 바꾸지 않는다.
- RED/GREEN: enqueue 직전/중간 실패, crash, duplicate/out-of-order document·asset work, delete fan-out/pointer 실패, restore projection readback 불일치, activation 실패, corrupt manifest/index, workspace enumeration failure, bounded retry 소진, deleted/stale leak와 restart recovery를 먼저 실패시키고 idempotent transition·atomic manifest·readback을 구현한다.
- 검증/완료: canonical document/asset commit은 durable work 또는 retryable recovery record를 남기고 p95 1초 안에 searchable revision에 도달한다. 삭제·권한 철회 lag는 visibility barrier로 즉시 fail-closed하고 restore는 모든 current projection readback이 새 version과 일치한 뒤에만 완료한다. 실패 시 current data/history는 보존되고 bootstrap은 대상 workspace와 recovery status를 숨기지 않은 채 같은 operation 또는 explicit repair로 재개된다.
- 중단: projection 실패가 canonical data를 rollback/delete하거나 rebuild 중 미검증 결과를 노출하면 activation을 금지한다.
- 규칙: `P1-TDD`, `P1-BOUNDARY`, `P1-IO-CONFIG`, `P1-LOG`, `P1-STATE`, `P1-PERF`, `P1-DOC`.

### Phase 4. Permission Query and macOS Search Cutover

- 목표/범위: selected engine query에 workspace·permission 조건을 포함하고 desktop legacy/v2 검색을 활성 projection으로 전환한다. shared 100k는 합성 permission fixture만 검증한다.
- 변경 경계: `PermissionAwareSearchIndex`, local owner policy, explicit document/asset visibility projection, desktop composition과 compatibility mapper를 연결하며 production shared identity/server는 추가하지 않는다. asset visibility를 document association이나 filename으로 추론하지 않는다.
- RED/GREEN: 다른 workspace, insufficient scope, hidden/deleted/revoked document·asset, permission revision lag, asset handle의 Markdown read 거부, recovery UI, route 전환과 legacy/v2 rank drift를 먼저 실패시키고 engine-side filter와 composition switch를 구현한다.
- 검증/완료: desktop UI action→controller render-model과 v2 transport가 같은 revision·순위를 사용하고 local 10k p95를 통과한다. REST/MCP는 listener 없이 trusted-context mapper→usecase→output mapper의 shared 100k p95를 측정한다. 권한 조건은 engine query plan에 있고 asset result는 local asset presenter로 안전하게 열리며 `IndexStale/RecoveryRequired`는 query·route context를 보존한 복구 가능 메시지로 표시된다.
- 중단: 전체 candidate ID/body를 application memory로 읽어 권한을 거르거나 current macOS workflow가 회귀하면 cutover를 되돌리고 query adapter를 수정한다.
- 규칙: `P1-TDD`, `P1-TIDY`, `P1-BOUNDARY`, `P1-LOG`, `P1-PERF`, `P1-DOC`.

### Phase 5. Release Evidence and Documentation

- 목표/범위: current fingerprint에서 성능·복구·패키징·전체 회귀 evidence를 확정하고 P2/P3가 재사용할 검색 capability를 문서화한다.
- 변경 경계: benchmark evidence, capability matrix, source indexes와 기준 문서만 최종 동기화하며 새 product scope를 활성화하지 않는다.
- RED/GREEN: fingerprint/sample/boundary mismatch, shared-release 오표시, loser dependency 잔존, derived engine files의 authoritative backup 오분류, restore 뒤 rebuild 누락, path/secret log, source index 누락과 P0-active status drift를 gate가 거부하게 한다.
- 검증/완료: Rust workspace, desktop TypeScript/assets, selected engine benchmark, clean app-data initialization/rebuild, search rebuild metadata만 포함한 package backup과 clean restore rebuild, macOS package smoke, source path/link와 `git diff --check`가 같은 fingerprint에서 통과한다. long-running terminal의 retained final exit으로 workspace test를 확인하고, current package runner와 `cargo-tauri` availability를 명시적으로 확인한다.
- 중단: shared offline evidence를 production server evidence로 표시하거나 실제 macOS package에서 외부 DB/service/manual config가 필요하면 완료하지 않는다.
- 규칙: 모든 P1 규칙.

## 6. Risks and Decisions

- FTS5/Tantivy feature 차이를 core 계약으로 끌어올리지 않는다. 후보별 analyzer/query mapping으로 같은 relevance fixture를 만족시킨다.
- 기존 path-only 검색과 path snippet은 승인된 P1 field set에 없으므로 제거한다. 내부 `DocumentPath`는 navigation callback과 legacy storage mapping에만 남고 v2 rank/snippet/revision content에는 포함하지 않는다.
- arbitrary partial matching은 index-time token strategy로 해결하며 query-time body scan을 허용하지 않는다. 1자 query가 SLO를 깨면 bounded prefix policy를 별도 evidence로 제안하고 임의 변경하지 않는다.
- index는 derived data이므로 destructive canonical migration을 하지 않는다. rollback은 current revision과 fingerprint가 일치하는 검증된 projection으로만 가능하다.
- engine index bytes는 authoritative backup 대상이 아니며 기존 `SearchRebuildMetadata` 분류를 유지한다. restore·upgrade는 canonical current와 asset metadata에서 shadow rebuild하고 verified activation 전까지 이전 verified generation을 보존한다.
- P0의 `ReadCurrentKnowledge`와 OpenAPI `CurrentKnowledge`는 Markdown document 전용이다. P1 asset search handle은 local asset action과 safe search output까지만 보장하며 외부 asset current-read/resource link는 P3의 versioned additive 계약으로 남긴다.
- shared 100k permission evidence는 engine/query capability 증거일 뿐 server, identity, RBAC 또는 release 인증이 아니다.
- 선택 engine의 schema 변경은 versioned projection directory에 새 shadow index를 만든 뒤 교체하며 in-place 비가역 upgrade를 기본값으로 삼지 않는다.
- 듀얼 라이선스는 기술 점수로 결정하지 않는다. 오픈소스 배포는 GPL-3.0-only이고 GPL과 다른 상용 권리는 별도 서면 계약으로만 부여된다. candidate-bound license/Rust compatibility record가 두 배포 경로와 일치하는지 확인한 뒤 current runner/probe hard gate로 FTS5를 selected, Tantivy를 deferred로 결정했다.

## 7. Definition of Done

- [x] 저작권자 배포 라이선스 결정과 versioned realistic corpus·gold rank fixture, 명시된 sample·environment·consumer boundary의 FTS5/Tantivy actual-runner evidence가 같은 fingerprint에서 derived hard gate를 계산해 FTS5를 결정한다.
- [x] 선택 engine만 production dependency/composition에 남고 외부 DB/search service·수동 설정 없이 clean app data에서 자동 초기화된다. Evidence: task019/070, desktop normal dependency tree contains FTS5's `rusqlite` and no Tantivy; current clean-profile package smoke passes.
- [x] 기존 document projection work를 재사용하고 additive asset work가 import/archive/delete를 식별해 title/body/parser tag/asset metadata upsert/delete를 전체 rewrite 없이 idempotent하게 반영한다. Evidence: task020/021/027/028 durable FTS5 document·asset worker and reopen/tombstone tests.
- [x] 한글/영문/Unicode와 부분 문자열 relevance, mixed document/asset engine-neutral rank, plain-text bounded snippet, revision-bound search-after pagination이 deterministic first/deep-page 중복·누락·비례 scan 방지 test를 통과한다. Evidence: task037–042 and `fts5_search_index_tests`, including Unicode safe snippet and opaque revision-bound cursor coverage.
- [x] local 10k UI action→render-model p95 150ms, shared 100k offline REST/MCP mapper→safe response p95 300ms, commit-to-search p95 1초와 query-time full scan 0회가 measured evidence로 통과한다. Evidence: task031 selected-composition local/shared acceptance and task069 same-fingerprint runner/probe result; shared evidence remains offline mapper only.
- [x] enqueue 실패는 durable recovery로 관찰되며 삭제 순서와 restore projection readback 계약을 지킨다. 삭제·권한 철회·workspace/scope mismatch·stale permission/index revision이 hidden document/asset을 노출하지 않고 fail-closed한다. Evidence: task012–014, task020/021/028, task029/030 and runtime recovery/readback contracts.
- [x] O(1) revision manifest, shadow validation/atomic activation, crash restart, corruption detection, workspace enumeration 기반 bounded automatic rebuild와 explicit repair가 canonical data 손실 없이 검증된다. Evidence: task050–056, focused `projection_runtime_tests` (9) and task070 current selected-engine recovery regression.
- [x] macOS legacy UI와 v2 search가 selected adapter를 사용하고 기존 편집·검색·Graph 및 공통 workspace shell 회귀가 없다. Evidence: task026/029, 932 desktop TypeScript tests, retained full Rust workspace exit 0 and current package UI/restart smoke.
- [x] kind-aware opaque handle은 document/asset 충돌이 없고 asset 결과는 macOS asset presenter에서 안전하게 동작한다. P0 document-only current-read와 REST/MCP public schema가 유지되며 engine type·raw path·internal ID가 외부 DTO/UI/log에 없다. Evidence: task023–030, v2 knowledge read/search runtime tests and in-process MCP safe mapper contracts.
- [x] search engine files는 rebuildable data로 backup/restore되고 clean restore·upgrade·concurrent read/write가 partial generation 노출 없이 검증된다. Evidence: task031 selected adapter lifecycle evidence, task034 cross-surface restart, task050–056 recovery lifecycle, and current package initial/restart smoke.
- [x] shared server/identity/listener, LLM/vector/fuzzy/history/attachment-bytes와 타 플랫폼이 완료로 오표시되지 않는다. Evidence: plan scope, task071/072 review and current public documents explicitly retain them as deferred/not deployed.
- [x] `PROJECT.md`, `README.md`, `ROADMAP.md`, `SCHEDULE.md`의 P0-active status drift와 dependency/license 표, capability/evidence 및 변경 범위 `source.md`가 source/test/schema와 동기화된다. Evidence: task067–069, task071 and current `git diff --check`; P1 selected/deferred, dual-license and current package evidence statements were reconciled.
- [x] Rust workspace의 retained final exit, desktop TypeScript/assets, current package runner로 실행한 macOS package smoke와 contract/document gates가 current fingerprint에서 통과한다. Current evidence: 932 TypeScript tests, retained `cargo test --workspace --locked --offline` exit 0, unsigned macOS package/binary smoke, package initial UI (200 samples, p95 37ms, 124 actions, 58 durable readbacks, 30 visual receipts) and restart readback exit 0; `git diff --check` passes.

## 8. Next Actions

1. FTS5 selected production dependency/composition에 Tantivy runtime dependency가 남지 않는지 확인하고, clean app data 자동 초기화와 selected projection recovery를 current fingerprint에서 재검증한다.
2. desktop bootstrap recovery의 workspace enumeration port와 durable recovery status/operation ownership을 설계·검증한다. corrupt index는 canonical current catalog reconcile로만 재구축하고, 임의 파일 삭제나 full history scan으로 복구하지 않는다.
3. retained workspace-test transcript 및 current package runner의 macOS smoke를 같은 fingerprint로 수집하고 selected FTS5 release evidence를 갱신한다.
