# P3 Local REST API Read/Search Plan

## 1. Goal and Scope

### Goal

macOS 개인용 로컬 데스크톱 앱에 사용자가 명시적으로 켜는 loopback 전용 REST v2 읽기 API를 제공한다. REST adapter는 데스크톱 앱과 같은 current document/asset/search/relation/recent 유스케이스와 저장 경계를 사용하며, 별도 서버나 독립 저장소 reader를 만들지 않는다. 포트는 운영체제가 자동 배정하도록 `0`으로 bind하고, 성공한 socket이 반환한 실제 endpoint만 설정 화면에 표시·복사한다.
### Active scope

- 검색, current 문서 조회, asset metadata 조회, 관련 문서 조회, 최근 문서 조회
- opt-in REST listener의 enable/status/disable과 앱 hide/quit/restart lifecycle
- `127.0.0.1:0` bind, OS-assigned port와 `http://127.0.0.1:{actual_port}` endpoint 노출
- versioned REST v2 JSON schema와 route registry에서 생성·검증되는 OpenAPI contract
- Keychain 보관 bearer와 고정 scope `{Search, Read, Query}`
- token 발급·일회 표시/복사·회전·폐기와 constant-time 검증
- 입력 크기, 결과 수, timeout/rate bound와 content-free audit
- 실제 HTTP client 기반 의미·보안·복구·성능·unsigned package smoke 검증
- local-10k fixture에서 대표 20회/200회 REST p95 300ms 목표 증거

### Explicitly deferred or excluded

- MCP 전체: bundled stdio, remote `/mcp`, IPC broker, MCP package/client/performance gate
- 이미 작성된 MCP 코드·테스트·증거의 삭제 또는 재작업. 이들은 이력으로 보존하되 현재 완료 조건에 포함하지 않는다.
- write API, 문서/asset 변경, LAN·인터넷 bind, remote/shared server
- 멀티 사용자, 조직/RBAC UI, SSO/SCIM, SaaS, 실시간 협업, AI 질의
- Web/iOS/Android/Windows/Linux 구현·인증, signing/notarization
- 사용자가 직접 편집해야 하는 환경 변수·설정 파일·고정 포트

## 2. Current Plan Assessment

### Confirmed decisions

- 기존 계획을 보존 갱신하는 **Update** 방식으로 진행한다. 새 phase archive는 만들지 않는다.
- 사용자의 명시적 결정에 따라 MCP는 일단 제외한다.
- 권장 endpoint 정책인 **OS-assigned loopback port**를 채택한다.
- REST listener는 데스크톱 프로세스가 소유한다. 동일 프로세스의 조립된 read usecase/repository를 주입받아 concurrent write와 current snapshot을 조정한다.

### Reusable evidence and verified gaps

- transport-neutral REST v1 mapper/golden, v2 typed URI와 공통 current-only usecase는 존재한다. `personal_local_rest_contract`의 exact five-operation registry와 registry-derived OpenAPI, endpoint-bearing lifecycle과 request gate는 task077–080의 focused test로 확인됐다.
- local bearer 생성·검증·폐기, Keychain adapter, listener lifecycle, audit/rate-limit의 공통 계약과 테스트 자산이 존재한다.
- current document catalog, FTS/search, relation/recent/asset metadata port와 local-10k fixture가 존재한다.
- 이전 MCP 작업과 `task076`의 snapshot 분석은 보존한다. 특히 독립 file-backed reader가 desktop write 중 coherent snapshot을 보장하지 못한다는 결과를 REST 조립 설계의 금지 근거로 사용한다.
- `personal_local_rest_access_guard`와 그 denial/rate/audit failure test가 작업 트리에 있으나, `task081`은 아직 focused GREEN 결과와 review 기록이 없다. 이 guard는 Phase 1의 첫 검증 대상이며, 완료 증거 전에는 구현 완료로 취급하지 않는다.
- 기존 `build_server_composition`은 review/auth/backup 같은 shared/write route를 등록한다. personal-local REST가 이를 재사용하지 못하도록 별도 exact allowlist composition이 필요하다.
- `cabinet-server`는 Hyper 1.10.1, hyper-util 0.1.20, Tokio 1.52.3와 bounded-body direct dependencies를 선언했고, task079의 `cargo check -p cabinet-server --locked --offline`와 license/lock evidence가 있다. actual listener/package smoke는 아직 없다.
- 실제 socket을 여는 desktop-owned listener, REST v2 client smoke, 설정 UI와 REST local-10k/package evidence가 없다.

