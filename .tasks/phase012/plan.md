# macOS 26 Apple Silicon Unsigned 1.0 Release Candidate Plan

## 1. Goal and Scope

macOS 26 Apple Silicon에서 설치 가능한 Sponzey Cabinet `1.0.0-rc.1` unsigned 릴리스 후보를 만든다. 로컬 Tauri CLI가 동일 source에서 `.app`과 `.dmg`를 생성하며, Applications로 복사한 앱이 개발 도구가 없는 깨끗한 macOS 26 arm64 환경과 지원 대상으로 고정한 기존 workspace 업그레이드에서 핵심 개인 로컬 흐름을 통과해야 한다.

포함 범위:

- `aarch64-apple-darwin`, macOS 26 인증과 unsigned `.app`/`.dmg`
- 반복 실행 가능한 fresh full Tauri build, source/app/DMG provenance와 stale artifact 차단. byte-for-byte 재현성은 별도 입증 전 주장하지 않는다.
- 최초 실행·자동 workspace 초기화, 기존 데이터 migration, 실패 복구와 backup/restore
- Home, Search, Document, Graph, Canvas, Assets, Backup, Quick Capture/Inbox와 opt-in local REST의 packaged 회귀
- 자동 gate와 설치된 앱의 사용자 직접 GUI 체크리스트
- CSP·Tauri permission·Keychain·로그·package content·dependency/license 점검

명시적 제외:

- Apple 서명, notarization, 자동 업데이트와 공개 배포 채널
- Intel, universal binary, macOS 25 이하 인증
- MCP, remote/shared, write API, 서버 호스팅, 멀티 사용자와 타 플랫폼
- 새 AI/provider, OCR, connector, 협업 또는 Graph 외형 기능

## 2. Current Plan Assessment

### 확정 요구

- 사용자 결과: DMG에서 Applications로 복사한 앱을 macOS 26 Apple Silicon에서 설치 후 즉시 사용할 수 있다.
- 성공 기준: 자동 package·기능·성능·보안 gate와 사용자 직접 GUI 체크리스트가 같은 source/artifact fingerprint에서 모두 통과한다.
- 기존 `.tasks` 완료 기록 108개는 `.tasks/phase011`로 이동했고 기존 `phase001`~`phase010`은 유지했다. 새 계획은 **Archive and create** 방식이다.
- 서명 자격 증명은 사용할 수 없으므로 unsigned RC까지만 인증한다.

### 위임된 가정

- release label은 `1.0.0-rc.1`, package architecture는 `aarch64`, 지원·검증 OS와 deployment target은 macOS 26.0 이상 26 계열로 고정한다. macOS bundle은 `CFBundleShortVersionString=1.0.0`, 숫자형 `CFBundleVersion=1`을 사용하고 RC label은 artifact 이름과 receipt에 둔다.
- 설치 artifact는 `.app`과 `.dmg` 모두이며 update channel은 만들지 않는다.
- temporary app-data/profile smoke는 빠른 자동 proxy다. 최종 gate는 개발 도구·workspace가 없는 별도 macOS 26 arm64 machine 또는 disposable VM에서 수행하고, Applications 복사·실제 입력은 사용자 승인 체크리스트로 보완한다.

### 승인된 연동·확장

- 기존 desktop-owned REST, Keychain, Quick Capture, FTS5, durable workspace를 설치 package 안에서 재검증한다. 새 public API나 제품 기능은 추가하지 않는다.

### 제외·후속 후보

- 서명/notarization, 이전 macOS 및 Intel 호환성, 자동 업데이트는 독립 후속 계획이다.
- MCP와 shared/remote/write 범위는 계속 deferred다.

### 미해결 decision gate

- 사용자가 `sponzey-cabinet-icon-v1` release icon을 승인했다. PNG 원본과 macOS `.icns` bundle input, generated-app metadata/payload contract를 유지하며 generic executable icon 상태로 RC를 완료하지 않는다.
- 외부 공개 배포를 시작하려면 Apple 자격 증명, 배포 채널과 지원 OS를 새로 승인해야 한다.

