# 개인 로컬 첨부 원본 삭제 기능 완결
Status: In Progress — Phase 1 및 Phase 2 task004~014 scoped 완료; backup restore/apply·old import owner 남음
작성 기준: 2026-10-06 / macOS 개인 로컬 / Archive and create

## 1. Goal and Scope

하나의 목표: 사용자가 기존 Assets 화면에서 미사용 첨부 원본을 안전하게 영구 삭제하고, 중단·재시작 후에도 문서·Canvas·검색·백업이 모순 없이 동작하게 한다. 기존 핵심 기능을 다시 개발하거나 장기 제품 목표 전체를 한 계획에 넣지 않는다.

- 포함: constructor/시작 migration의 남은 검증, production 변경 경로 참여 감사, Canvas·실제 metadata/archive·Search·backup 보호, 실제 삭제/복구 runtime, 기존 Assets action, 영향 기능·성능·같은-Mac 앱 검증, 주요 문서 통일.
- 유지 D1: current Document와 archived 포함 current Canvas 참조가 모두 0일 때만 원본 삭제. history와 기존 backup/export는 보존. 필요한 bytes가 없으면 restore는 `BlockedMissingAssets`로 변경 없이 실패. 이후 생성하는 backup은 삭제 bytes를 제외한다.
- 제외: MCP, 신규 REST/write API, AI/provider, shared/server/SaaS/협업, 새로운 import/export 형식, UI 재설계, 다른 컴퓨터, 실사용 데이터, 사람 GUI 인증, signing/notarization·최종 RC 승인. Windows/Linux/Web/iOS/Android는 `deferred_future`; 기존 opt-in REST read/search는 영향 회귀만 한다.
- 목표 고정: 이 계획의 종료는 첨부 수명주기 완결이다. 독립 기능 공백은 후속 후보로 남기고 자동 편입하지 않는다. 실행 task는 1~2개 밀접한 행동 단위로 나눈다.

## 2. Current Plan Assessment

- 처리 결정: 사용자의 보관방식·권장안 선택에 따라 기존 활성 기록 11개(plan/context/state/task001~008)를 `.tasks/phase026/`으로 이동했다. phase001~025와 소스 변경은 유지했다. 이는 내부 이동 보관이며 복제본·원격 백업이 아니다.
- 근거 승계: phase020의 로컬 핵심 기능/package, phase021~025의 삭제 정책·command·claim/journal·complete reference reader·첨부/import/startup 보호를 유지한다. 과거 완료 task·실행 cache를 새 계획의 완료 상태로 복제하지 않는다.
- 기존 작업 기록: phase026/task001~007은 startup restore, 일반 restore, current create/update, capture, current delete, legacy scope/canonical bridge의 scoped 완료를 기록한다. task007의 Native98/adapter491 PASS는 당시 source에 한정된다. 전체 writer/현재 앱 인증이 아니다.
- 승계 검증: 보관 phase026/task008의 full exit 미확인은 새 task001에서 당시 source adapter504 PASS/failed0/ignored1/exit0/warnings0와 migration review로 해소했다. 성능1 제외·부모가 실행하는 helper ignored1을 구분한다. task002 첨부 시작 복구 보완 후 final focused34/Native107·추가Native45 및 변경 후 full adapter510 PASS/failed0/ignored1/exit0/warnings0를 확인해 해당 task를 완료했다. 상세 명령·로그는 활성 task가 소유한다. 과거 PID/session·PASS는 현재 생존/전체 완료를 보증하지 않는다.
- 직접 확인한 source: `local_workspace_mutation_claim.rs`의 shared/exclusive store gate, `local_document_store_migration.rs::execute`의 protected effects/read-only warm bootstrap, `delete_original_asset.rs`의 guarded command와 `preview_original_asset_deletion.rs`의 advisory preview가 존재한다. task004에서 Native Canvas write/recovery에 guarded repository와 complete old/new asset scope를 연결하고 startup Graph를 live claim 아래 재조회·검증했다. 동일 source adapter 전체520·Native 집중/영향31 terminal PASS와 코드 review를 확인해 task004를 완료했다. 전체 writer/app 인증은 아니다. source 존재는 제품 인증이 아니다.
- 문서 정리: 보관 당시 반복되던 과거 활성 task 문장·검증 ledger를 정리했다. major5의 현재 요약을 맞추고 상세 수치·로그는 task/receipt가 소유한다. 실행 중 최신 결과와 부분/완료 상태도 같은 작업에서 동기화한다.
- 확정/가정: D1, 개인 로컬, 보관 후 새 계획을 유지한다. 가역적 구현 세부는 기존 port/adapter 패턴을 따른다. 확인된 제품 정책 충돌·미해결 필수 결정은 없다. 계획 수립은 구현·테스트·배포·commit 승인이 아니다.
- 2026-10-07 재확정: 사용자의 `권장안` 선택으로 현재 목표·D1·단계 순서를 유지한다. phase026 보관은 완료되어 재실행하지 않고 활성 계획을 갱신한다. 이 선택으로 신규 기능·플랫폼·commit 권한을 확대하지 않는다.
- 우선 해결할 실제 결함: task015의 경합 덮어쓰기와 후속 writer current의 old rollback 덮어쓰기는 retained admission·durable before/after checkpoint로 차단했고 집중 회귀를 통과했다. 경로·bounded status·staged checksum·전체 preimage 검증도 적용했다. Destructive rollback 중단 구간은 후속 실제 삭제와 구별 가능한 소유권/재개 보호가 아직 없으며 신규 RED로 기록했다. Remaining discovery/readback·run projection handoff도 미완료이고 원본 삭제 action은 비활성이다. 최신 증거는 task015가 소유한다.