### Review findings and document reconciliation

- **Resolved in plan — Critical architecture drift:** `crates/cabinet-server/src/composition.rs:50-130`의 legacy shared/write registry를 로컬 listener에 연결하지 않는다. Phase 0/1에서 exact read-only registry와 negative route test를 먼저 만든다.
- **Resolved in plan — Major factual/status drift:** `crates/cabinet-usecases/src/local_listener_lifecycle_executor.rs:3-24`의 endpoint 전달·credential-ready·rollback 결손은 task077이 `BoundLocalEndpoint`와 pure lifecycle/effect contract로 해소했다. Phase 0은 완료로 기록하고 실제 socket은 Phase 2까지 미완료로 유지한다.
- **Resolved in plan — Major factual/status drift:** route/OpenAPI와 request gate가 없다는 이전 기준선은 task078·080의 source, contract tests와 source index에 맞지 않는다. JSON operation mapper와 real HTTP listener가 없다는 미완료 경계는 그대로 유지한다.
- **Document update required — Major status/scope drift:** `README.md:3-9`, `PROJECT.md:88-90`, `ROADMAP.md:42-56`, `MVP_RELEASE.md:140-142`, `SCHEDULE.md:3-4,81-94`는 활성 계획을 REST+MCP로 설명한다. 현재 사용자 결정이 우선이며 Phase 5에서 REST-only와 MCP deferred로 동기화한다.
- 설정 UI에서 연결 상태, endpoint, token lifecycle을 관리하는 흐름이 미완성이다.
- REST 전용 local-10k 성능과 unsigned package HTTP client 증거가 없다.

### Decisions and remaining gate

- 종전 REST+MCP 목표·DoD·차단 사유는 이번 사용자 결정으로 REST-only로 대체한다.
- 고정 포트 대 자동 포트 결정은 자동 포트로 해소됐다.
- 손수 만든 HTTP parser는 사용하지 않는다. Hyper/Tokio runtime 결정과 offline lock/license evidence는 task079에서 완료됐고, binary footprint와 macOS package compatibility evidence는 Phase 4 package gate에서 검증한다.

## 3. Architecture and Boundaries

```text
External HTTP client
  -> opt-in loopback REST v2 adapter
  -> trusted local request context + safe DTO mapper
  -> common read/search/query usecases
  -> desktop-owned current catalog / FTS / relation / recent / asset ports

Desktop settings UI
  -> listener lifecycle usecase
  -> socket + Keychain infrastructure adapters
```

- Domain과 usecase는 HTTP, socket, Keychain, Tauri/React 타입을 알지 않는다.
- REST adapter는 request body/header가 actor, workspace, scope, path 또는 내부 ID를 주입하지 못하게 한다.
- current 문서는 current catalog, relation은 current Graph projection을 authority로 사용한다. stale/deleted projection과 version pointer로 삭제 문서를 되살리지 않는다.
- document/asset 응답은 opaque typed URI와 safe DTO만 사용한다. document read는 요청된 canonical Markdown을 반환할 수 있지만 로그·audit에는 남기지 않고, asset은 metadata만 반환하며 bytes·절대 경로·snapshot locator·내부 storage ID는 노출하지 않는다.
- personal-local REST는 legacy `build_server_composition`과 분리된 exact five-operation allowlist와 OpenAPI를 사용하며 unknown, write, shared/admin route를 등록하지 않는다.
- listener는 wildcard, hostname과 IPv6 dual endpoint를 사용하지 않고 `127.0.0.1:0`만 bind한다. 실제 endpoint는 bind 성공 뒤 socket에서 읽으며 시작 전 추정하거나 안정 주소로 저장하지 않는다.
- lifecycle은 pure transition과 side-effect request를 분리한다. `Running`은 새 credential 저장, loopback bind와 actual endpoint 획득이 모두 성공한 뒤에만 진입한다. 중간 실패는 socket을 닫고 새 credential을 폐기하며 정리가 실패하면 `RecoveryRequired`다.
- 창 hide는 listener를 유지하고 명시적 disable 또는 앱 quit은 listener를 종료한다. 재시작 후 listener는 기본 비활성이며 사용자가 다시 켜야 한다.
- HTTP boundary는 bound endpoint와 일치하지 않는 `Host`, browser `Origin`, permissive CORS, missing/malformed bearer를 body/usecase I/O 전에 거부한다.
- 외부 설정은 bootstrap에서 한 번만 읽어 검증된 immutable config로 주입한다. 런타임 환경 변수 재조회·수정은 금지한다.
- API version은 `/api/v2`로 고정하고 route/JSON/error/OpenAPI 변경은 additive로만 한다. v1 golden은 회귀 방지 계약으로 유지한다.

