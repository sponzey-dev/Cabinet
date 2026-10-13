# 개인 로컬 첨부 수명주기 완결 — 남은 기능 개발 계획
Status: In Progress — Phase 1·old import 소유권 scoped 완료, 전체 writer 감사; 전체 기능 완료 아님
작성: 2026-10-07 / Archive and create / macOS personal-local

## 1. Goal and Scope

하나의 목표: 기존 Assets에서 미사용 첨부 원본을 안전하게 영구 삭제하고, 중단·재시작·문서 복원·workspace 백업 후에도 현재 데이터와 검색이 일치하게 한다. 기능을 늘리는 계획이 아니라 현재 REQ-04의 미완성 수직 흐름을 닫는 계획이다.

- 포함: 미종결 복원 handoff 검증, 오래된 import 보상 소유권, 전체 production writer 보호, 원본 삭제 runtime/Assets 연결, 같은 Mac 앱·성능·문서 검증.
- D1 고정: current Document와 archived 포함 current Canvas 참조가 모두 0일 때만 삭제한다. History와 기존 backup/export는 보존한다. 필요한 원본이 없는 문서 restore는 `BlockedMissingAssets`로 no-write 실패한다. 미래 backup에서는 삭제 bytes를 제외한다.
- 제외: MCP, 신규 REST/write API, AI, 서버·협업·조직·SaaS, 신규 import/export 형식, UI 재설계, 다른 컴퓨터·실사용 profile, signing/notarization·최종 RC·사람 GUI 인증. 기존 opt-in REST read/search는 영향 회귀만 한다. 다른 플랫폼은 `deferred_future`다.
- 작업 크기: task 하나는 같은 실패 원인/계약에 속한 행동 1~2개만 포함한다. 독립적인 새 기능은 후보로 기록하고 자동 편입하지 않는다. 검증 완료 전 다음 의존 단계로 이동하지 않는다.

## 2. Current Plan Assessment

- 사용자 권장 보관 승인에 따라 기존 root 5개(plan/state/task001~003)를 [phase028](phase028/plan.md)에 이동했다. phase001~027과 기존 dirty 소스는 그대로 보존했다. 이동은 별도 백업이 아니다.
- [task001](phase028/task001.md)의 rollback 소유권·중단 재개와 [task002](phase028/task002.md)의 complete bounded discovery/durable status readback은 scoped 완료를 승계한다. 이미 통과한 경계를 다시 개발하지 않는다.
- [task003](phase028/task003.md)은 reopen→durable projection enqueue/readback→finalize 순서, 같은 admission 유지, 실패 RecoveryRequired를 구현했다. 기록상 core 집중12·adapter63·Native51·TS35 terminal PASS다. 보관 시점 전체 usecases 실행(session8122/PID99762)은 살아 있고 최종 결과는 미확인이다. 이를 완료로 승격하지 않는다.
- 중간 Graph 실패는 test fixture의 legacy pointer authority 불일치였고 두 sink를 authoritative 정책으로 맞춘 최종 Native51에 포함됐다. 보관 기록의 과거 실패/다음 수정 문장은 chronology이며 새 작업 지시가 아니다.
- 현재 검증: task001에서 동일 source의 full core606 PASS/exit0(ignored/filtered0)와 직접 소비자/review를 완료했다. Task002는 두 actual RED를 live epoch/schema4 owner binding으로 해결했고 adapter84·Native94 terminal PASS/exit0 및 review로 scoped 완료했다. Task003에서 전체 production writer 참여를 감사한다.
- 남은 제품 공백: 모든 쓰기 진입점의 공통 보호와 전체 회귀, 실제 원본 삭제/Assets, 최신 앱·성능 인증. 오래된 import 소유권은 task002의 scoped 증거를 승계하되 전체 writer 보호 완료로 확대하지 않는다. 이전 package receipt는 현재 dirty source의 인증이 아니다.
- 주요 문서의 오래된 활성 task 링크와 반복된 미완료 설명을 현재 계획/보관 증거로 정리한다. 상세 명령·수치는 task/receipt에만 유지한다.

## 3. Architecture and Boundaries

Domain=자격·상태 전이, UseCase=expected version/operation identity·실행 순서·복구 결정, Port=완전한 참조/claim/journal/storage/search 계약, Adapter=durable I/O·DTO 변환, React/Tauri=결과 표현과 조립이다. UI에서 삭제 자격을 재계산하지 않는다.

같은 bootstrap app-root authority를 주입한다. 일반 writer는 shared store gate→workspace exclusive claim→Doc lock 순서를 지킨다. authoritative reload부터 mutation/readback/파생 handoff까지 lease를 유지하고 borrowed proof의 exact root/issuer를 검증한다. Worker는 outer lease 반환 뒤 별도 admission으로 실행한다. Lock/journal authority를 backup payload로 교체하지 않는다.