## 3. Architecture and Boundaries

`AGENTS.md`에 따라 Domain은 순수 자격·상태 전이, UseCase는 expected version/operation identity·검증·복구, Port는 complete current 참조·claim·journal·object/catalog/Search, Adapter/Infrastructure는 DTO·durable I/O를 소유한다. 같은 bootstrap app-root/workspace authority를 composition root에서 주입한다. Tauri/React는 기존 action·확인·진행·결과를 표현하고 참조 자격을 계산하지 않는다.

current catalog·exact revision/version·Ready attachment marker·Canvas current record를 authority로 사용한다. history, stale projection, 남은 pointer, UI page 일부로 현재 참조를 추정하지 않는다. 문서 current 삭제, 첨부 연결 해제, 원본 삭제는 별도 유스케이스다. Markdown은 canonical, Milkdown은 presentation adapter, CodeMirror는 명시적 원문 modal을 유지한다.

일반 writer 순서는 shared store gate → workspace exclusive claim → Doc lock이다. Whole-store migration은 exclusive store/journal gate를 사용한다. authoritative reload부터 효과·readback·파생 handoff까지 lease를 유지하며 nested claim 대신 검증된 borrowed guard를 쓴다. Warm bootstrap은 검증된 읽기 전용 경로이며 mutation/참조 0 인증이 아니다.

## 4. Cross-Cutting Rules

