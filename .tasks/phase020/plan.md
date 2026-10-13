# macOS 개인 로컬 핵심 기능 완결 계획
Status: Complete

## 1. Goal and Scope

macOS 개인용 로컬 앱의 핵심 기능 계약을 현재 소스에서 확인하고, 증거로 확인된 공백만 구현·수정한 뒤 동일 호스트의 격리 프로필에서 앱 흐름으로 검증한다. 계획의 각 단계는 한두 개의 연관된 사용자 흐름만 소유하며, 현재 상태와 근거는 주요 문서에서 같은 기준으로 설명한다.

- 포함: `PROJECT.md` REQ-02~14의 개인 로컬 기능과 이미 있는 opt-in loopback REST read/search(REQ-21)의 회귀. 문서 작성·이력·첨부·Graph·Canvas·검색·Quick Capture/Inbox·초기화/migration·workspace backup/restore를 다룬다.
- 검증 대상: macOS 개인 로컬 앱과 현재 소스. 실제 사용자 프로필·문서·첨부·Keychain credential은 건드리지 않고 합성 데이터와 격리 프로필을 사용한다. 로컬 패키지 확인은 같은 Mac에서만 한다.
- 제외: MCP, 신규 API/REST 동작, shared/server·multi-user·SaaS, 다른 컴퓨터·플랫폼, 시각 재설계, 승인 workflow·AI/provider·plugin, 신규 import/export 형식, 서명·notarization·공개 RC 및 사람 GUI 승인.
- 기능 완료는 최종 RC, 다른 컴퓨터 설치 또는 사용자 수동 승인 완료를 뜻하지 않는다. 기능 결함이 없으면 불필요한 제품 코드를 바꾸지 않고 검증 결과로 단계를 닫는다.

## 2. Current Plan Assessment

- 처리 방식: 사용자가 선택한 보관 후 새 계획. 기존 `.tasks/plan.md`, `context.md`, `state.md`, `task001`~`task004`의 7개 항목을 `.tasks/phase019/`로 이동했다. 기존 `.tasks/phase001/`~`.tasks/phase018/`은 보존했다. 보관 기록의 체크·테스트 결과는 새 계획의 완료 상태로 승계하지 않는다.
- 상태 불일치: 직전 root 계획은 Phase 1~3 완료라 했지만 `task004.md`는 진행 중이고 root `state.md`/`context.md`는 Task 003/Phase 3을 가리켰다. 보관된 `phase018/plan.md`는 REQ-02~11/21 Phase 1~7을 완료로, Phase 8~10을 미완료로 남겼다. README/ROADMAP/SCHEDULE는 root 계획만, PROJECT는 두 계획의 근거를 함께 인용했다. 이전 완료 표기는 해당 당시 소스 근거로만 본다.
- 증거 상태: 계획 수립 당시 기존 test·성능 기록만 있었고 새 테스트나 앱 실행은 하지 않았다. Phase 1에서 현재 source/test 기준선을 대조했고, 이후 각 phase 결과는 해당 task에 기록했다. 최신 app/DMG evidence는 Task 020과 `MVP_RELEASE.md`에 source-bound로 기록한다. 전체 workspace/MCP aggregate는 요구하지 않는다.
- 확정된 결정: 현재 기능 범위는 macOS 개인 로컬이다. 기존 opt-in loopback REST read/search만 보존하고 endpoint를 확장하지 않는다. MCP 및 타 컴퓨터 검증은 제외한다. `phase019`는 프로젝트 내부 이동 보관이며 별도 복제본·원격 백업이 아니다.

## 3. Architecture and Boundaries

Domain과 usecase는 플랫폼·UI·파일시스템에 독립적으로 두고, 외부 I/O는 port 뒤의 adapter/infrastructure에서 수행한다. Markdown source는 문서의 canonical 저장 데이터이며 Milkdown/CodeMirror는 presentation/editor adapter다. Current document, version history, asset object와 association, Graph/search projection, Canvas revision은 각각 명시된 authority를 사용하고 서로 대신 추정하지 않는다. macOS 차이는 desktop adapter에 한정하며 공통 계약에 누출하지 않는다.

## 4. Cross-Cutting Rules