### 구현 근거와 확인된 간극

- 이전 P3는 Rust workspace, TypeScript 952개, REST local-10k와 unsigned package smoke를 통과했다: `.tasks/phase011/task105.md`, `.tasks/phase011/state.md`.
- task001~006으로 `tauri.conf.json`은 `1.0.0`/build `1`, `app+dmg`, macOS `26.0`, 제한 CSP와 core-only capability를 선언한다. `release_bundle_config_contract_tests.rs`, `release_security_config_contract_tests.rs`와 fresh build가 이를 확인했다. 따라서 이전 `0.1.0`/app-only/null-CSP 기준선은 해소됐으며 완료 증거로 쓰지 않는다.
- task002~005의 project-local runner는 target-qualified `aarch64-apple-darwin` output을 비우고 `--no-sign --ci` fresh build 뒤 app/DMG, Info.plist, unsigned signature 상태와 path-free source/app/DMG receipt를 검증한다. task010이 read-only `hdiutil` mount와 logical bundle digest 비교를 추가했고 fresh artifact에서 통과했다. task009도 같은 target-qualified `.app`에서 REST enable/search/read/disable probe를 통과시켰다.
- task022는 사용자 승인 `sponzey-cabinet-icon-v1` PNG 원본과 macOS `.icns`를 bundle input으로 연결했다. config/Rust contract와 runner의 missing metadata·missing payload negative contract, fresh unsigned app/DMG가 `CFBundleIconFile` 및 non-empty icon payload를 확인했다. icon gate는 완료됐지만 clean-machine GUI evidence 전에는 RC 완료를 주장하지 않는다.
- task007은 generic `MigrationRunner`의 unknown/future ledger를 write 없이 거부한다. task011은 실제 desktop bootstrap authority가 `LocalDocumentStoreMigration`의 document-store completed marker임을 분리해 확인했고, future marker가 authoritative roots를 변경하지 않는 `CorruptedLegacy` 거부 test를 통과시켰다. generic runner 성공을 desktop startup 근거로 사용하지 않는다.
- migration의 직접 근거는 clean profile, legacy `authoring-versions`/`authoring-current-version`, `.tasks/phase011` fixture까지다: `document_store_migration_tests.rs`, `phase011_upgrade_backup_restore_e2e.rs`, task008. 임의의 모든 과거 workspace를 지원한다고 주장할 근거는 없다.
- task009가 `scripts/run_unsigned_macos_rest_package_smoke.sh`를 fresh runner 직후 target-qualified `.app`만 probe하도록 교체했다. 기존 `target/release`·독립 source hash 경로는 제거됐지만, 기준 문서는 Phase 5에서 새 command와 current evidence로 갱신해야 한다.
- task012의 current fresh-app UI rehearsal은 BackupCreate에서 fail-closed 했고, task013은 native schema-v2 9-entry manifest와 TypeScript schema-v1-only parser의 adapter contract drift를 확정했다. task014는 schema-v1 8-entry compatibility와 schema-v2 9-entry current contract를 closed allowlist로 분리해 transport/controller/presenter와 fixture를 동기화했고 focused TypeScript 39개와 fresh unsigned app/DMG build를 통과시켰다. 새 packaged initial smoke는 BackupCreate를 통과해 `PHASE017_PACKAGED_UI_CANVAS_TEXT_EDIT_FAILED`까지 진행했으므로 backup은 회귀 방지 계약으로 유지하고 다음 결손과 혼동하지 않는다.
- 기존 성능 자산은 small fixture의 current/history/version/search/link/asset/Graph, Graph/Canvas 대형 fixture와 REST local-10k를 측정한다. task016은 release profile에서 1,024줄 standard Markdown의 current→version diff, version→version diff, restore preview를 각각 5회 warm-up·20회 sample로 p95 ≤300ms로 확인했다: `standard_document_diff_performance_tests.rs`. 이 좁은 usecase benchmark는 installed-app 전체 성능이나 나머지 Phase 4 aggregate gate를 대체하지 않는다.
- task020은 parallel TypeScript aggregate의 wikilink p95 154.309ms가 focused p95 11.569ms와 달랐음을 확인했고, serial aggregate 970/970에서 p95 12.104ms로 통과했다. host CPU contention을 product regression으로 오인하지 않도록 Phase 4 runner만 explicit serial로 고정하며 p95 한도·sample 수는 유지한다. 승인된 task021은 macOS-target Cargo 296개와 installed Node 230개의 full-text third-party notices를 git-ignored build input으로 생성하고, Tauri resource map으로 app/DMG에 넣어 missing/malformed payload를 runner가 거부하게 했다. fresh unsigned app/DMG에서 artifact header와 representative Node/Rust entries가 확인됐다. 이는 license metadata·notice provenance gate이며 별도 법률 적합성 판단을 주장하지 않는다.
- `README.md`의 `Current State`, `ROADMAP.md`의 `현재 개발 상태`, `MVP_RELEASE.md`의 `Local Task Archive`는 이전 REST closeout을 활성 계획처럼 기술하고 일부 test count·latency도 마지막 evidence와 어긋난다. Phase 5에서 historical evidence와 current RC evidence를 구분해 갱신해야 한다.
- `SCHEDULE.md`의 P4 shared 목표는 명시적 승인 전 deferred이므로 이번 개인 로컬 release hardening과 충돌하지 않는다.