- C1 경계/설정: Layered/Clean·명시적 DI, 외부 I/O는 port/adapter만. 환경은 bootstrap에서 1회 읽어 불변 config로 전달한다. 숨은 전역/환경 재조회 금지. 기본 실행은 외부 DB/검색 서버/Git CLI/Node 설치·수동 설정 없이 자동 초기화한다.
- C2 TDD/Tidy: 실패 테스트 → 최소 구현 → 작은 정리 → 영향 회귀. 정리와 동작 변경은 별도 작업/커밋. 기존 dirty 변경 보존, 일괄 포맷·자동 commit 금지. domain/usecase는 fake port/config/clock/logger로 테스트한다.
- C3 삭제/복구: claim 안에서 exact expected version·complete current 참조를 재검증하고 destructive write 전에 durable reservation을 기록한다. incomplete/stale/corrupt/limit/conflict는 fail-closed. 중간 실패는 exact checkpoint `RecoveryRequired`, 동일 operation 재시도는 비중복. object/metadata/catalog/Search absence readback와 reservation resolve 후에만 성공한다.
- C4 writer 참여: import/attach/link/unlink/current/restore/startup, Canvas, 실제 metadata/archive, Search worker/rebuild, backup 생성/적용의 production entry 목록을 근거와 함께 유지한다. 전체 old/new asset scope를 검사하며 Unknown을 empty로 바꾸지 않는다. 독립 asset은 허용하되 workspace snapshot/rebuild는 pending 예약을 차단한다. backup apply가 잠금/journal authority를 대체하거나 snapshot의 import owner로 오래된 cleanup 권한을 부활시키지 못하게 한다.
- C5 상태/로그/UX: 첨부·복원·삭제에 상태/이벤트/guard/실패/종료를 명시하고 오류·포트 호출·로그를 테스트한다. restore는 preview expected version, 새 version append, 이전 current 보존, durable readback·파생 일치를 유지한다. Product/Field Debug/Development를 분리하고 bytes/원문/제목/경로/secret 비노출. Field Debug는 승인·범위·만료, Development는 production 기본 비활성. 내부 ID/Git 비노출, root-owned 최근 문서·마지막 문서 재개를 유지한다.
- C6 검증/성능: 같은-Mac synthetic profile만 사용. fake/core/actual runtime/app 증거를 구분하고 command·final exit·fixture·host·source/artifact identity를 기록한다. timeout/hang/출력 없음은 PASS가 아니다. current/history/검색/링크/첨부 metadata·표준 diff/restore preview는 데이터 크기·warmup·sample을 명시해 p95 300ms를 측정한다. 기본 조회에 body/history 전체 scan 금지.
- C7 문서: PROJECT=요구/지원, README=사용자 안내, ROADMAP=장기 방향/유예, SCHEDULE=우선순위, MVP_RELEASE=artifact evidence, plan=활성 범위. source 변경과 함께 의미 있는 `source.md`, 조건부 module header·계약 가치가 있는 declaration을 동기화하고 path/link/중복/누락·실제 계약을 검사한다. generated/vendor/build 제외, index는 탐색용이며 code/test로 판단한다.

## 5. Implementation Phases

### Phase 1 — 승계 검증과 문서 writer 참여 감사
Status: Completed — task001 migration/adapter504, task002 scoped 첨부 startup/adapter510 terminal PASS, task003 selected production 문서 writer 감사
- 목표/경계: phase026/task008의 full adapter 종료·review를 확인하고 부족한 회귀를 보완한다. 완료 문서 writer를 재구현하지 말고 production entry와 공통 authority·complete reader·Ready/current 일치 여부를 추적한다.
- TDD/검증: 남은 우회가 발견되면 busy/reserved/corrupt/incomplete/missing bytes no-write RED부터 수정한다. private/canonical constructor, clean/legacy/restart, authoritative reload·borrowed origin·전체 old/new scope·handoff를 검사한다. `cargo test -p cabinet-adapters --locked --offline` 및 영향 Native authoring/mutation/attachment/migration/import/capture/projection suites를 실행한다. 성능은 C6 별도 gate로 기록한다.
- 완료: 문서/첨부/startup entry마다 보호·테스트 근거가 있고 task008 종료 미확인이 해소된다. 삭제 current를 pointer로 재노출하지 않고 경합 유예는 intent/metadata와 재시도를 보존한다. C1–7.
- 중단: 실제 종료/원 로그가 없으면 미확인 유지. reader fallback이나 Unknown→empty로 불일치를 숨기지 않는다.