- **C1 Architecture:** Layered/Clean Architecture, 의존 역전, 명시적 DTO와 주입을 지킨다. Domain/usecase에 UI, filesystem, runtime config 또는 구현체 의존을 넣지 않는다.
- **C2 TDD/Tidy:** 동작 변경은 실패 테스트→최소 구현→정리→회귀 순서다. 동작 없는 구조 정리와 기능 변경은 분리한다.
- **C3 Safe lifecycle:** version guard, 명시 상태/error, idempotent operation, retry/recovery와 durable readback을 검증한다. 실패·취소는 알려진 데이터를 부분 변경하지 않는다.
- **C4 Authority/privacy:** current/history·asset 원본/association·current catalog/projection의 소유권을 보존한다. 합성·격리 데이터만 쓰고 Product/Field Debug/Development log를 분리해 본문, 파일 bytes, secret, 원본 경로를 남기지 않는다. 설정은 bootstrap에서 1회 검증해 주입한다.
- **C5 Performance:** 기존 목표만 사용한다: 사용자 조회 p95 300ms, local-10k FTS 150ms, 검색 반영 1초. 데이터 크기·host·warm-up/sample·source를 기록하며 기준을 새로 만들지 않는다.
- **C6 Source docs:** 책임·경계가 바뀐 의미 있는 source/test 디렉터리의 `source.md`와 필요한 contract 문서를 동기화하고 path/link/중복/계약 일치를 확인한다. 탐색 인덱스를 실제 code/test 대신 사용하지 않는다.
- **C7 Primary docs:** `PROJECT.md`는 요구/구현/검증 상태, `MVP_RELEASE.md`는 source/app/DMG receipt, `README.md`는 현재 안내, `ROADMAP.md`는 장기 단계, `SCHEDULE.md`는 승인된 순서를 소유한다. 각 phase에서 바뀐 사실만 해당 문서에 반영한다.
- **C8 Platform:** 현재 Mac의 격리 프로필과 local app만 검증한다. MCP·다른 컴퓨터·유예 플랫폼·사람 GUI·공개 RC를 완료 조건으로 섞지 않는다.

## 5. Implementation Phases

새 task는 한 phase의 한두 흐름을 다루고, 각 종료 전 현재 source 증거와 소유 문서를 동기화한다. 이미 있는 테스트는 현재 source 변경 여부와 근거 identity를 대조해 필요한 suite만 실행한다.

### Phase 1 — 현재 소스 기준선과 문서 상태 재정합

Status: Complete — Task 001 reconciled source/test ownership, archive/root state and primary-doc scope; no aggregate/package claim.

- 범위: REQ-02~14 및 기존 REQ-21의 코드/test ownership, 변경 파일, archive 근거와 문서 상태를 대조한다. 기존 구현을 재작성하지 않고 현재 검증이 필요한 경계만 정한다.
- 검증: 관련 `source.md`에서 범위를 좁힌 뒤 실제 source/test와 과거 근거를 비교하고, 변경·근거가 없는 주장은 `미확인`으로 둔다. MCP 포함 전체 aggregate는 실행하지 않는다.
- 완료: 요구별 구현 상태와 검증 상태가 분리되고, 다음 각 phase의 구체 suite·공백·중단 조건이 정리된다. PROJECT 및 현재 활성 계획 경로가 일치한다. C6–C8.

### Phase 2 — 문서 작성과 공통 진입 (REQ-02/03)

Status: Complete — Task 002 passed desktop TS 108/108 and Tauri 26/26 for canonical Markdown, raw modal, durable authoring/title, root shortcuts, Document resume and explicit Search.

- 범위: canonical Markdown 저장·재개, 첫 줄 제목, 안전한 미지원 문법 fallback, current readback, root-owned recent shortcut과 명시적 Search 진입.
- 검증: 저장/재오픈/restart에서 본문·제목·최근 목록이 같은 문서를 가리키고, raw modal 취소가 저장 데이터를 바꾸지 않는 관련 TS/Rust 흐름을 확인한다. 시각 재설계는 하지 않는다.
- 완료: 문서 생성·수정·재개·검색 진입이 현재 계약을 따르며 영향 source index와 PROJECT 상태를 갱신한다. C1–C4, C6–C7.

### Phase 3 — 이력·diff·복원·완전 삭제 (REQ-05~08)

Status: Complete — Tasks 003–005 passed current/history, deterministic diff, guarded restore/recovery, exact-current delete and Inbox cleanup/retry; durable readbacks passed.

- 범위: current와 history 분리, 두 diff 입력 형태, expected-version restore, append-only version, current 삭제와 projection 정리.
- 검증: Unicode/삽입 diff, stale guard의 no-write, retry/recovery, 삭제 뒤 current 부재 및 history·공유 asset 보존을 저장소와 재시작 readback으로 확인한다.
- 완료: 복원·삭제 성공/실패가 current/history와 파생 projection에서 같은 identity로 수렴하고, 실패·충돌은 과거 데이터를 훼손하지 않는다. C1–C7.