Current catalog/exact version/Ready association/archived-inclusive Canvas를 현재 참조 authority로 사용한다. History·stale projection·남은 pointer·화면 일부는 참조 증거가 아니다. 첨부 등록/연결/해제/원본 삭제는 별도 유스케이스로 유지한다. Markdown canonical·Milkdown presentation·CodeMirror 원문 modal과 공통 shell 계약을 보존한다.

## 4. Cross-Cutting Rules

- C1 경계/설정: Clean/Layered·명시적 DI, I/O는 port 뒤에서 수행한다. 환경은 bootstrap 1회 읽어 불변 config로 전달한다. 기본 실행은 외부 DB/검색 서버/Git CLI/Node 설치·수동 설정 없이 자동 초기화한다.
- C2 TDD/Tidy: 실패 테스트→최소 구현→review→직접 소비자 회귀. 정리/동작 변경은 별도 작업·커밋이다. 기존 dirty 변경 보존, 자동 commit/일괄 포맷 금지. Core는 fake port/config/clock/logger로 검증한다.
- C3 복구: complete-or-error, exact expected version/operation, durable checkpoint/readback. busy/corrupt/redirect/limit/drift는 no-write 또는 RecoveryRequired이며 추정 성공 금지. 재시도는 version/association을 중복 생성하지 않는다.
- C4 상태/로그: 상태·이벤트·guard·실패·종료를 명시한다. Product/Field Debug/Development를 분리하고 원문·bytes·제목·경로·secret을 기록하지 않는다. Field Debug는 승인·범위·만료, Development는 production 기본 비활성이다.
- C5 증거: 최종 exit·전체 대상·ignored/filtered·source/artifact identity를 기록한다. 출력 없음/timeout/옛 receipt는 PASS가 아니다. 실제 profile을 변경하지 않고 같은 Mac synthetic fixture만 사용한다.
- C6 문서: PROJECT=요구/지원, README=사용 안내, ROADMAP=장기/유예, SCHEDULE=우선순위, MVP_RELEASE=artifact 증거, plan=활성 범위, task/receipt=상세 검증. 링크/source index를 함께 확인한다. root recent shortcuts·마지막 문서 재개·내부 ID 비노출을 유지한다.

## 5. Implementation Phases

### Phase 1 — 복원 handoff의 미종결 검증 마감
Status: Completed — task001 core606 terminal PASS·직접 소비자/review 완료 / C1–6

- 대상: ConfirmBackupRestoreUsecase/WorkspaceRestoreHandoff/queue publisher/Native restore 직접 소비자. 보관 task003 구현을 재작성하지 않는다.
- RED/최소 구현: 기존 Reopening 관찰·경쟁 workspace/store 배제·handoff 실패·status publication 실패 RED를 승계한다. 새 실패가 확인된 해당 경계만 최소 수정한다.
- 검증: 실행 중인 `cargo test -p cabinet-usecases --locked --offline`의 최종 결과/source 동일성을 먼저 확인한다. 실행이 사라졌고 종료 증거가 없으면 미확인으로 기록하고 재실행한다. 완료 기록의 core12/adapter63/Native51/TS35와 계약·error/log/lease 순서를 review한다. 수정 시 변경된 직접 suite를 다시 실행한다.
- 완료: 전체 core terminal 결과와 scoped 소비자 결과가 동일 계약에 귀속되고, enqueue 이전 Completed/실패 성공 오보고/lease gap/worker nested admission이 없다는 review가 있다.
- 중단: 종료 미확인 또는 실패를 filtered PASS로 대체하지 않는다. 안전한 격리 상태를 보존한다.

### Phase 2 — old import 소유권과 모든 writer 참여 확인
Status: In Progress — task002 old import 소유권 완료, task003 전체 writer 감사 / C1–6

- 대상: import publisher/linker/cleanup과 claim/journal/local adapter/Native production entry. 완료 경계 재구현 대신 entry→authority→old/new asset scope→reservation→readback→회귀 근거 목록을 만든다.
- RED: restored old intent, 같은 hash 재등록/new owner, legacy/foreign/corrupt intent 보상이 최신 bytes/metadata/association을 지우지 않는지 검증한다. pending 삭제 중 import/attach/unlink/current/restore/startup/Canvas/metadata/archive/Search rebuild/backup의 busy no-write와 독립 asset 허용을 검증한다.
- 최소 구현: exact live ownership·admission 누락·idempotent 보상만 보완한다. Unknown을 빈 참조로 간주하지 않는다.
- 검증: 관련 import/cleanup/claim/journal 및 Native import/attachment/backup suites, `cargo test -p cabinet-adapters --locked --offline`; 공통 계약 변경 시 해당 usecase/port 소비자도 실행한다.
- 완료: 실제 production entry 목록의 미확인 항목 0, old cleanup의 새 소유권 침해 0, 관련 terminal PASS·review가 있다.
- 중단: writer 우회/누락/불완전 enumeration/미확인 결과가 하나라도 있으면 삭제 action은 비활성 유지한다.

### Phase 3 — 원본 삭제 runtime과 기존 Assets action
Status: Not started — Phase 2 전체 완료 후 활성화 / C1–6