### 문서 충돌 ledger

| ID | 심각도·유형 | 기존 계획 / 상충 문서와 위치 | 문제와 조치 | 영향 | 상태 |
| --- | --- | --- | --- | --- | --- |
| DOC-01 | Major · Status drift | 이 계획 §1은 macOS 26 unsigned RC를 목표로 하나, `README.md` `Current State` 9행, `ROADMAP.md` `현재 개발 상태` 45행, `MVP_RELEASE.md` `Package And Verification Commands` 142·146행은 REST closeout과 기존 package script를 현재 상태로 적는다. | Phase 5에서 같은 current fingerprint의 RC build/검증 결과와 남은 clean-machine·GUI gate를 구분해 갱신한다. 과거 fingerprint·count·latency는 archive로만 남긴다. | 사용자와 release operator가 이전 artifact를 현재 RC 증거로 오인하는 위험 | Document update required |
| DOC-02 | Major · Operational drift | `MVP_RELEASE.md` 131~142행과 `README.md` 59~76행은 package smoke 명령을 제공하지만 기존 script는 current runner와 다른 `target/release` output을 요구했다. | task009가 fresh runner 직후의 target-qualified `.app` probe로 구현 불일치를 해소했다. Phase 5에서 문서 command와 receipt 설명을 같은 contract로 갱신한다. | 과거 명령을 실행하면 current source package evidence를 잘못 판정할 수 있음 | Document update required |
| DOC-03 | Major · Architecture drift | Phase 2의 future-schema requirement와 task007 generic ledger evidence가 실제 `apps/desktop/src-tauri/src/main.rs` startup authority를 동일하게 다룬다고 볼 수 없었다. | task011이 document-store completed marker를 desktop startup authority로 확인하고 future marker의 non-mutating rejection test를 추가했다. generic migration을 bootstrap에 추가하지 않는다. | unsupported workspace가 desktop app에서 다르게 처리될 위험 | Resolved in plan |
| DOC-04 | Major · Status drift | `PROJECT.md` `현재 구현 기준선` 117행과 `ROADMAP.md` `현재 개발 상태` 50행은 이전 fingerprint의 packaged UI/restart pass 수치로 current-source 상태를 기술한다. task015의 새 fresh artifact는 initial 200 samples, p95 40ms, error 0와 restart pass를 확인했다. | Phase 5에서 final aggregate fingerprint의 current result와 historical result를 구분해 두 문서를 갱신한다. 현재 성공이 서명/notarization·clean-machine·사람 GUI 승인을 뜻한다고 표현하지 않는다. | release operator가 이전 artifact 수치를 current RC 증거로 오인할 위험 | Document update required |