### Phase 4 — 첨부·Asset 생명주기 (REQ-04; REQ-16 core만)

Status: Complete — Tasks 006–008 passed import 68/68, unlink/shared-reference 93 cases, and preview/open 108/108 including built-CSS geometry; no product behavior change/package receipt.

- 범위: 선택·검증·staging·원본 저장·metadata·document association, preview/open, unlink 및 공유 원본 보존.
- 검증: 취소·저장/association 실패·재시작 recovery, 중복 요청, 다른 문서/Canvas 참조가 남은 공유 asset의 bytes/association을 확인한다.
- 완료: 완료되지 않은 연결과 고아 metadata가 남지 않고 unlink가 공유 원본을 삭제하지 않는다. OCR·WebDAV·ZIP 등 고급 관리는 제외한다. C1–C7.

### Phase 5 — Graph와 Canvas 현재성·내구성 (REQ-09/10)

Status: Complete — Tasks 009–013 passed 92/92, 41/41, 84/84, 95/95 and 15/15 for Graph, tags, preferences, Canvas and viewport. Synthetic 2k-node/4k-edge p95: native query 0.320ms; Node projection/tree 0.119/5.180ms. Browser frame-time and larger Canvas/minimap remain unmeasured; no package receipt.

- 범위: current catalog/relation에 따른 Global/Local Graph, 링크·태그·safe query, stale/deleted 제외, Canvas revision·node/edge/geometry/viewport 및 archive/recovery.
- 검증: 삭제·복원 후 Graph readback, malformed query fail-closed, Canvas stale command no-write와 process-restart readback을 focused suite로 확인한다. viewport·render 측정은 synthetic fixture로 한정하고 release-scale 증거와 구별한다.
- 완료: Graph가 current 문서와 current 관계만 표현하고 Canvas가 target 소유권과 durable revision을 유지한다. C1–C7.

### Phase 6 — 검색·현재 읽기와 기존 local REST (REQ-11/21)

Status: Complete — Tasks 014–016 passed Search/recovery 74/74, existing REST security/parity 99/99 and release performance gates. macOS 27 arm64/rustc 1.94: local-10k FTS p95 15.334ms; REST search/read 12.197/8.131ms; commit-to-Search 123.807ms (20 warm-ups/200 samples), all within 150/300/1,000ms budgets. No product behavior change/package receipt.

- 범위: current-only FTS/index, projection freshness·repair, bounded query 및 이미 승인된 opt-in loopback read/search 경계.
- 검증: Task 014 confirmed current-version query/write, stale/deleted removal, projection repair/reconcile restart, and idempotent restore handoff. Task 015 passed usecase 24/24, adapter 10/10, server 37/37, Tauri 12/12 and desktop 16/16 for the existing loopback boundary, with no product behavior change. Task 016 re-measures desktop local-10k search, actual loopback REST local-10k read/search, and durable commit-to-search freshness in release mode. No endpoint/MCP expansion.
- 완료: 현재 상태만 노출하고 freshness/성능 수치와 측정 조건이 기록된다. Current-source synthetic release checks met existing budgets; package/WebView/clean-machine performance is not implied. C1–C7.

### Phase 7 — Quick Capture와 Inbox (REQ-12)

Status: Complete — Task 017 passed 56/56 across usecase, adapter, Tauri and desktop; capture recovery/retry, idempotent Inbox and same Home/Search/current identity after restart passed. No product behavior/package receipt change.

- 범위: 기존 capture의 durable commit, Inbox pending/completed, exact handoff와 재시작 복구.
- 검증: 같은 operation retry, 실패 후 resume, restart 뒤 Inbox/Home recent/Search/canonical body가 동일 document identity를 반환하는지 synthetic profile에서 확인한다.
- 완료: capture 성공 상태와 모든 readback이 같은 문서에 연결되고 중복 Inbox/projection work가 없다. C1–C7.

### Phase 8 — 최초 실행과 지원 migration (REQ-14)

Status: Complete — Task 018 passed adapter/Tauri 36/36 for clean init, supported legacy migration, idempotent recovery and fail-closed invalid inputs with separate-process readback. No product behavior/package receipt change.

- 범위: 빈 프로필 자동 초기화, 명시 지원 legacy document-store 승격, partial recovery와 손상/future/symlink fail-closed.
- 검증: 같은 Mac의 새 격리 profile과 별도 OS process에서 clean init 및 legacy current/history readback; 거부 입력 전후 authoritative data 비교.
- 완료: 기본 실행이 수동 설정 없이 시작되고 지원 migration은 멱등이며 잘못된 입력은 기존 데이터를 바꾸지 않는다. C1–C4, C6–C8.