## 4. Cross-Cutting Execution Rules

### C1. TDD and Tidy First

- 각 기능은 실패 테스트 → 최소 구현 → 동작 불변 정리 → 전체 회귀 검증 순서로 수행한다.
- 구조 정리와 기능 변경을 task 및 commit evidence에서 구분한다.

### C2. Boundary and ownership

- listener와 HTTP/Keychain I/O는 adapter/infrastructure 뒤에 둔다.
- 별도 프로세스가 storage를 직접 읽는 구조를 만들지 않는다.
- UI는 lifecycle usecase만 호출하며 보안·검색 규칙을 재구현하지 않는다.

### C3. Security and privacy

- loopback-only, bearer 필수, scope 고정, constant-time match, 즉시 revoke를 검증한다.
- token, 문서 원문, 파일명·경로, 내부 ID를 Product/Field/Development log에 남기지 않는다.
- malformed Host/Origin/auth/input, oversized header/body/query, 초과 limit과 timeout은 usecase I/O 없이 fail-closed 한다. CORS response header는 발급하지 않는다.

### C4. Lifecycle and recovery

- `Disabled -> Starting -> Running -> Stopping -> Disabled`와 `Failed/RecoveryRequired` 전이를 명시하고 독립 테스트한다.
- bind·Keychain·audit·shutdown 실패의 error code, 재시도 가능성, 실제 socket 정리를 검증한다.
- token rotate/revoke 도중 실패해도 둘 이상의 유효 generation을 남기지 않는다.

### C5. Compatibility and performance

- v1 golden과 v2 semantic fixture를 함께 유지한다.
- 표준 local-10k 데이터에서 대표 20회 warm-up과 200회 측정의 p95 300ms 목표를 기록한다.
- 검색/조회는 current projection/index를 사용하고 본문 또는 version history 전체 scan에 의존하지 않는다.

### C6. Documentation

- 파일 추가·삭제·이동 또는 책임·경계 변경 시 가장 가까운 `source.md`를 같은 변경에서 갱신한다. private 구현만 바뀌고 책임이 유지되면 수정하지 않는다.
- public/local contract와 비자명한 보안·상태·동시성·오류 계약만 declaration 문서에 반영하고 `source.md`를 테스트 근거로 사용하지 않는다.
- 최종 단계에서 README, PROJECT, ROADMAP, MVP_RELEASE, SCHEDULE, dependency/capability 문서를 실제 증거와 맞춘다.
- 문서에는 REST만 완료로 표시하고 MCP와 미래 플랫폼은 `deferred_future`로 유지한다.

## 5. Implementation Phases

### Phase 0 — Correct contracts and isolate the local API (Completed: task077–080)

**Objective:** 실제 구현과 어긋난 baseline을 바로잡고 socket 전에 endpoint·lifecycle·route 계약을 고정한다.

- [x] RED/GREEN: bind effect가 validated `BoundLocalEndpoint`를 반환하고 credential 준비·bind·rollback 전에는 `Running`이 될 수 없는 lifecycle test를 고정했다 (task077).
- [x] RED/GREEN: personal-local registry가 다섯 read/query operation만 포함하고 legacy write/shared/MCP route를 거부하며 OpenAPI와 일치하는 contract test를 고정했다 (task078).
- [x] `v1` golden, v2 typed URI, bearer/Keychain, current-only usecase baseline과 독립 storage reader 금지를 다음 adapter 단계의 contract로 유지했다.
- [x] Hyper/Tokio runtime을 확정하고 direct dependency license와 offline lock evidence를 기록했다 (task079). Host/Origin/bearer/declared-size request gate도 network I/O 없이 고정했다 (task080).
- **Verify evidence:** `cargo test -p cabinet-usecases --test local_listener_lifecycle_tests --test local_listener_lifecycle_executor_tests --locked --offline`; `cargo test -p cabinet-server --test personal_local_rest_contract_tests --test personal_local_rest_request_gate_tests --locked --offline`; `cargo check -p cabinet-server --locked --offline`.

