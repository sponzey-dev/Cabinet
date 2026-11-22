> 보관본 · 2026-11-02 문서 이관 직전 내용. 현재 기준은 [문서 지도](../../README.md)를 따른다. 본문의 당시 상태·미완료 표현은 역사적 기록이다. Markdown 링크만 이 보관 위치에 맞췄으며, 코드·인라인 경로는 프로젝트 루트 기준 원문이다.

# Sponzey Cabinet Local Desktop Release

최종 갱신일: 2026-10-06

이 문서는 현재 개인용 로컬 데스크톱 제품의 실행 방법, 기능 범위와 데이터 경계를 정의한다. 과거 MVP scaffold가 아니라 현재 macOS Tauri 앱을 기준으로 하며, current fingerprint에서 재실행하지 않은 archive evidence는 현재 완료 증거로 간주하지 않는다.

## Release Scope

- Product scope: `personal_local_macos_desktop`
- Certification target: macOS 26 Apple Silicon (`aarch64-apple-darwin`); clean-machine installation acceptance pending
- Release candidate: unsigned `1.0.0-rc.1`, bundle `1.0.0`/build `1`, fresh `.app` + `.dmg`
- Deferred platforms: Windows, Linux
- Development preview only: Web
- Excluded until explicit user request: iOS, Android, self-host, SaaS, multi-user, realtime collaboration, organization/RBAC UI, SSO/SCIM, billing and admin console

Personal-local REST v2 read/search is an opt-in loopback capability. It uses the desktop-owned current-knowledge boundary, an OS-stored bearer, audit/rate bounds and five read/query routes. MCP, remote/shared access, write API, server deployment, signing and notarization are not current release scope.

Windows/Linux용 공통 domain, usecase, port와 adapter 경계는 유지하지만 현재 릴리스 지원으로 주장하지 않는다.

## User-Visible Capabilities