## 3. Architecture and Boundaries

```text
Project-local release runner
  -> frontend asset build
  -> Tauri composition/build (`aarch64`, app+dmg, no-sign)
  -> immutable artifact receipt + package probes

Installed macOS app
  -> Tauri/platform adapters
  -> existing personal-local usecases and ports
  -> current/history, FTS5, asset, graph/canvas, backup stores
```

- release runner는 build/tooling 경계이며 제품 domain/usecase에 package, DMG, filesystem path 규칙을 넣지 않는다.
- Tauri command는 얇은 adapter로 유지하고 app data path, Keychain, dialog, shortcut, socket은 platform/infrastructure adapter에서만 다룬다.
- canonical document는 Markdown source, current와 history는 별도 query path다. migration은 기존 history/asset/canvas를 덮어쓰거나 성공 전에 current를 전환하지 않는다.
- package probe는 fresh temporary profile만 사용하고 endpoint, bearer, 원문, 내부 ID와 실제 사용자 경로를 receipt에 남기지 않는다.
- artifact identity는 모든 handwritten source/config/lock/build script/release asset의 content fingerprint, `.app` executable/bundle fingerprint, DMG fingerprint와 build configuration으로 연결한다. dirty worktree 자체를 삭제·정리하지 않고 content 기준으로 고정하며 기존 bundle에 binary를 수동 복사한 결과는 RC evidence가 아니다.
- 추가하는 모든 CSP source와 capability permission은 허용할 route/action을 이름으로 고정하고 positive·negative contract test를 가져야 한다. 이를 만족하지 못하면 Phase 0을 실패시키며 `csp: null`로 완화하지 않는다.

## 4. Cross-Cutting Rules

- **C1 TDD:** 각 동작은 실패 test → 최소 구현 → 회귀 test 순서다. package/manual gate도 먼저 fail-closed contract를 만든다.
- **C2 Tidy First:** build harness 정리, 이름 변경, 중복 제거는 기능·보안 변경과 별도 task/변경으로 수행하고 정리 직후 회귀를 실행한다.
- **C3 Layers/IO/Config:** domain은 외부 의존성이 없고 usecase는 port만 사용한다. 환경은 bootstrap에서 한 번 읽어 immutable config로 주입하며 숨은 I/O·전역 mutable state·런타임 환경 변경을 금지한다.
- **C4 State/Recovery:** 초기화·migration·backup/restore처럼 실패·재시도가 있는 흐름은 명시적 상태, guard, error code와 `RecoveryRequired`를 사용한다. 실패는 기존 current/history를 보존하고 같은 operation 재시도는 idempotent하다.
- **C5 Security/Logs:** Product/Field/Development log를 분리하고 token, 본문, 첨부 bytes, 파일명·절대 경로, 내부 ID를 package evidence와 로그에서 제외한다. unsigned 상태를 signed처럼 표현하지 않는다.
- **C6 Compatibility/Performance/Evidence:** 인증 matrix는 macOS 26 arm64만 `passed`, 나머지는 `deferred_future`다. 사용자-facing 조회는 명시된 fixture와 sample 조건에서 p95 300ms 목표를 유지하고 모든 RC claim은 같은 fingerprint에서 생성한다. repeatable fresh build와 provenance를 요구하되 bit-for-bit reproducible claim은 금지한다.
- **C7 Source Documentation:** 의미 있는 변경 디렉터리의 가장 가까운 `source.md`와 계약 가치가 있는 module/declaration 문서를 같은 변경에서 동기화한다. generated/vendor/build output은 제외하고 `source.md`는 탐색용으로만 사용하며 source·test를 직접 검증한다.
- **C8 Worktree Safety:** 기존 dirty worktree와 사용자 변경을 보존한다. task는 대상 파일·evidence를 기록하고 unrelated 변경, 과거 phase와 사용자 데이터를 정리하거나 되돌리지 않는다.