**Exit achieved:** endpoint-bearing lifecycle/rollback, exact registry/OpenAPI, bounded request gate와 runtime dependency 결정이 focused evidence로 고정됐다.
### Phase 1 — REST v2 adapter, authorization, and bounds

**Objective:** network I/O 없이 다섯 operation의 JSON/auth/error 경계를 완성한다.

- `task081`을 먼저 완료한다. validated bearer를 shared credential/rate/audit guard에 연결하고 deny/rate-limit callback count 0, audit failure의 success suppression, content-free `401/429/5xx` mapping을 focused test 실행 결과로 확정한다.
- RED: search, current document, asset metadata, related, recent의 정상·삭제/stale·Unicode·빈 결과와 401/403/404/409/429/5xx mapper test를 작성한다.
- bearer에서만 trusted context와 고정 scope를 만들고 payload의 actor/workspace/scope/path/internal ID 주입을 거부한다.
- Host/Origin/CORS, header/body/query/result/timeout/rate bound와 content-free audit 순서를 fake port로 검증한다.
- JSON schema와 OpenAPI snapshot을 동일 registry에서 생성하거나 불일치를 contract test로 차단한다.
- **Verify:** `cargo test -p cabinet-server --test personal_local_rest_contract_tests --test personal_local_rest_request_gate_tests --test personal_local_rest_access_guard_tests --test personal_local_rest_adapter_tests --locked --offline`.

**Exit:** transport-neutral request가 safe usecase input/output으로 매핑되고 모든 거부 경로가 usecase I/O 전에 끝난다.
### Phase 2 — OS-assigned listener and desktop composition

**Objective:** 검증된 REST adapter를 데스크톱 프로세스 안에서 실제 loopback socket에 연결한다.

- RED: `127.0.0.1:0`, actual endpoint, wildcard/hostname/IPv6 거부, bind 실패, 중복 enable, disable, quit, restart와 partial-start rollback test를 작성한다.
- desktop composition root가 listener handle과 같은 current repository/usecase를 소유하고 legacy server composition과 독립 reader를 연결하지 않게 한다.
- endpoint publication은 `Running` 뒤에만 허용하고 실패·stop 뒤 stale endpoint를 제거한다.
- actual HTTP client로 다섯 operation, auth 거부와 disable/quit 뒤 connection refusal를 검증한다.
- **Verify:** `cargo test -p cabinet-server --test personal_local_rest_http_tests --locked --offline`과 desktop-shell selected lifecycle test.

**Exit:** OS 배정 endpoint의 실제 client가 다섯 operation을 수행하고 stop 뒤 연결할 수 없다.
### Phase 3 — Desktop connection UI and credential lifecycle

**Objective:** 사용자가 설정 화면에서 REST 연결을 이해하고 통제한다.

- enable/status, 실제 endpoint 복사, token 일회 표시/복사, rotate, revoke, disable UI를 구현한다.
- token을 재표시하거나 로그/clipboard history에 의존하지 않으며 Keychain에는 원문 저장 정책만 적용한다.
- hide/quit/restart, bind failure, revoked token, endpoint 변경을 desktop/TypeScript 테스트로 고정한다.
- **Verify:** `node --experimental-strip-types --test apps/desktop/tests/local_rest_settings_tests.ts`와 native command contract test.

**Exit:** 사용자가 수동 설정 파일 없이 연결을 켜고 client 정보를 복사하며 즉시 폐기할 수 있다.
### Phase 4 — Recovery, performance, and unsigned package evidence

**Objective:** 개발 환경 밖에서도 안전성과 성능을 입증한다.

- fresh install, workspace 자동 초기화, enable/disable/restart, rotate/revoke, audit failure를 검증한다.
- desktop write와 동시 REST read/search가 coherent current snapshot과 삭제 규칙을 지키는지 검증한다.
- local-10k REST 20/200 p95, timeout/rate bound, memory/handle cleanup을 기록한다.
- unsigned packaged macOS 앱을 실행해 별도 서버·DB·Node.js·Git CLI 없이 실제 HTTP client smoke를 수행한다.
- source fingerprint와 test/package fingerprint가 같은지 확인한다.
- **Verify:** release-mode `rest_local_10k_performance_tests`, `cargo test --workspace --locked --offline`, 전체 desktop TypeScript suite와 unsigned `.app` client smoke.