### Phase 2 — Canvas·metadata·Search·backup 보호
Status: In Progress — task004~014 scoped 완료; backup restore/apply·old import owner 남음
- 다음 경계: task015 backup restore apply/rollback/recovery와 Native reopen/handoff 보호. task014의 snapshot retained workspace admission·publication/readback을 완료했다. Import compensation owner 무효화도 Phase2 완료 전 필수다. 전체 writer/app/성능 인증은 아니며 근거는 각 task가 소유한다.
- task012 승인 기준: 문서가 없는 workspace도 canonical asset metadata 전체를 bounded complete snapshot으로 발견하고, rebuild attempt별 비중복 work를 durable queue에 전달한다. 동일 lease 아래 canonical record/version과 실제 indexed metadata fields를 대조하며 archived/Missing은 색인 부재를 검증한다. 이전 Ready work나 presence만으로 generation을 활성화하지 않는다. 빈/손상 index·재시작·여러 worker batch·queue/readback 실패를 실제 runtime 테스트로 확인하고, 실패 시 RecoveryRequired를 유지한다.
- 목표/계층: 실제 Canvas 변경/복구/startup projection부터 common authority와 old/new refs를 연결한다. 실제 metadata/archive entry, selected Search worker/rebuild, backup snapshot/apply 순으로 숨은 writer를 닫는다. 없는 metadata UI는 신설하지 않는다.
- TDD/검증: archived Canvas current refs, stale revision, 예약 중 node 추가/복구, startup authoritative reload, metadata version drift, stale Search upsert/rebuild, backup snapshot/apply 및 별도 process 경합을 deterministic actual synthetic stores로 검증한다. 영향 Rust integration/claim subprocess와 Native suites를 `--locked --offline`로 실행한다.
- 완료: production 참여 목록에 보호되지 않은 entry가 없고 pending 삭제 중 새 참조·검색 재등장·불일치 backup이 없다. backup 적용은 common authority와 journal을 보존한다. C1–7.
- 중단: incomplete snapshot·authority 교체·경합·손상은 변경 없이 실패/유예한다. 이 단계 완료 전 삭제 action 활성화 금지.

### Phase 3 — 실제 삭제 runtime과 기존 Assets action
Status: Not started — Phase 2 의존
- 목표/계층: 기존 preview/command를 selected object store/catalog/FTS5/journal과 조립한다. startup 및 명시적 동일-operation 복구를 exact checkpoint에서 수렴시킨 뒤 Tauri/Assets에 영구 삭제 확인·expected version·operation identity·차단/진행/복구 결과를 연결한다.
- TDD/검증: 참조 중 거부, 미사용 삭제, stale preview no-write, 단계별 중단·ambiguous commit·restart·재시도, exact absence와 reservation resolve, reimport된 같은 hash의 잘못된 replay를 검증한다. 영향 Rust/Tauri/TS integration tests를 실행한다. shell 변경 시 전체 route 회귀, editor 변경 시 Markdown 무손실 roundtrip/fallback을 포함한다.
- 완료: actual runtime에서 D1과 idempotency/readback이 성립하고 성공 전에 UI selection/metadata를 지우지 않는다. 과거 history/타 asset/기존 export를 보존한다. 신규 API/UI 재설계 없이 기존 action으로 사용 가능하다. C1–7.
- 중단: 어느 writer든 우회하거나 복구가 불확실하면 action을 활성화하지 않는다.

### Phase 4 — 같은-Mac 앱 회귀와 문서 완료 감사
Status: Not started — Phase 3 의존
- 목표: 최신 동일 source unsigned app/DMG에서 initial → 공유 참조 차단/미사용 삭제 → 중단 복구 → restart의 실제 로컬 workflow를 검증한다. 주요 5개 문서의 상태·보관 링크·유예·source/artifact 근거를 최종 결과로 맞춘다.
- 검증: 작성/첨부/diff/restore/Graph/Canvas/Search/Inbox/backup/최초 실행/migration·기존 opt-in REST read/search 영향 회귀, C6 성능, source/app/DMG identity receipt. missing-asset restore의 no-write와 미래 backup의 삭제 bytes 제외를 durable readback한다. 요구→test/receipt 추적, index/link 검사, `git diff --check`와 계획 존재·범위·완료 표시·보관 경로 직접 검사를 수행한다. 현 plan_workspace.py는 inspect/archive만 제공하므로 없는 validate 명령을 gate로 사용하지 않는다.
- 완료: D1 전체와 최신 영향 회귀가 terminal PASS이고 문서에 부분 구현/미실행/과거 evidence를 완료로 혼동하는 문장이 없다. 같은-Mac 검증은 사람 GUI/clean-machine/최종 RC 승인이 아니다. C1–7.
- 중단: locked session/hang/artifact drift는 진단·미확인으로 남긴다. MCP나 다른 컴퓨터 검증을 필수 gate에 추가하지 않는다.