- 대상: 기존 deletion preview/command/lifecycle을 object/catalog/FTS5/journal/startup recovery와 조립하고 기존 Assets 확인·진행·차단·재시도 표현에 연결한다.
- RED: 공유 Document/archived Canvas 참조 차단, 미사용 삭제, stale preview no-write, 각 저장 단계 중단·ambiguous commit/restart, 동일 operation replay, 동일 hash 재등록 후 old replay를 검증한다.
- 최소 구현: exact absence 및 reservation resolve durable readback 후에만 성공한다. 성공 전에 UI selection을 지우지 않고 실패 시 현재 context/재시도 정보를 보존한다.
- 검증: 직접 Rust/Tauri/TS suites와 실제 저장소 재시작 readback. shell 변경은 Home/Search/Document/Graph/Canvas/Assets/Backup 회귀, editor 변경은 Markdown 무손실 roundtrip/fallback을 포함한다.
- 완료: D1이 실제 runtime에서 성립하고 history/공유 원본/다른 asset/기존 export는 보존된다. restore missing-asset no-write와 미래 backup 삭제 bytes 제외도 직접 확인한다.
- 중단: 참조 판정·ownership·복구 모호성이 발견되면 action 활성화를 보류한다. 신규 API/UI 재설계로 우회하지 않는다.

### Phase 4 — 로컬 앱·성능·문서 인수
Status: Not started — Phase 3 의존 / C1–6

- 대상: 최신 동일 source의 unsigned app/DMG, 같은 Mac 격리 synthetic profile initial→참조 차단/삭제→중단 복구→restart. 기존 `scripts/build_unsigned_macos_release.mjs`의 현재 옵션/receipt 계약부터 확인한다.
- RED/보완: packaged readback 불일치·restart 데이터 손실·성능 초과·문서 상태 불일치를 실패로 기록하고 해당 adapter/경계만 보완한다.
- 검증: 작성/첨부/diff/restore/Graph/Canvas/Search/Inbox/backup/초기화/migration와 기존 opt-in REST 영향 회귀. 표준 JS는 `node --experimental-strip-types --test --test-concurrency=1 apps/desktop/tests/*.ts`, Rust는 `cargo test --workspace --locked --offline`다.
- 성능: current/history/search/link/attachment metadata 및 표준 current↔version/version↔version diff/restore preview의 p95≤300ms. 데이터 크기·warmup·sample·host·build mode를 기록하고 body/history 전체 scan 부재를 확인한다.
- 문서: 요구→test/receipt 대응, 주요 5문서의 현재/부분/미실행/과거/유예 구분, source index/link와 `git diff --check`를 검증한다.
- 완료: 최신 source/app/DMG identity와 기능·성능·initial/restart terminal PASS가 일치한다. 같은 Mac 자동 검증을 사람 GUI/clean-machine/최종 RC 승인으로 주장하지 않는다.
- 중단: hang/locked session/artifact drift는 진단하고 미확인 유지. AGENTS clean-machine 설치 인증은 사용자 제한상 별도 릴리스 gate의 미실행으로 명시하며 다른 컴퓨터를 이번 필수 조건에 넣지 않는다.

## 6. Risks and Decisions

- 오래된 rollback/import 권한 부활: exact operation/live owner와 generation 증거 없이 최신 변경/삭제를 복구하지 않는다.
- 숨은 writer/false-empty: 실제 entry 목록과 complete-or-error 참조 조회로 통제한다.
- nested lease/성공 오보고: reopen→durable handoff→finalize 순서와 worker 분리, 실패 status readback으로 통제한다.
- 과거 수치/계획 chronology 혼동: 보관 링크로 귀속하고 최신 미확인을 완료로 승격하지 않는다.
- 목표 확대: REQ-04 수명주기와 직접 영향 회귀만 진행한다. D1 변경 등 비가역 정책 확대는 해당 행동을 멈추고 사용자 결정 후 진행한다.

## 7. Definition of Done

전체 writer 보호와 backup/import 소유권, 실제 삭제/recovery/Assets, D1, 최신 기능·성능·앱 restart 근거와 문서 통일이 모두 충족돼야 완료다. 하나의 경계 PASS나 과거 package receipt만으로 전체 완료를 선언하지 않는다. 미해소 테스트 skip·미실행 gate는 명시한다.

## 8. Next Actions

1. task001/002는 완료 근거를 승계하고 활성 task003의 실제 writer 감사와 발견된 경계 보완을 계속한다. Inbox 경계 회귀에서 발견된 QuickCapture p95 실패를 먼저 진단한다.
2. 전체 writer audit→삭제 runtime→Assets 연결→같은 Mac 앱/성능/문서 순서로, 한 번에 task 하나를 실행한다. 전체 writer 감사 전 삭제 action은 비활성 유지한다.
3. 사용자의 완료 목표 진행 요청에 따라 구현·검증 루프를 진행한다. 자동 commit은 하지 않는다. 미결 필수 제품 결정은 없다.