## 5. Implementation Phases

### Phase 0 — RC contract and fail-closed release baseline

- **목표/범위:** release/bundle version mapping, macOS 26.0 deployment target, platform matrix, bundle 종류, unsigned 표시, app icon, artifact receipt와 금지 범위를 executable contract로 고정한다.
- **계층/경계:** release test/tooling, Tauri config, package metadata만 변경한다. 제품 usecase는 변경하지 않는다.
- **RED → 최소 구현:** 구현 완료인 release label `1.0.0-rc.1`, bundle marketing/build version `1.0.0`/`1`, `minimumSystemVersion=26.0`, macOS 26 arm64, `app+dmg`, no-sign, updater 없음, restrictive CSP/capability baseline과 stale artifact 거부 contract를 유지한다. 사용자가 icon 원본을 승인한 뒤에만 icon format·bundle metadata의 positive/negative test를 추가한다.
- **검증:** targeted Node/Rust contract tests, project-local `tauri build --help`, source/config/version consistency, 생성 Info.plist의 identifier/version/minimum-system/icon metadata와 Mach-O arm64 검사.
- **완료:** build 입력과 receipt schema가 signed/public/universal 또는 이전 macOS 지원을 주장하지 않고 불일치 version·target·stale artifact를 차단한다. icon은 승인 asset과 생성 bundle metadata 검증이 추가된 뒤에만 완료다. 지원 upgrade 출발점은 clean profile, phase011 fixture, legacy authoring roots로 고정하고 unknown/corrupt/future schema의 **desktop startup authority별** fail-closed 처리를 확인한다.
- **위험/중단:** restrictive CSP 또는 permission이 현재 UI bootstrap을 막으면 허용 origin/command를 source 근거로 좁혀 재설계하며 `csp: null` 복귀로 통과시키지 않는다.

### Phase 1 — Repeatable fresh `.app` and `.dmg` production

- **목표/범위:** 기존 bundle 재사용 없이 project-local Tauri CLI가 두 artifact를 한 번에 생성한다.
- **계층/경계:** release runner가 frontend build, Tauri build, artifact discovery, fingerprint와 bounded child process만 소유한다.
- **RED → 최소 구현:** missing/stale/wrong-arch/wrong-version/wrong-minimum-OS/partial bundle과 수동 binary replacement를 거부하는 runner tests 후 `apps/desktop`에서 project-local CLI와 `--config src-tauri/tauri.conf.json --target aarch64-apple-darwin --bundles app,dmg --no-sign --ci`를 사용하는 build 경계를 구현한다.
- **검증:** project-local Tauri full build, `file`/bundle metadata, DMG mount 또는 extract read-only inspection, artifact receipt test와 fresh runner에 연결된 REST packaged smoke.
- **완료:** `.app`과 `.dmg`가 같은 source/config와 package executable identity를 가진다는 mount/extract evidence가 있고 fresh output이 아니면 gate가 실패한다. receipt는 입력 manifest와 논리 package manifest를 기록하되 DMG byte 동일성을 보장한다고 표현하지 않는다.
- **위험/중단:** Tauri DMG 생성이 host tool 또는 volume lifecycle 때문에 실패하면 안정적인 error code와 cleanup evidence를 남기고 수동 조립 DMG로 대체하지 않는다.

### Phase 2 — Install, first run, upgrade, and recovery