**Exit:** package client smoke와 p95 300ms 목표를 포함한 동일 fingerprint 증거가 남는다.
### Phase 5 — Documentation and release closeout

**Objective:** 구현·검증·문서의 범위를 일치시킨다.

- README/PROJECT/ROADMAP/MVP_RELEASE/SCHEDULE와 dependency/capability 표를 갱신한다.
- macOS personal-local REST만 완료로 표시한다.
- MCP, remote/shared, write API, 타 플랫폼은 구현 이력과 무관하게 deferred로 명시한다.
- 전체 Rust/desktop/package gate와 문서 링크를 최종 확인한다.

**Exit:** 코드, 테스트, package evidence, 기준 문서가 같은 REST-only 범위와 fingerprint를 가리킨다.
## 6. Risks and Decisions

| Risk                                    | Mitigation / evidence                                                                          |
| --------------------------------------- | ---------------------------------------------------------------------------------------------- |
| 앱을 다시 켤 때 포트가 달라짐                       | 실제 bound endpoint만 표시·복사하고 안정 포트처럼 저장·문서화하지 않는다.                                               |
| 독립 reader의 concurrent snapshot 불일치      | listener를 desktop-owned in-process adapter로 조립하고 같은 read 경계의 동시성 테스트를 둔다.                      |
| wildcard/LAN 노출                         | loopback address allowlist와 negative bind test를 release gate로 둔다.                              |
| token 노출 또는 중복 generation               | 일회 표시, Keychain port, constant-time match, rotate/revoke failure test, content-free log를 적용한다. |
| legacy server route가 의도치 않게 노출됨         | 명시적 v2 registry allowlist와 unknown/write route negative test를 둔다.                              |
| 손수 HTTP parsing 또는 symbolic runtime에 의존 | 유지보수되는 runtime만 선택하고 direct dependency·license·offline lock·package footprint를 Phase 0에서 검증한다. |
| 성능 수치와 package가 다른 build임               | source/test/package fingerprint를 한 evidence bundle에 기록한다.                                      |
| 새 native dependency의 배포 제약              | 먼저 기존 dependency를 사용하고 추가 시 license/entitlement gate를 연다.                                      |
| dirty worktree가 완료 증거를 흐림               | task별 대상 파일과 검증 명령을 기록하고 unrelated 사용자 변경을 건드리지 않는다.                                           |

## 7. Definition of Done

- Rust, desktop TypeScript, integration, lint/build gate가 통과한다.
- REST v1 golden과 REST v2 semantic fixture가 유지되며 v2 응답에 write capability, path, locator, 내부 ID가 없다.
- listener는 opt-in, loopback-only, OS-assigned port이며 실제 endpoint는 성공한 bind 뒤에만 표시된다.
- bearer generate/match/rotate/revoke/restart와 Keychain failure가 fail-closed 하고 scope는 `{Search, Read, Query}`뿐이다.
- 실제 HTTP client가 search/document/asset/related/recent를 current storage에서 검증한다.
- concurrent write/delete, stale projection, restart, bind/audit/rate failure가 current 권한 규칙을 깨지 않는다.
- local-10k REST 20/200 p95 300ms 목표와 측정 조건이 기록된다.
- unsigned package가 외부 서버·DB·Node.js·Git CLI·수동 환경 변수 없이 client smoke를 통과한다.
- 로그와 UI에 token, 원문, 절대 경로, 내부 ID가 노출되지 않는다.
- 책임·경계·public contract가 바뀐 관련 `source.md`/declaration 문서와 주요 기준 문서가 동일 fingerprint의 REST-only 완료 범위를 반영한다.
- MCP, remote/shared, write API, 타 플랫폼을 완료 또는 현재 release gate로 표현하지 않는다.

## 8. Next Actions

1. `task081`의 focused test pass, 중복 없는 error mapping, source index와 security-contract 동기화, boundary review evidence를 확정한다. access guard source가 존재해도 이 결과 전에는 Phase 1 완료로 표시하지 않는다.
2. 다섯 operation의 JSON DTO/error mapper와 registry-derived OpenAPI snapshot을 network-free RED/GREEN tests로 완성한다.
3. 검증된 adapter를 desktop-owned `127.0.0.1:0` listener와 actual HTTP client에 연결한다.
4. 설정 UI, REST local-10k, recovery, unsigned package smoke를 수행하고 기준 문서를 REST-only로 닫는다.