아래는 구현된 기능 경계다. 최신 배포본의 전체 검증 통과를 뜻하지 않는다. 장기 목표·부분 구현은 [PROJECT 요구사항 상태표](../../../PROJECT.md#요구사항-상태표), 검증 상태는 이 문서의 `Current Release Evidence`를 따른다.

### Documents

- Crepe-backed Milkdown WYSIWYG/Live Preview 단일 문서 surface와 CodeMirror 기반 `원문 편집` modal
- 문서 첫 번째 물리적 줄에서 제목 파생. heading marker를 제거하고 빈 첫 줄은 `제목 없는 문서`로 표시
- 별도 제목 입력 없이 본문 저장과 버전 복원 시 current title metadata 동기화
- 새 문서 생성, 편집, 저장 버튼과 `Cmd+S`
- Markdown preview와 table rendering
- Document 메뉴에서 마지막 작업 문서 재개
- 문서 목록과 카드에서 내부 ID와 문서 파일명 비노출
- 현재 문서 조회와 paginated 이력 조회의 분리
- 현재 대 특정 version 및 특정 version 대 특정 version의 줄 단위 비교
- 복원 preview, expected current version 충돌 방지와 새 version을 생성하는 durable restore
- Wikilink와 Markdown link parsing
- 검색, backlink, unresolved link와 orphan 탐색
- 저장 후 version/readback 및 앱 재시작 확인

### Workspace Shell

- Home, Document, Graph, Canvas, Assets, Backup route가 같은 shell을 공유
- 좌측 하단 문서 바로가기는 root-owned recent document shortcuts를 사용
- route 전환만으로 좌측 하단 문서 바로가기 목록이 검색 결과, 현재 Graph 중심, Canvas 선택 또는 Asset 선택으로 바뀌지 않음
- 상단 검색은 명시적 검색 action으로만 Search route를 열고, `Esc` 또는 문서 선택 뒤에는 이전 작업 문서 context로 돌아감

### Knowledge Graph

- durable link index와 graph projection 기반 node/edge 조회
- local/global graph 탐색과 node 선택
- loading, empty, ready, stale, repairing, failed 상태
- pan, zoom, reset과 선택 context 유지
- 문서 생성, 첫 줄 제목 변경을 포함한 저장, 복원, 삭제 뒤 projection 갱신 및 repair action

### Canvas

- Canvas 생성과 조회
- 문서, 메모, 첨부 target node 추가
- edge, geometry, viewport와 zoom 저장
- 이름 변경과 2단계 보관 확인
- stale revision 충돌 방지
- 손상 상태 감지와 최신 유효 revision 복구
- 앱 재시작 뒤 node, edge, 위치와 viewport 복원

### Attachments

- platform file picker를 통한 import
- staging, content-addressed object store, metadata와 document association 분리
- 문서에서 파일 첨부, 문서별 첨부 목록, 연결과 연결 해제
- 문서별 및 workspace asset metadata 조회
- 지원 범위 안의 bounded native preview
- 문서와 Canvas에서 동일 asset identity 참조
- 다른 참조가 남은 asset의 document association을 해제해도 원본과 다른 참조 보존
- import 중단, 손상, missing object와 unsupported preview 오류 표시

## Document Safety Contract

현재 macOS 개인용 로컬 제품의 문서 release acceptance는 다음 조건을 포함한다.

- 문서 첨부 실패는 완료되지 않은 document association과 고아 metadata를 남기지 않는다.
- 문서 diff는 Markdown 줄 변경과 첨부 association 변경 요약을 구분하고 첨부 bytes를 binary diff하지 않는다.
- 복원은 preview 당시 current version이 유지될 때만 실행한다. version conflict에서는 어떤 write도 수행하지 않으며, 같은 operation 재시도는 version을 중복 생성하지 않는다.
- 복원은 대상 snapshot을 내용으로 하는 새 version을 append하고 복원 대상과 복원 직전 version을 모두 보존한다.
- append 이후 current 전환이나 projection 요청이 실패하면 current를 보존하고 `RecoveryRequired` operation으로 재개하며 성공으로 표시하지 않는다.
- 복원 성공은 본문, 첫 줄 파생 제목, 링크/검색/Graph projection, 첨부 association과 durable readback이 새 version에 일치한 뒤 확정한다.
- 로그·receipt에는 원문·diff hunk·원본 파일명·절대 경로·비밀값·내부 ID를 남기지 않는다. 일반 UI는 문서/첨부 내용·첨부 파일명을 표시하되 내부 ID·snapshot 경로·문서 저장 파일명·Git 용어는 숨긴다.
- 표준 크기 문서의 history, diff와 restore preview는 정상적인 로컬 store 상태에서 p95 300ms 목표를 따른다.

이 계약은 제품 목표와 이후 release gate의 필수 입력이다. 과거 archive는 위 세부 계약의 모든 항목을 현재 source fingerprint에서 자동으로 증명하는 것으로 간주하지 않는다.

### Data Ownership And Recovery

- 기본 app data directory 자동 결정과 최초 실행 초기화
- 외부 DB, 외부 검색 서버, Git CLI, Node.js runtime, 수동 환경 변수나 설정 파일 편집 없는 설치 제품 경계
- 문서 current/history, Graph/Canvas projection, Asset metadata/object를 포함하는 package backup
- 명시적 restore confirmation, apply, reopen과 durable readback
- projection rebuild와 Canvas recovery
- Product Log, scoped expiring Field Debug Log, production default에서 제외된 Development Log

## Local Data Boundary

bootstrap은 platform app data directory와 외부 환경 값을 시작 시 한 번만 읽고 검증된 immutable config object로 변환한다. 내부 유스케이스에는 생성자 인자, 명시적 context와 dependency injection으로 전달한다. 실행 중 환경 재조회, 전역 config singleton과 동적 설정 변경을 사용하지 않는다.

대표적인 로컬 데이터 범위:

```text
app_data_dir/
  metadata/
  workspaces/
  version-store/
  search-index/
  link-index/
  graph-projections/
  canvases/
  assets/
  operations/
  backups/
```

실제 경로와 파일명은 UI, Product Log와 릴리스 증거에 노출하지 않는다. 문서 body, 첨부 bytes와 절대 경로도 릴리스 artifact에 포함하지 않는다.

## Running The Product

개발 환경에서 실제 Tauri UI를 실행한다.

```sh
scripts/run_desktop_app.sh
```

이 명령은 desktop assets를 빌드하고 개발용 loopback UI server를 시작한 뒤 Tauri 앱을 실행한다. 현재 개발 scaffold에는 Rust, Node.js와 설치된 workspace dependency가 필요하지만, 이는 최종 설치 앱의 사용자 runtime 요구사항이 아니다.

독립 CLI shell과 Web preview는 사용자 실행 진입점으로 제공하지 않는다.

## Package And Verification Commands

설치 사용자의 runtime 조건과 개발/검증 도구를 구분한다. 아래는 repository root에서 실행하는 개발자 명령이며, 문서 상태를 확인하기 위해 자동 실행하지 않는다.

```sh
cargo test --workspace --locked --offline
node scripts/build_desktop_assets.mjs
node --experimental-strip-types --test --test-concurrency=1 apps/desktop/tests/*.ts
cargo test --release -p cabinet-platform --test query_performance_benchmarks --test standard_document_diff_performance_tests --locked --offline -- --nocapture --test-threads=1
cargo test --release -p cabinet-desktop-shell --test graph_query_performance_tests --test canvas_performance_tests --locked --offline -- --nocapture --test-threads=1
cargo run --release --locked --offline -p cabinet-platform --features p1-candidates --bin p1-candidate-probe -- fts5 local-10k latency
cargo test --release -p cabinet-desktop-shell --test v2_knowledge_search_runtime_tests --locked --offline -- --ignored --nocapture --test-threads=1
cargo test --release -p cabinet-server --test personal_local_rest_local_10k_performance_tests --locked --offline -- --ignored --nocapture --test-threads=1
node --experimental-strip-types --test --test-concurrency=1 apps/desktop/tests/global_graph_completion_performance_tests.ts
node scripts/build_unsigned_macos_release.mjs
scripts/run_unsigned_macos_rest_package_smoke.sh
```

REST 10k는 ignored test라 일반 workspace 실행만으로 통과하지 않는다. release/직렬 측정을 사용하고 query 300ms, local-10k FTS 검색 150ms·검색 반영 1초 및 topology별 interaction/layout/memory budget을 구분한다. 작은 fixture나 pure mapper 결과로 실제 WebView 대형 성능을 대신하지 않는다.
JS 전체 검증의 첨부 geometry test는 built CSS와 headless Chrome/Chromium을 사용하는 개발자 전용 검사다. renderer가 없으면 skip 성공으로 처리하지 않으며, 이 결과는 packaged WebView 또는 clean-machine GUI 승인이 아니다.

위 마지막 REST shell script는 **다시 빌드한다**. 별도 no-rebuild 경로는 `node scripts/build_unsigned_macos_release.mjs --receipt-file <새 JSON 경로>`로 receipt를 만들고 `node scripts/probe_unsigned_macos_package.mjs --receipt <JSON 절대 경로> --app <.app 절대 경로> --dmg <.dmg 절대 경로>`로 기존 artifact를 검사한다. Probe는 UI initial/같은 profile restart, 공유 첨부·복원·backup/restore 뒤 current 삭제와 projection drain 및 재시작 보존 확인, 별도 REST의 성공 표식·종료 상태와 각 단계 전후 source/app/DMG digest를 확인한다. 실패 시 원문 stdout·사용자 경로 대신 bounded native error code·종료 유형·종료 코드만 출력한다. 현재 source의 실제 실행은 아래 artifact별 기록을 따른다.

현재 binary는 `--packaged-ui-smoke <profile>`, `--packaged-ui-smoke-restart <profile>`, `--packaged-data-preservation-smoke <profile>`, `--packaged-data-preservation-smoke-restart <profile>`, `--packaged-local-rest-smoke <profile>`와 packaged-smoke 전용 Quick Capture secondary-window trigger를 지원한다. 각 initial/restart pair는 분리된 synthetic profile을 쓰고 REST는 또 다른 임시 profile을 사용한다. 보존 profile은 공유 첨부·unlink·version restore·workspace backup/restore 이후 한 문서를 expected version으로 삭제하고 projection work를 drain한다. 재시작 프로세스는 deleted current 부재와 history, 남은 문서의 shared-asset association·metadata·bytes, Canvas asset reference 및 deleted-document Graph projection 부재를 durable readback으로 확인한다. REST smoke 전용 path는 in-memory credential store를 주입하며 production app composition의 macOS Keychain adapter는 바꾸지 않는다. 실제 사용자 app-data나 Keychain account로 실행하지 않는다. final exit·성공 marker·durable readback·search/read fixture body를 함께 확인하고 전후 source/app/DMG identity가 달라지면 해당 결과를 최종 evidence로 사용하지 않는다.

## Current Release Evidence

이 표는 과거 artifact별 검증 범위를 보존한다. 최신 source의 unsigned package/공식5stage·topology·삭제 재시도/restart 저장 결과는 아래 2026-10-13 section과 task074~076에 연결한다. Phase020 receipt는 historical source/artifact이며 최신 source 증거로 재사용하지 않는다.

| 항목 | 상태와 근거 | 남은 조건 |
| --- | --- | --- |
| 2026-10-02 Task 020 prior-plan same-Mac integrated package smoke | The pre-archive build used `node scripts/build_unsigned_macos_release.mjs --receipt-file .tasks/phase027/task020-local-release-receipt.json`; its receipt was moved to `.tasks/phase020/task020-local-release-receipt.json`. The same-receipt probe passed `initial,restart,preservation,preservation_restart,rest` with source/app/DMG identity rechecked before/after every stage. macOS 27.0 arm64, unsigned RC `1.0.0-rc.1`/bundle `1.0.0`, 1,385 source inputs: source `d8204db90f52fe282e5bee84a2f2ba9df41d659287d60195e09c411d57b3947a`, app `3fd735fa2ea4210a5e83582ff11e0942b0b203112df3d05eb509004c867bc87c`, DMG `b1fc13ffdae256373b9f9be57b8617fe5d29465a4b8174fdd4e8c4f4b9da1ada` ([path-free receipt](../../../.tasks/phase020/task020-local-release-receipt.json)). Focused contracts passed 124/124 (desktop TypeScript 85/85; Tauri 39/39). Packaged UI stages cover document/attachment, Graph/Canvas/Search, Quick Capture/Inbox and backup/restore; preservation stages verify expected-version delete, deleted-current absence, retained history/shared asset, drained projections and restart readback. REST uses isolated synthetic data and in-memory credentials. No product behavior changed. | Same-host automated personal-local evidence only. No full workspace aggregate while MCP is excluded, production Keychain account test, clean-machine/other-computer install, human GUI approval, signed/notarized public release or final RC sign-off is claimed |
| 2026-10-01 Task 006 Phase 2 historical receipt | `node scripts/build_unsigned_macos_release.mjs --receipt-file .tasks/phase016/task006-phase2-final-receipt.json` and same-receipt probe passed on macOS 27.0 arm64; source/app/DMG identity is recorded in the linked receipt. That artifact's packaged stages and preservation flow are historical and superseded as the latest artifact by Task 020 above. | Historical source/artifact only; see Task 020 for current packaged evidence |
| 출처·package integrity 검사 | task005~011: 자체 원문 및 28개 version 고정 upstream 선언/원문·참조 표준 본문을 offline 검증한다. 격리 notice 22개, 실제 locked npm 230/Cargo 296개 생성 통과. runner는 빌드 전후 source 지문·Mach-O arm64·ICNS/승인 원본·bundle notice 전체 payload·metadata·금지 payload·DMG identity를 검사한다(집중 runner 25개·probe 13개 통과) | 법률 적합성 판단이나 최종 package 인증은 아님. 아래 artifact 이후 소스 변경 시 다시 빌드·검증 |
| historical no-rebuild package probes | source `482fe4d761629e7796888fb72b5f9e0cc3d89b1f13385ca52f4da9a56b0c521e`의 fresh unsigned app/DMG·DMG app identity 통과 후 같은 receipt로 UI initial/restart/REST 두 차례 통과. 이후 같은 app digest의 `12655a534801bf73e1d3cfdf80284a5316fd860f328ee5f1191dcfdc6d347873`는 initial 문서 생성에서 실패했고, substage build `dc8e77380ecc25b14a6f864329025b74a9ffa75f9ba1a5656b54ef5328456777`는 `…DOCUMENT_CREATE_FOCUS_FAILED`를 반환했다 | 해당 identity는 모두 historical baseline이다. 화면 잠금이 `CGSSessionScreenIsLocked=1`이던 당시 GUI 결과를 제품 결함/수정 증거로 확정하지 않는다. Current receipt의 결과는 아래 별도 행을 따른다 |
| 첨부 실제 렌더링 | 2026-09-29 built CSS + 실제 Chromium narrow responsive layout 1/1 통과. Fresh receipt의 packaged initial smoke는 synthetic portrait PNG를 760×640 및 1440×900에서 열고 image decode/object-fit/frame containment/title separation/refresh hit를 통과했다. 좁은 one-column assets grid는 240px inspector minimum row를 보장하고 남은 metadata/actions는 scroll한다 | Developer-host packaged geometry 통과는 clean macOS 26 install·사람 GUI 승인과 같지 않음; unsupported/error screen 및 IME의 final 사용자 승인 별도 |
| 이전 task020 소스 자동 회귀 | 2026-09-29 `node scripts/build_desktop_assets.mjs` exit 0; TypeScript 1,023 passed/0 failed/0 skipped; Tauri package contract 29/29; all-target `cargo check`; headless responsive geometry 1/1; `git diff --check` | task020 receipt 이후 task023 diagnostic source change로 current artifact와 혼합하지 않는다. workspace aggregate는 MCP 제외 때문에 미완료; 2026-09-28 workspace 1,879/0/4는 이전 source snapshot |
| 2026-09-29 Phase 5B non-GUI security source tests | macOS 27.0 arm64 developer host. CSP/core capability + desktop REST lifecycle 5 passed; bearer Keychain fake-boundary unit 3; bearer usecase 2; loopback/REST request gate·access guard·listener·HTTP runtime·safe response·lifecycle 22; logging privacy/policy 4. All five focused Cargo invocations exited 0 (36 passed/0 failed/0 ignored; exact command and target breakdown: `.tasks/phase013/task017.md`). Loopback HTTP tests use ephemeral local fixtures; no user data or real credential was used | Source-contract evidence only. Keychain adapter tests use fake boundary and do not exercise a user's macOS Keychain item. The latest recorded local package evidence is task004 below. Separate clean-machine macOS 26 install and user GUI acceptance remain deferred per current user scope |
| 2026-09-29 task020 prior unsigned RC receipt and packaged evidence | macOS 27.0 arm64 developer host; unsigned macOS 26.0 arm64 RC `1.0.0-rc.1`/bundle `1.0.0`. Mode-0600 receipt (1,379 input files): source `2775d5bee1819b1b778382a83e4be0d68813f090e52745c2aa5dd2e737fb88a4`, app `0e5919ee75262423cc1078c3055c18074091f4795907263959dcb069bbdcc606`, DMG `0362581a4304a7937ebe1fa239a09347677fb8f79755a6916626c23f9a55e082`. Same-receipt `initial,restart,rest` and topology (3 profiles/0 findings) passed. Initial: 200 samples, p95 36ms, 0 errors, 124 actions, 58 durable readbacks; visual/accessibility: 30 route-viewports, 10 renderer, 40 artifacts, 30 screenshots, six focus/keyboard journeys, 6 restorations, 204 visible/named controls, 200% zoom, 0 errors. | Historical source/artifact; not evidence that the latest fingerprint passed REST/topology. Developer-host result is not clean-machine installation or user GUI approval |
| 2026-09-29 task023 final local unsigned receipt | `node scripts/build_unsigned_macos_release.mjs --receipt-file .tasks/phase027/task023-local-rest-readback-receipt.json` passed for unsigned arm64 RC `1.0.0-rc.1`/bundle `1.0.0`; read-only verifier passed. On macOS 27.0 arm64, 1,379 inputs: source `67a53d5c1c1b60663ba4347715d1186b09fed5823bd3dc49dfeb1c42a1775c06`, app `9c4ca48d04b7097d0fb7428c74d4ad180b6cfb08c66568a812adc40ecc58b5f8`, DMG `037c2a241629fa8ca96d1403b54cecf80f04b44ef3607b72e5e12aee89070e4d`. Same-receipt `initial,restart,rest` probe passed with unchanged fingerprints; REST used an in-memory credential store, returned the synthetic fixture marker in both search and document-read bodies, then disabled cleanly. Same-receipt topology passed 1k/5k/10k (3 profiles/0 findings). Full `apps/desktop/src-tauri` Cargo suite exited 0 (one P1 intentionally ignored in normal suite and run separately); packaged smoke contract 35/35, main binary tests 9/9, REST lifecycle/worker 8/8; desktop TypeScript 1,157/1,157. Current macOS 27.0 release P1: desktop-v2 local-10k search p95 15.391ms ≤150ms; REST local-10k search/read p95 12.329/6.225ms ≤300ms. | This is local packaged and source-test evidence, not full workspace aggregate (MCP excluded), real-user Keychain account certification, clean macOS 26 installation, or human user-GUI acceptance. User has deferred other-computer tests for now. Prior `4229…`/`c184…` receipts and remote credential-preparation failure are historical, distinct identities |
| 2026-09-30 task024 final local unsigned receipt | `node scripts/build_unsigned_macos_release.mjs --receipt-file .tasks/phase027/task024-final-local-smoke-receipt.json` passed for unsigned arm64 RC `1.0.0-rc.1`/bundle `1.0.0`; read-only same-receipt probe passed. macOS 27.0 arm64 developer host, 1,379 inputs: source `cb4c7194e6df06da893c93a3fc5e0f4c687757deeaa2bea36075061141c9dc1b`, app `b09bcab5350f14bec49ba15864ab4710008ba143a0c5b51049aa8e9368b232a8`, DMG `a5d722711789d18798eada950045163d96f40fa90f4fb35ae6aefabd83a1e505`. Same receipt `initial,restart,rest` passed. Initial verifies secondary Quick Capture input/keyboard save, main Document handoff, Inbox pending→completed; restart verifies Inbox remains empty and captured document can be found/opened/read back by exact identity through Search. REST remains synthetic and uses in-memory credentials, not production Keychain. Same-receipt topology passed 1k/5k/10k (3 profiles/0 findings). Desktop TS 1,030/1,030; full Tauri suite executed with all non-ignored targets passing; focused smoke TS 45/45 and Tauri contract 38/38. | Local automated package evidence only. Home recent-shortcut inclusion, real-user IME/global shortcut, production Keychain account, separate clean macOS 26 installation and human GUI acceptance are not certified. User deferred other-computer testing. Current-source P1 values are measured separately in task025 below. MCP-excluded workspace aggregate and DOC-09 Git-engine sign-off decision remain open |
| 2026-09-30 task025 latest-source P1 local-10k | Runs are bound to task024 receipt source `cb4c7194e6df06da893c93a3fc5e0f4c687757deeaa2bea36075061141c9dc1b` (app `b09bcab5350f14bec49ba15864ab4710008ba143a0c5b51049aa8e9368b232a8`). On macOS 27.0 arm64, selected `DesktopV2KnowledgeSearchRuntime` measured 10,000 documents + 5,000 asset metadata, 20 warm-up/200 samples: p95 15.073ms ≤150ms. Actual 127.0.0.1 REST HTTP measured 10,000 current documents, 20 warm-up/200 samples: search p95 12.265ms and read p95 6.522ms, each ≤300ms. Both release-only commands passed serially; REST's in-memory bearer/rate/audit fixture is synthetic and does not touch production Keychain. | Historical task025-source local performance evidence, not macOS 26 clean-machine certification. Exact tests and outcome are in `.tasks/phase013/task025.md`; task023 metrics remain historical. No full workspace aggregate is claimed while MCP is excluded |
| 2026-09-30 task027 final local unsigned receipt and P1 gates | `node scripts/build_unsigned_macos_release.mjs --receipt-file .tasks/phase027/task027-final-local-ui-recent-receipt.json` passed for unsigned arm64 RC `1.0.0-rc.1`/bundle `1.0.0`; read-only same-receipt verifier passed. macOS 27.0 arm64 developer host, 1,379 inputs: source `f8e9e8824fea65c4ed98bac8404d896c37932a85a2e5ba7144af73f0a0c75768`, app `efccaa15957fc5fe2d1e32375b2532e13b4c71fec715d72fe2f78c0c0cf9e372`, DMG `92bdd7d4962fcf583bb721144bedd014b6453691a76f3b019efc00bc35105396`. Same-receipt packaged `initial,restart,rest` passed with unchanged identity. Restart verifies Inbox empty, captured document present in root-owned Home recent, Search returns the same document ID, and canonical body reads back. Same-receipt topology passed 1k/5k/10k (3 profiles/0 findings). Related capture/Home suites: 10/10, 4/4, 4/4; desktop TS 1,030/1,030; packaged smoke TS 45/45; Tauri contract 38/38; full Tauri Cargo suite's non-ignored targets passed. Selected desktop-v2 local-10k search (10,000 docs + 5,000 asset metadata, 20 warm-up/200 samples) p95 15.269ms ≤150ms. Actual loopback REST local-10k search/read (10,000 docs, 20 warm-up/200 samples) p95 14.617/8.856ms ≤300ms. | This is local packaged/automated evidence on macOS 27.0 arm64, not all-feature human acceptance, clean macOS 26 installation, production Keychain account certification or public/signed release approval. REST uses synthetic fixtures and in-memory credentials. Other-computer tests are deferred per user's current request. No full workspace aggregate is claimed while MCP is excluded; DOC-09 Git-engine sign-off remains open |
| 2026-09-30 task003 final local unsigned receipt and preservation flow | `node scripts/build_unsigned_macos_release.mjs --receipt-file .tasks/phase027/task003-local-release-receipt.json` passed with DMG/app identity verification; same-receipt package probe passed `initial,restart,preservation,preservation_restart,rest`. macOS 27.0 arm64, unsigned RC `1.0.0-rc.1`/bundle `1.0.0`, 1,382 source inputs: source `003d9acf614a4143b8547ee715b32e7a7eafff145b938c70e8e703116c9a6f47`, app `1733b871eb23b41cf2dce88c3eb81bf5924a4f636fcaca9b997b126053be72c2`, DMG `53b8ba3e16aef8aefa45e452b1059e3af9d45536e8dcb35f893c116e79c6154a` ([path-free receipt](../../../.tasks/phase014/task003-local-release-receipt.json)). The synthetic packaged flow shares one asset across two documents, unlinks one association, restores the prior attached version, performs workspace backup/restore, then launches a distinct process to read back both documents' current/history, exact bytes/metadata/reference count/associations and Canvas/Graph projections. On the exact source, desktop TS 1,031/1,031; focused package-probe TS 14/14; related Rust/Tauri tests 10 targets 58/58. Release/serial p95: 50-doc current/history/version 0.097/0.252/0.097ms (20 samples, 0 warm-up); asset metadata 0.151ms; standard 1,024-line current/version diff and restore preview 0.128/0.120/0.147ms (20 samples, 5 warm-up); document asset list (120) 6.808ms, workspace asset list (300) 5.336ms, detail 0.204ms (40 samples); Graph 120 nodes/119 edges 0.406ms (100 samples); Canvas 2,000 nodes/4,000 edges 0.444ms (30 samples); desktop local-10k search 15.176ms (10,000 docs + 5,000 asset metadata; 20 warm-up/200 samples); loopback REST local-10k search/read 15.115/7.946ms (10,000 docs; 20 warm-up/200 samples). All applicable budgets passed | Current-source local synthetic/package evidence only. Not full workspace aggregate (MCP excluded), production Keychain account test, clean macOS 26 install, human GUI acceptance, signed/public release or DOC-09 Git-engine approval. User deferred other-computer testing |
| 2026-09-30 task004 latest local unsigned receipt and title readback | `node scripts/build_unsigned_macos_release.mjs --receipt-file .tasks/phase027/task004-local-release-receipt.json` passed with DMG/app identity verification; same-receipt probe passed `initial,restart,preservation,preservation_restart,rest`. macOS 27.0 arm64, unsigned RC `1.0.0-rc.1`/bundle `1.0.0`, 1,382 inputs: source `794ab1a99d508a980f7a193ba89ef7eda673c034a74f99740c185ff5a33e5c5e`, app `985a303e71fa26a61ef7520d2f72e25b855bd8a263b7096f4af13dcb8cb40182`, DMG `ac1328c4d7eab215696aaed31b4e1e2c2f58c0e5714cc4e93a2e9048c03ab707` ([path-free receipt](../../../.tasks/phase014/task004-local-release-receipt.json)). The synthetic flow verifies that both linked-document titles resolve from restored canonical current Markdown after workspace backup/restore and a separate process restart, alongside current/history, exact asset bytes/metadata/associations and Canvas/Graph readback. Current-source desktop TS 1,031/1,031; package-probe TS 14/14; title targets 2/2; related Rust/Tauri 10 targets 58/58. Release/serial p95 (all ≤300ms): current/history/version 0.053/0.137/0.047ms (50 docs, 20 samples, 0 warm-up); diff/version diff/restore preview 0.136/0.152/0.189ms (1,024 lines, 20 samples, 5 warm-up); document asset list (120) 7.448ms, workspace asset list (300) 5.817ms, detail 0.215ms (40 samples); Graph 0.454ms (120 nodes/119 edges, 100 samples); Canvas 0.424ms (2,000 nodes/4,000 edges, 30 samples); desktop local-10k search 15.341ms (10,000 docs + 5,000 asset metadata, 20 warm-up/200 samples); loopback REST local-10k search/read 21.258/7.006ms (10,000 docs, 20 warm-up/200 samples). All observed budgets passed | Local synthetic/current-source evidence only. Not full workspace aggregate (MCP excluded), production Keychain account test, clean macOS 26 install, human GUI acceptance, signed/public release or DOC-09 Git-engine approval. User deferred other-computer testing |
| 2026-09-30 task027 final local unsigned receipt and P1 gates (historical) | `node scripts/build_unsigned_macos_release.mjs --receipt-file .tasks/phase027/task027-final-local-ui-recent-receipt.json` passed for unsigned arm64 RC `1.0.0-rc.1`/bundle `1.0.0`; read-only same-receipt verifier passed. macOS 27.0 arm64 developer host, 1,379 inputs: source `f8e9e8824fea65c4ed98bac8404d896c37932a85a2e5ba7144af73f0a0c75768`, app `efccaa15957fc5fe2d1e32375b2532e13b4c71fec715d72fe2f78c0c0cf9e372`, DMG `92bdd7d4962fcf583bb721144bedd014b6453691a76f3b019efc00bc35105396`. Same-receipt packaged `initial,restart,rest` passed with unchanged identity. Restart verifies Inbox empty, captured document present in root-owned Home recent, Search returns the same document ID, and canonical body reads back. Same-receipt topology passed 1k/5k/10k (3 profiles/0 findings). Related capture/Home suites: 10/10, 4/4, 4/4; desktop TS 1,030/1,030; packaged smoke TS 45/45; Tauri contract 38/38; full Tauri Cargo suite's non-ignored targets passed. Selected desktop-v2 local-10k search (10,000 docs + 5,000 asset metadata, 20 warm-up/200 samples) p95 15.269ms ≤150ms. Actual loopback REST local-10k search/read (10,000 docs, 20 warm-up/200 samples) p95 14.617/8.856ms ≤300ms. | This is local packaged/automated evidence on macOS 27.0 arm64, not all-feature human acceptance, clean macOS 26 installation, production Keychain account certification or public/signed release approval. REST uses synthetic fixtures and in-memory credentials. Other-computer tests are deferred per user's current request. No full workspace aggregate is claimed while MCP is excluded; DOC-09 Git-engine sign-off remains open |
| 2026-09-28 Phase 5B release 성능 | macOS 27.0 arm64 developer host(12 CPU; 직렬 측정). `cabinet-platform` query 50 documents/0 warm-up/20 samples: 7 targets p95 0.011–0.168ms; standard diff/restore 1,024 lines/5 warm-up/20 samples: 3 targets 0.113–0.143ms. `cabinet-desktop-shell`: Graph 120 nodes/119 edges/100 samples 0.415ms; Canvas 2,000 nodes/4,000 edges/30 samples 0.219ms. Dev-only P1 FTS5 candidate local-10k, 12 scenarios/20 warm-up/200 query/100 mutation samples: max search p95 1ms, max commit-to-search <1ms (integer ms display truncates), within 150ms/1s. Latest recorded task027-source desktop-v2 and actual REST P1 results are in the task027 row above; task025 is historical. Global Graph completion 1,000 documents/10 pages/50 samples: historical 0.861ms. | Earlier source-test evidence; host is macOS 27.0, not macOS 26 certification. Clean-machine install/user GUI approval is a separate gate, currently deferred |
| 복원 실패 보존 | REQ-06 집중 회귀: 비종결 journal·실패 보상·같은 operation 재시도, claimed/prepared·pending 재시작 복구가 통과했다(`local_restore_document_revision_runtime_tests.rs` 6개, `local_restore_projection_recovery_runtime_tests.rs` 8개, journal 15개, legacy preimage 단위 2개). Root-scoped mutation guard 보강 뒤 관련 adapter integration 30개(5개 suite)와 lock unit 1개, desktop authoring integration 18개, Tauri shell unit 23개가 통과했다. Child-process test는 실제 `DesktopDocumentChangeSink` 성공 후 terminal journal 전 exit 77, terminal journal 완료 직후 응답 전 exit 78을 각각 재현해 이전 current 보상 또는 committed current 보존·Home 재전달·같은 operation 재시도와 history 3개를 검증했다. 별도 desktop mutation runtime의 create→update 공유 commit/current/history readback도 통과했다. task003 separately verifies the successful restore→backup/restore→restart flow on the receipt identity above. 2026-09-28 workspace aggregate 1,879/0/4는 이전 source snapshot의 결과다 | The failure-injection evidence and task003 successful-path package evidence are distinct; current workspace aggregate remains unclaimed under MCP exclusion |
| clean-machine 설치·GUI | 현재 로컬 개발 호스트 macOS 27.0 arm64에서 packaged UI/restart는 자동 smoke로 확인. 별도 clean macOS 26 computer는 사용자의 현재 요청에 따라 미사용 | 사용자가 이 범위를 재개할 때 개발 도구 없는 macOS 26 arm64에서 DMG→Applications·실제 입력·재시작 acceptance를 별도 실행. 자동 UI/restart smoke는 사람 GUI acceptance를 대신하지 않는다 |
| 최종 RC | 미완료 | 자동 gate와 설치·GUI 모두 같은 artifact에서 통과 |

과거 phase012 첨부 수정 receipt(task024; 최종 인증 아님):

- source: `ec1ab9d31500b2e9d206b0d3bdce05a80c0ec54ece7d9c16e80a5db00b04e752`
- app digest는 위 보관 task 본문에 독립 기록이 없으므로 최종 Phase 5 receipt에서 함께 보완한다. DMG identity 검사 통과 기록만으로 최종 digest chain을 완성했다고 간주하지 않는다.
- DMG: `e23999e3bc3843974115000f1ca48ee98cff4ee6355f6d6999a34286399e59af`

task011 첫 로컬 진단 receipt(최종 인증 아님):

- source: `482fe4d761629e7796888fb72b5f9e0cc3d89b1f13385ca52f4da9a56b0c521e` (1,376 files)
- app: `991b6c46c0682b3ccfb166132ee727a5af65c4f57a7eeff00d9f105d1310fddc`
- DMG: `50314629506564db7b32bb811357b23700773a4602bf5c5913c47e8c6c8e9864`
- `node scripts/build_unsigned_macos_release.mjs --receipt-file <새 JSON 경로>` exit 0, DMG app identity 통과. 같은 receipt를 지정한 `node scripts/probe_unsigned_macos_package.mjs --receipt <JSON> --app <.app> --dmg <.dmg>` 두 차례 exit 0(`initial,restart,rest`). 개발 호스트의 synthetic profile이며 clean-machine GUI 승인은 아니다.

task011 최신 재빌드 receipt(최종 인증 아님):

- source: `12655a534801bf73e1d3cfdf80284a5316fd860f328ee5f1191dcfdc6d347873` (1,376 files)
- app: `991b6c46c0682b3ccfb166132ee727a5af65c4f57a7eeff00d9f105d1310fddc`
- DMG: `bb710bceeacd335805093d0f36f4cedffbd0a4b5dd0d43a4e4c24940f01478db`
- fresh build·DMG app identity exit 0. 동일 receipt의 첫 no-rebuild probe exit 1, `PACKAGE_PROBE_INITIAL_FAILED`, `PROCESS_EXIT_NONZERO`, process exit `1`, native `PHASE012_PACKAGED_UI_DOCUMENT_CREATE_FAILED`. process 원문·사용자 데이터는 보존하지 않았다. app bytes는 앞선 통과 receipt와 동일하므로 단발 통과를 안정성 증거로 승격하지 않는다.

task012 포커스 진단(최종 인증 아님):

- substage source `dc8e77380ecc25b14a6f864329025b74a9ffa75f9ba1a5656b54ef5328456777`, app `1637de52634eadd5e60a6da8d7a060d23d20fe09f523a916713f39329f2e1b43`, DMG `26d7b3a0a17f6655436f16f9903a479eea6976d0b0544a38dc8bd91260acfe6f`: fresh build/DMG identity 통과, no-rebuild initial exit 1 `PHASE012_PACKAGED_UI_DOCUMENT_CREATE_FOCUS_FAILED`.
- 포커스 준비를 실제 DOM 상태로 기다리는 source `b6d37e0e2fccacc48fb5f33e03004107fc3bfd209310408beff1ccdf29cc9732`, app `b3153e9fb920f8788f4717248738d328e894ac8884eb093bbd075f8362d2276d`, DMG `e7ab012da71d1a3946a45a9c50aab2d5f892c1dff582f24a43cfae70c31fceff`: fresh build/DMG identity 통과. no-rebuild initial은 성공 표식 없이 `PROCESS_TIMEOUT`; 직접 실행도 종료 제한 뒤 명시적 종료까지 생존했다. 해당 시점 macOS session은 `loginwindow` 전면·잠금 값 `1`이었다. 현재 tooling은 정해진 timeout에 direct child를 강제 종료하도록 별도 수정했으며, 이 두 receipt는 후속 source 변경으로 historical이다.
- 문서 생성 action/focus/readback TS 회귀 36개와 native report 계약 29개, probe 종료·출력 제한 13개가 통과했다. 잠긴 세션의 결과는 실제 사용자 GUI 승인 또는 잠금 해제 상태의 package smoke 통과를 대체하지 않는다.

## Verified Personal-Local Artifact — 2026-10-13 (same-Mac automated scope)

최신 [final receipt](../../../.tasks/phase030/task077-final-release-receipt.json)는 source c58de2a462a9dbcba3ee1cc05be5e96c5f0b18cd1b631e87587feeca2e2e9e36/1445 inputs, app a42c9bc7869adfa36b55e6145ad0b8aa7bb0c9b16d1cd70aa950bdc505834b85, DMG069a64624a0b844b7690d5ce2c348e69028e1b3fb0092ca48308b3d630193f8d의 unsigned build/DMG 내부 앱 identity/readback 근거다. [Task077](../../../.tasks/phase030/task077.md)의 실제 공식5stage·WebView1k/5k/10k·3profiles/0findings·source/app identity·post receipt/cleanup이 통과했다. [Task076](../../../.tasks/phase030/task076.md)의 실제 원본 삭제 중단 UI 재시도→restart·checksummed operation1개/completed·원본/metadata/FTS 부재·공유 Document/archived Canvas 보존·저장 snapshot 일치는 byte-identical appa42…와 unchanged nonMarkdown code/resource로 승계한다. 최종 문서·source index·요구·자원 감사까지 통과해 현재 A1~A4 계획을 완료했다. 이전 FAIL/receipts는 historical로 보존하며 원인/host 안정성·사람 GUI·clean-machine·서명/최종 RC 인증이 아니다.

[Task072](../../../.tasks/phase030/task072.md)의 [historical receipt](../../../.tasks/phase030/task072-local-release-receipt.json)는 sourcebb3487…/1444의 당시 fresh unsigned build/DMG identity/readback 근거다. 같은 당시 receipt의 [Task073](../../../.tasks/phase030/task073.md) actual topology3profiles/0findings도 historical이며 현재 source 인증으로 재사용하지 않는다. 현재 fixed outputs는 위 task077 final receipt가 소유한다.

Task074의 [첫 diagnostic receipt](../../../.tasks/phase030/task074-diagnostic-release-receipt.json)는 source `d1e8b958…`의 build/DMG identity/readback 근거다. 해당 actual initial은 137actions/71durable readbacks와 첨부 흐름을 완료했지만 p95 1076ms>300ms로 FAIL했고, 같은 artifact의 LaunchServices 비교는 첨부 열기에서 FAIL했다. 실패 시 활성 첨부 버튼을 캡처했으며 원인·해결은 미확정이다. 이후 제한된 실패 사유 진단 source `5ce47e1a…`의 [focus diagnostic receipt](../../../.tasks/phase030/task074-focus-diagnostic-release-receipt.json)는 build/DMG/readback PASS다. 그 artifact의 fresh direct/observer PASS와 공식 CLI FAIL은 task074에 함께 기록하며, 전자는 후자의 해결 증거가 아니다. 재기동 뒤 이전 `/tmp` 원본 로그·synthetic profile은 소실됐고 task/receipt 이력을 보존했다. 새 bounded focus-wait source `8ec79610…`/1445 inputs는 direct83PASS·전체TS1134PASS이며 package build는 위 새 receipt로 완료했다. 이전 receipt를 새 source 인증으로 재사용하지 않는다. 기존 keyboard focus·timeout·성능 budget은 유지했다.

## Local Task Archive

2026-10-07 권장 보관 후 새 계획: 직전 활성 plan/state/task001~003 총 5개를 [phase029](../../../.tasks/phase029/plan.md)에 이동했고 phase001~028과 소스 변경은 유지했다. [활성 계획](../../../.tasks/phase030/plan.md)은 REQ-04의 남은 기능을 저장 경로 보호·알려진 실패 마감 → 삭제 runtime/중단 복구 → 기존 Assets 연결 → 같은 Mac 앱·성능·문서 인수 순서로 고정한다. D1을 유지하며 전체 writer gate 통과 전 삭제 action은 비활성이다. MCP·신규 API·타 컴퓨터·최종 RC는 제외한다.

현재 판정(2026-10-13): 개인 로컬 첨부 수명주기 계획 A1~A4를 완료했다. 저장 안전성은 task045, 삭제·복구/D1은 task046~049, 기존 Assets는 task050~054, 최신 실제 삭제 중단 UI 재시도·restart exact 저장 결과는 [task076](../../../.tasks/phase030/task076.md)이 소유한다. [Task077](../../../.tasks/phase030/task077.md)은 최종 문서/색인·전체TS·unsigned app/DMG receipt·공식5stage·actual WebView 규모·자원 정리와 요구별 증거 감사를 통과했다. Rust/storage unchanged 범위의 전체2677PASS(task069)와 조건별 성능(task057~067)을 구분해 승계하며 재실행하지 않은 과거 결과를 새 측정으로 주장하지 않는다. Source/app/DMG identity와 실제 조건은 [MVP_RELEASE](../../../MVP_RELEASE.md)가 소유한다. 완료는 승인된 same-Mac 자동 범위이며 clean-machine·사람 GUI·production Keychain·서명/공개 RC·host 안정성 인증이 아니다. 이전 실패·phase001~029를 보존하고 MCP·신규 API·타 컴퓨터·유예 플랫폼을 자동 활성화하지 않는다.





Task020 receipt는 phase020 당시 identity에 귀속하며 최신 보관은 phase029다. 복원 handoff·old import 소유권 보호와 이후 task045 저장 보호, task046~054 삭제/Assets, task057~069 기능/성능, task074~076 실제 앱 인수를 구분해 승계한다. 현재 남은 작업은 task077 최종 문서·색인·artifact/자원 감사이며 전체 writer·삭제 runtime이 미구현이라는 뜻이 아니다. 보관 이동은 별도 복제/원격 백업이 아니고 과거 receipt는 현재 worktree의 package 통과가 아니다.

과거 증거는 보존하되 최신 결과와 구분한다. `phase004/task040~044`의 UI fidelity/build·initial/restart·51/211/63개 검증, Crepe 전환의 693개 JS·9개 diff, 2026-07-27의 925개/1k·5k·10k, 이후 932개와 976개 aggregate는 각각 당시 source 범위다. 과거 셸의 120초 실행 제한은 현재 환경의 제한이나 전체 Rust 미실행 근거로 재사용하지 않는다. task023에는 이후 Rust aggregate 통과 기록이 있으며, 그것도 task024 이후 최종 source의 통과를 뜻하지 않는다.

## Current Hardening

원본 삭제·저장 보호·복구·기존 Assets 연결은 task045~054에서 기능 인수를 완료했다. Task069 Rust 회귀와 task057~067 조건별 성능을 승계하고, task074~076 actual 앱/저장·task077 final source package/전체TS/문서·자원 감사로 A1~A4를 마감했다. Phase021~029의 focused 수치/당시 미완료 checkpoint는 historical이다. Clean-machine·사람 GUI·production Keychain·서명/공개 RC와 host 안정성은 미실행/제외다.

- 공통 앱 셸, `ko-KR` 사용자 표현, 내부 ID 비노출과 visible action 연결을 통합했다.
- 문서 제목의 단일 원천을 Markdown 첫 줄로 고정하고 create command와 문서 UI의 별도 title 입력을 제거했다.
- 문서 기본 editor를 Crepe-backed Milkdown WYSIWYG/Live Preview 단일 surface로 전환하고, CodeMirror를 `원문 편집` modal의 raw Markdown source editor로 유지했다.
- 생성, 수정, 복원, durable readback, projection 처리와 재시작 후 Canvas 표시 제목을 Rust와 desktop 통합 테스트로 검증했다.
- macOS 26 arm64 release/no-sign app·DMG 빌드 기록을 보유한다. clean-machine 승인은 별도다.
- 문서 첨부, version diff와 비파괴 restore의 세부 안전 계약을 `PROJECT.md`, `AGENTS.md`와 `ROADMAP.md`에 동기화했다.
- 좌측 하단 문서 바로가기를 route별 데이터가 아니라 root-owned recent document shortcuts로 통일했다. Home, Search, Document, Graph, Canvas, Assets, Backup route는 같은 바로가기 목록을 공유해야 한다.
- Document 메뉴는 검색 route의 별칭이 아니라 마지막 작업 문서로 돌아가는 진입점이어야 한다.
- Penpot `20260721` 기준의 shell, route action, Graph, Canvas, Assets, Backup 화면은 archive 기준 route regression과 packaged smoke에서 검증되었다.

## Logging And Security

### Product Log

사용자 영향, 주요 상태 전이, 안정적인 error code, retryability와 처리 시간 구간만 기록한다. 문서 body, 첨부 bytes, secret, token, 절대 경로와 전체 객체 dump를 기록하지 않는다.

### Field Debug Log

workspace/component 범위와 만료 시간이 있는 명시적 session에서만 활성화한다. 식별자는 마스킹하고 원문 콘텐츠는 기록하지 않는다. 활성화와 종료는 Product Log event로 추적한다.

### Development Log

로컬 개발과 테스트에서만 사용한다. 프로덕션 기본 동작과 package 결과물의 필수 경로에 포함하지 않는다.

## Known Limitations

- 현재 대상은 release/no-sign app·DMG다. clean-machine 설치·GUI 검증은 미완료이고 서명·notarization·updater·공개배포는 제외다.
- Windows/Linux package와 native UI는 인증하지 않았다.
- Markdown table은 preview에서 grid로 렌더링되며 CodeMirror source 자체가 WYSIWYG table widget으로 변환되지는 않는다.
- 현재 편집기는 Crepe-backed Milkdown WYSIWYG/Live Preview 단일 문서 surface와 CodeMirror 기반 `원문 편집` modal을 제공한다. 저장 canonical form은 Markdown source이며, Milkdown/ProseMirror internal state를 저장하지 않는다.
- 문서 제목은 별도 필드가 아니다. 제목을 바꾸려면 Markdown 본문의 첫 번째 줄을 수정하고 저장해야 한다.
- native attachment preview는 허용된 형식과 크기로 제한된다. OCR, 대용량 media transcoding과 모든 파일 형식 preview는 제공하지 않는다.
- Web preview는 데스크톱 UI 개발용이며 로컬 설치 앱의 저장소를 대체하지 않는다.
- 서버 호스팅, SaaS, 멀티 사용자, 실시간 공동 편집, 조직 관리, SSO/SCIM과 과금은 의도적으로 비활성 범위다.
- Windows/Linux/Web/iOS/Android 지원을 macOS 결과로 대신 주장하지 않는다.

## Release Rule

완료된 데이터 보존 계획의 Task 020 receipt는 `.tasks/phase020/`의 historical source/artifact evidence다. 현재 `.tasks/plan.md`는 REQ-04 첨부 원본 영구 삭제 후속 작업이며, 이전 receipt는 이를 통과했다는 뜻이 아니다. Task 020 증거 역시 다른 컴퓨터·사람 GUI·최종 RC gate를 통과했다는 뜻이 아니다. Gatekeeper 설정 변경이나 quarantine 제거를 요구하지 않는다.

기능 완료는 버튼이나 route의 존재, task checkbox 또는 과거 phase marker만으로 판단하지 않는다. 같은 source fingerprint에서 실행된 command result, durable readback, restart/reopen, performance, visual, security와 packaged native evidence를 함께 통과해야 한다.