## 6. Risks and Decisions

| 위험 | 통제 |
| --- | --- |
| 과거 task/cache를 최신 완료로 복제 | phase026 근거 승계 후 source·terminal 확인, 새 상태 초기화 |
| 잠금 순서·nested claim·조회 후 경합 | Root→Doc, exact borrowed origin, reload~handoff 전체 lease |
| Canvas/Search/backup 숨은 writer | production entry 목록과 경합·중단·restart 테스트 |
| Unknown·손상·조회 한계의 false-empty | complete-or-error, bounded 계약, no-write fail-closed |
| partial delete 후 성공 오보고 | durable checkpoint·absence readback·reservation resolve |
| 과거/작은 benchmark를 최신 앱 인증으로 오인 | source/fixture/host/artifact 귀속, 최신 package 별도 gate |
| 반복 문서 ledger와 목표 확대 | 상세 task/receipt 단일 소유, 새 독립 기능은 후속 후보 |

D1과 AGENTS 사이에 확인된 충돌은 없다. 새로운 비가역 제품 계약이 필요하면 해당 행동만 decision gate에서 멈추고 근거·대안을 요청한다. clean-machine/사람 GUI/최종 RC 승인은 별도 후속 목표다.

## 7. Definition of Done

- 모든 production writer가 동일 authority/claim/reservation을 사용하며 canonical current·association·projection·complete reader가 일치한다.
- current Document 또는 archived 포함 Canvas 참조가 남으면 삭제를 거부한다. 성공은 exact object/metadata/catalog/Search absence와 reservation resolve 뒤에만 반환한다.
- 단계별 중단/동일-operation 복구가 비중복 수렴한다. history·공유 참조·타 원본·기존 export 보존, missing-asset restore no-write·미래 backup 제외가 실제 앱 경로에서 검증된다.
- 최신 영향 기능/성능과 같은-Mac app initial/restart가 identity 연결 증거를 갖는다. 미실행/timeout/옛 receipt는 PASS가 아니다.
- 주요 문서·source index·상태·링크가 일치하고 제외/유예를 필수 gate로 넣지 않는다. plan 목표 12,000자/200줄, 절대 20,000자/300줄 이내.

## 8. Next Actions

1. task001 승계 검증·task002 첨부 committed 시작 복구·task003 selected production 문서 writer 감사를 완료했다. task002의 full adapter510·focused34·Native107 및 추가Native45 terminal PASS를 근거로 재사용하며 미실행 앱/성능 인증으로 확대하지 않는다.
2. task004 Canvas와 task005 Native metadata 보호의 scoped 완료 근거는 각 task가 소유한다. task006은 complete current/physical/Markdown scope·live reload·no-write defer를 구현해 Native34/platform24·shared ports/usecases721 terminal PASS와 review로 완료했다. task007은 selected request_reindex/reconcile_current의 retained authority·complete scope·exact queue readback과 영향 회귀를 scoped 완료했다. 최신 focused/shared 종료·fixture/fan-out 근거는 task007이 소유하며 whole-workspace/app 인증이 아니다. task008 SQLite 시작/교체와 task009 recovery 입력 검증도 scoped 완료했다. 이후 borrowed outer authority·generation/rebuild/repair·status → backup 보호로 진행한다.
3. Phase 2 완료 전 삭제 action을 켜지 않는다. 이후 actual runtime → 기존 Assets action → 같은-Mac 최신 앱 → 문서 감사 순서로 종료한다.
4. 이번 권장안 확정은 update mode다. phase026 보관과 task001~014 scoped 완료 기록을 유지한다. task015의 실제 경합 RED를 출발점으로 apply/rollback/recovery부터 reopen·projection handoff까지 권한을 유지하고, busy/reserved/corrupt/redirect no-write·동일 operation 재시도·durable readback을 검증한다. 첫 RED만 통과해도 task015 전체 완료로 표시하지 않으며 직접 영향 회귀와 문서 검토까지 확인한다.