- **목표/범위:** staging install의 clean-profile 초기화, 실제 Applications 설치와 지원 workspace의 비파괴 업그레이드를 검증한다.
- **계층/경계:** bootstrap/composition root, migration·backup ports와 macOS app-data adapter를 사용한다. package harness는 temp profile만 만든다.
- **RED → 최소 구현:** 먼저 generic migration ledger와 desktop document-store marker의 startup authority를 코드·test에서 구분한다. 그 뒤 clean profile, phase011 fixture, legacy authoring roots, interrupted migration, corrupt/unknown/future schema, corrupt index, backup/restore/restart test를 실패시켜 필요한 최소 recovery를 구현한다. 지원하지 않는 schema는 해당 authority의 데이터를 변경하지 않고 안정적인 오류로 거부한다.
- **검증:** existing migration/upgrade/recovery Rust suites, 자동 harness의 temporary staging install+fresh profile probe, 별도 clean macOS 26 arm64 machine/VM의 DMG→Applications 설치, 재시작 durable readback과 외부 DB/search/Git CLI/Node.js 비의존 확인. 자동 harness는 실제 `/Applications`를 변경하지 않고 unsigned 경고 우회를 자동화하지 않는다.
- **완료:** 최초 실행이 자동 준비되고 세 가지 지원 출발점(clean, phase011, legacy authoring roots)이 통과한다. upgrade 실패는 기존 current/history/asset/canvas를 보존하며 복구 또는 안전한 재시도가 가능하고, clean-machine evidence가 없으면 RC 완료를 차단한다.
- **위험/중단:** irreversible schema/data mutation이나 rollback 불가능성이 발견되면 migration을 실행하지 않고 별도 사용자 승인 gate를 연다.

### Phase 3 — Installed-app critical user journeys

- **목표/범위:** 설치된 artifact에서 개인 로컬 제품의 일상 흐름과 lifecycle을 검증한다.
- **계층/경계:** 기존 React presentation, Tauri adapters, common usecases를 그대로 사용하며 UI에서 규칙을 복제하지 않는다.
- **RED → 최소 구현:** task009의 fresh target-qualified REST probe와 task010의 DMG identity probe를 유지한다. task014의 schema-v1 8-entry/schema-v2 9-entry backup manifest contract test와 39개 focused TypeScript regression을 유지한다. task015는 새 text card의 Canvas surface state, revision, scoped edit action enabled를 failing characterization test로 고정해 smoke 관찰 시점을 최소 보완했고, fresh initial(200 samples, p95 40ms, error 0)과 restart를 통과시켰다. 이후 create/save/reopen/search, attachment, diff/restore, delete, Graph, Canvas, backup/restore, Quick Capture/Inbox, hide/quit/relaunch의 결손만 수정한다.
- **검증:** desktop TypeScript suite, selected Tauri/Rust integration, installed `.app` packaged UI/restart smoke와 content-free visual receipts.
- **완료:** 각 route와 cross-surface title/projection이 재시작 뒤 같은 current version을 가리키고 실패는 안전한 recovery action을 제공한다.
- **위험/중단:** flaky timing을 sleep 증가로 숨기지 않고 readiness/state contract를 고정한다. 실제 사용자 데이터나 비밀값은 fixture로 사용하지 않는다.

### Phase 4 — Security, performance, and aggregate RC gates