### Phase 9 — 전체 workspace backup/restore (REQ-13)

Status: Complete — Task 019 passed 115/115 across domain, usecase, adapter, Tauri and desktop; supported schemas, no-write rejection, cancel/rollback/recovery, retained history/shared assets and Canvas/Graph/Search restart readback passed. No product behavior/package receipt change.

- 범위: 지원 package schema와 문서 current/history, asset bytes/association, Canvas 및 재생성 Graph/search의 ownership·recovery.
- 검증: 성공·취소·손상·중간 실패·retry 뒤 exact live-state 검증과 별도 process restore/reopen readback. 새 포맷·외부 목적지는 추가하지 않는다.
- 완료: 지원 package에서 authoritative data가 보존되고 실패 restore는 기존 workspace를 보존하거나 명시적 재개 상태로 남는다. C1–C7.

### Phase 10 — 로컬 앱 통합 흐름과 문서 종결

Status: Complete — Task 020 passed focused package contracts 124/124 (TypeScript 85, Tauri 39), a fresh unsigned arm64 app/DMG identity build, and the same-receipt `initial,restart,preservation,preservation_restart,rest` probe on macOS 27.0 arm64. The 1,385-input source fingerprint is `d8204db90f52fe282e5bee84a2f2ba9df41d659287d60195e09c411d57b3947a`; exact app/DMG digests and path-free receipt are in `MVP_RELEASE.md` and Task 020. No product behavior changed. This is same-host synthetic packaged evidence, not human GUI, clean-machine or final RC approval.

- 범위: 현재 소스에서 최초 실행→문서/첨부→Graph/Canvas/search→capture/Inbox→backup/restore→restart를 제한된 synthetic profile로 연결한다. 같은 Mac의 현재-source unsigned app/DMG와 동일 artifact probe를 사용한다.
- 검증: 영향받은 focused suites, durable readback, 현재 source/app/DMG identity와 동일 receipt package result를 확인한다. 새 receipt가 생성된 경우에만 MVP_RELEASE evidence를 추가한다.
- 완료: 포함 기능의 local app smoke와 주요 문서의 범위·상태·우선순위가 일치한다. 이는 최종 RC, 타 컴퓨터 설치, 사람 GUI, MCP 또는 유예 플랫폼 인증이 아니다. C1–C8.

## 6. Risks and Decisions

| 위험/결정 | 통제 |
| --- | --- |
| Root와 archive 계획의 완료/phase 상태 충돌 | Phase 1에서 current source·test·artifact 근거를 분리하고 문서 상태를 재정합함; archive 체크와 receipt는 현재 완료로 승계하지 않음 |
| 기존 dirty worktree를 과거 test count로 인증 | 영향 source와 suite만 현재 기준으로 실행; timeout/미실행은 통과로 기록하지 않음 |
| restore/attachment/Graph/search 실패가 부분 상태를 남김 | expected version, operation identity, no-write failure, recovery journal과 restart readback을 요구 |
| 테스트 시간이 길거나 MCP가 aggregate를 막음 | serial focused suites와 bounded process test 사용; MCP 제외를 유지 |
| 핵심 범위가 advanced backlog로 넓어짐 | REQ-15~20/22/24 확장과 신규 endpoint는 별도 승인 전 제외 |

## 7. Definition of Done

- Phase 1~10의 포함 기능이 현재 source에서 해당 성공·실패·충돌·재시도 경계로 검증됐거나, 재현된 미달이 명시적 blocker로 남는다.
- durable flow는 current/history/asset association/projection의 readback과 restart 결과가 일치한다.
- 기존 검색/조회 SLO는 측정 조건과 함께 기록하고, 미달을 숨기지 않는다.
- 변경된 source index/contract와 PROJECT·README·ROADMAP·SCHEDULE의 활성 범위·상태가 일치한다. 실제 새 artifact receipt만 MVP_RELEASE에 기록한다.
- 완료 표시는 macOS 개인 로컬 기능과 동일 호스트 자동 smoke에만 한정하고 최종 RC나 제외 범위를 포함하지 않는다.

## 8. Next Actions

1. Phase 1–10 are complete for this plan's macOS personal-local functional scope; current evidence and constraints are synchronized in `PROJECT.md`, `README.md`, `ROADMAP.md`, `SCHEDULE.md` and `MVP_RELEASE.md`.
2. No subsequent feature scope or release gate is activated implicitly. A new plan requires a separately specified goal; MCP, other computers/platforms, human GUI approval and final RC remain excluded/deferred.