- **목표/범위:** package 보안, dependency/license, 조회 성능과 전체 회귀를 같은 source에서 닫는다.
- **계층/경계:** CSP/capability/Keychain/loopback/package content를 각 adapter 경계에서 검증하고 core 계약은 유지한다.
- **RED → 최소 구현:** unauthorized Tauri capability, forbidden origin/resource, secret/internal path leakage, stale REST credential, unexpected executable/library와 누락된 diff/restore 성능 regression tests 후 최소 수정한다.
- **검증:** `cargo test --workspace --locked --offline`, `node --experimental-strip-types --test --test-concurrency=1 apps/desktop/tests/*.ts`, asset build, package smoke와 다음 성능 matrix를 각각 fixture 규모·warm-up·sample 수·host fingerprint와 함께 측정한다. TypeScript aggregate의 host-sensitive p95는 unrelated parallel test CPU contention을 포함하지 않도록 직렬 runner에서 측정하며 p95 한도·sample 수는 완화하지 않는다: small durable fixture의 current/history/specific-version/search/link·backlink/asset metadata, standard Markdown의 current↔version·version↔version diff와 restore preview, 1k/대형 Graph, 2k-node/4k-edge Canvas, REST local-10k 20 warm-up/200 sample. 모든 사용자-facing target은 p95 ≤300ms이며 긴 diff의 background acceptance도 300ms 이내다.
- **검증:** GPL-3.0-only repository 상태와 상용 별도 허가 경계를 바꾸지 않고 third-party dependency/license·notice provenance와 DMG/app 포함 파일을 점검하며 `git diff --check`를 실행한다.
- **완료:** 전체 gate와 명시된 성능 matrix가 통과하고 artifact/receipt/log에 금지 정보가 없으며 설치 앱이 외부 runtime 없이 실행된다. 작은 synthetic test만으로 대형 또는 installed-app 성능을 대신 주장하지 않는다.
- **위험/중단:** unrelated dirty-worktree 실패를 우회하거나 완료로 오인하지 않는다. 실패 소유권이 불명확하면 evidence와 대상 파일을 격리해 계획 task를 중단한다.

### Phase 5 — Human GUI acceptance and release closeout

- **목표/범위:** macOS 26 Apple Silicon에서 DMG 설치 흐름과 실제 입력을 사용자가 승인하고 문서를 현재 evidence로 맞춘다.
- **계층/경계:** 제품 코드는 자동 gate가 발견한 결손만 TDD로 수정한다. 체크리스트와 release 문서는 credential·경로·원문을 기록하지 않는다.
- **먼저 실패할 검증:** clean macOS 26 arm64에서 DMG open → Applications copy → unsigned 경고가 있으면 사용자의 명시적 open → launch, first run, keyboard/pointer, editor/IME, attachment dialog, Quick Capture, Graph/Canvas, backup/restore, REST, quit/relaunch 항목을 미승인 상태로 생성한다. Gatekeeper 설정 변경이나 quarantine 제거를 체크리스트에 넣지 않는다.
- **검증:** 사용자가 체크리스트를 직접 승인하고 자동 aggregate gate와 artifact fingerprint가 바뀌지 않았음을 재확인한다.
- **완료:** README/PROJECT/ROADMAP/MVP_RELEASE/SCHEDULE, capability matrix와 관련 `source.md`가 unsigned macOS 26 arm64 RC와 실제 수치를 일치시킨다.
- **위험/중단:** GUI 수정이나 rebuild로 fingerprint가 바뀌면 수동 승인과 영향받은 자동 gate를 다시 수행한다.

## 6. Risks and Decisions

| 위험/결정 | 통제 |
| --- | --- |
| unsigned 앱을 정식 배포판으로 오인 | artifact/UI/docs에 unsigned RC를 명시하고 signed/notarized/public claim을 금지한다. |
| 단일 host 결과를 넓은 호환성으로 주장 | macOS 26 arm64만 passed, Intel·이전 OS는 deferred로 기록한다. |
| 기존 `.app`에 binary만 교체한 stale evidence | full Tauri build와 app/DMG/source fingerprint chain을 필수화한다. |
| clean profile을 clean machine으로 오인 | temp profile은 자동 proxy로만 쓰고 개발 도구가 없는 별도 macOS 26 arm64 machine/VM evidence 없이는 완료하지 않는다. |
| 지원하지 않는 과거 workspace를 임의 migration | clean, phase011, legacy authoring roots만 지원 matrix에 두고 unknown/corrupt/future schema는 mutation 없이 거부한다. |
| generic icon 또는 잘못된 bundle metadata | 승인 icon, `1.0.0`/build `1`, minimum macOS 26.0과 arm64를 생성 bundle에서 검사한다. |
| CSP/permission 강화로 UI 또는 native action 중단 | route/action negative·positive tests를 먼저 만들고 최소 권한만 추가한다. |
| migration/복구 중 개인 데이터 손상 | 사전 backup, expected-version guard, durable readback, idempotent recovery와 failure injection을 둔다. |
| 자동 smoke와 실제 GUI 차이 | 같은 artifact에 자동 gate와 사용자 승인 체크리스트를 모두 요구한다. |
| native/desktop backup manifest contract drift | native ordered data-class set을 transport allowlist·controller type·fixture와 같은 변경에서 맞추고, complete package가 `Ready` catalog state까지 도달하는 contract와 fresh packaged UI smoke를 모두 실행한다. |
| Canvas visibility를 mutation readiness로 오인 | surface `Ready`, durable revision과 scoped action enabled를 함께 확인하는 characterization test를 먼저 만들고, sleep 증가 없이 같은 guard를 UI와 smoke가 따르게 한다. |
| 긴 aggregate test hang | 단계별 timeout/진행 receipt로 원인을 분류하며 성급한 kill이나 성공 간주를 금지한다. |
| “재현 가능”을 byte 동일성으로 오인 | fresh input manifest와 provenance 재현만 claim하고 byte-for-byte는 별도 입증 전 금지한다. |
| 문서·수치 drift | 마지막 동일 fingerprint 결과로 기준 문서를 갱신하고 오래된 REST closeout 결과는 historical로 표시한다. |

## 7. Definition of Done

- release label `1.0.0-rc.1`인 unsigned `.app`과 `.dmg`가 project-local Tauri fresh full build에서 생성되고 bundle `1.0.0`/build `1`, approved icon, minimum macOS 26.0, arm64 metadata와 provenance chain이 검증된다.
- DMG에서 Applications로 복사한 앱이 개발 도구가 없는 별도 clean macOS 26 arm64 환경에서 외부 DB/search server/Git CLI/Node.js/수동 설정 없이 workspace를 자동 초기화한다.
- clean, phase011, legacy authoring roots upgrade와 실패 injection이 current/history, asset, Graph/Canvas, backup을 보존하고 restart readback 또는 명시적 `RecoveryRequired`로 끝난다. unknown/corrupt/future schema는 write 없이 거부된다.
- 일곱 route, Quick Capture/Inbox와 local REST의 critical packaged journeys가 통과한다.
- Rust workspace, desktop TypeScript, packaged UI/restart, 명시된 전체 query/diff/restore/Graph/Canvas/REST 성능 matrix의 p95 300ms, security/privacy/license gates가 같은 fingerprint에서 통과한다.
- restrictive CSP와 least-privilege capability가 적용되고 secret, 본문, 경로, 내부 ID가 로그·receipt·일반 UI에 노출되지 않는다.
- 사용자가 macOS 26 Apple Silicon 설치본의 GUI 체크리스트를 승인한다.
- 관련 `source.md`/declaration과 README/PROJECT/ROADMAP/MVP_RELEASE/SCHEDULE가 실제 unsigned RC 범위와 수치를 반영한다.
- 서명/notarization/updater, Intel·이전 macOS, MCP·shared·write·타 플랫폼을 완료로 표현하지 않는다.

## 8. Next Actions

1. **task023:** 개발 도구가 없는 clean macOS 26 arm64 machine/VM에서 fresh DMG를 열어 Applications로 복사하고, 사용자가 actual GUI checklist를 승인한다. Gatekeeper 설정 변경이나 quarantine 제거는 요구하거나 기록하지 않는다.
2. task023의 같은 artifact receipt와 GUI evidence가 갖춰진 뒤 README/PROJECT/ROADMAP/MVP_RELEASE/SCHEDULE를 current unsigned RC 상태와 남은 서명·공개배포 제외 범위로 동기화한다.
3. clean-machine·사용자 GUI 승인과 public release documents 동기화 전에는 RC 완료로 표시하지 않는다.
