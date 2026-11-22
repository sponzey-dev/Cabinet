# 개인 로컬 첨부 수명주기 완결 — 기능 개발 계획

Status: Completed — 개인 로컬 첨부 수명주기 A1~A4 완료 / 2026-10-13
작성: 2026-10-07 / Archive and create / macOS personal-local
현재 정리 방식: Update — 이미 완료된 phase029 보관 유지, 재보관 없음
사용자 권장안 확정(2026-10-08 재확인): 기존 보관과 활성 작업을 유지한다. 기능 개발은 Phase 1→2→3→4 순서와 A1~A4 인수 기준으로 진행하며, 보관이나 계획 승인을 기능 완료로 취급하지 않는다. 이번 확인의 활성 root 기록45개와 phase001~029 보관 디렉터리29개를 유지하며 phase030은 생성하지 않는다.

## 1. Goal and Scope

단일 목표: 기존 Assets에서 미사용 첨부 원본을 안전하게 삭제하고 중단·재시작·문서 복원·workspace 백업 뒤에도 current 데이터와 검색을 일치시킨다. REQ-04의 남은 수직 흐름과 직접 영향 회귀만 수행한다.

- D1 고정: current Document와 archived 포함 current Canvas 참조가 모두 0일 때만 원본 삭제. History와 기존 backup/export 보존. 원본이 없는 문서 복원은 `BlockedMissingAssets` no-write. 이후 backup에는 삭제 bytes를 포함하지 않는다.
- 포함: 저장 경로 보호 감사 마감, 발견된 안전성·성능 실패 보완, 삭제 runtime/기존 Assets 연결, 같은 Mac의 격리 앱/restart 검증, 주요 문서 통일.
- 제외: MCP, 신규 REST/write API, AI, 서버·협업·조직·SaaS, 신규 파일 형식, UI 재설계, 다른 컴퓨터·실사용 profile·signing/notarization·최종 RC·사람 GUI 인증. 기존 opt-in REST read/search는 영향 회귀만 한다. 타 플랫폼은 `deferred_future`다.
- 작업 크기: task 하나에 동일 계약의 행동 1~2개. 감사 inventory는 하나로 유지하되 새로 발견한 독립 보완은 별도 task로 분리한다. 계획 전체를 한 task에 넣지 않는다. 선행 gate 통과 전 후속 기능을 활성화하지 않는다.
- 감사 종료 경계: [task001의 production inventory](task001.md)의 활성 저장 경로를 기준 목록으로 유지한다. 각 경로의 admission·plain/bounded I/O·publication/readback·직접 소비자 증거를 완료/미확인/실패로 대조한다. 같은 source의 검증 완료 계약을 다시 개발하지 않으며 새 항목은 D1 또는 A1에 직접 영향을 주는 호출 근거와 실패·미확인 이유가 있을 때만 추가한다. 목록의 미확인/실패가 0이고 최신 전체 gate가 통과하면 감사를 종료하고 Phase 2로 이동한다.

## 2. Current Plan Assessment

- 최종 판정(2026-10-13): A1/task045, A2/task046~049, A3/task050~054 완료와 unchanged Rust/storage 전체 gate/task069·release 성능/task057~067을 승계한다. Task074~076 실제 앱·삭제 중단 UI 재시도/restart 저장 결과, task077 최종c58 source 전체TS1134PASS·unsigned package/DMG·공식5stage·actual topology·문서/색인·자원 감사가 통과해 A4를 완료했다. 같은 appa42… bytes/unchanged nonMarkdown1432files로 기존 exact 저장 증거의 적용성을 확인했다. 이전 실패/당시 checkpoint는 historical이며 host 안정성·사람 GUI·clean-machine·서명/최종 RC 인증으로 확대하지 않는다.

- 이전 task044 완료 checkpoint: Graph owned I/O와 Capture control/Root generation barrier를 실제 RED 뒤 보완했고 Root 직접24PASS/helper1·library163PASS/진단3 및 동일 source Native32089 exit0/242PASS/14suites/QuickCapture p95262ms≤300(20warmup200sample/debug/serial)을 확인했다. 이전310/324ms FAIL과 일부 max latency는 보존하며 host/power-loss 인증으로 확대하지 않는다. 당시 다음 task045 gate는 이후 완료됐으며 최신 판정은 위 항목을 따른다.
- 이전 task043 완료 checkpoint: task043은 actual 단계 측정→create-only 독립 projection pair 보완→partial failure/reopen5PASS→직접78PASS→동일 Native13/235PASS/exit0로 scoped 완료했다. QuickCapture debug/serial warmup20/sample200 p95297ms≤300이며 시작/종료 source 일치를 확인했다. 당시 window309/326ms와 이전312/318ms FAIL은 보존한다. 이후 task044도 scoped 완료했으며 현재 작업은 task045의 전체 A1 gate다. Host 안정성 또는 변경의 단독 인과 효과를 주장하지 않는다. 아래 checkpoint의 당시 실행 중/다음 단계 문장은 과거 상태다.
- 승인된 보관 방식으로 직전 root의 plan/state/task001~003 총 5개를 [phase029](phase029/plan.md)에 이동했다. phase001~028과 기존 dirty 소스는 보존했다. 이동은 별도 백업이나 commit이 아니다.
- 완료 승계: [복원 handoff 검증](phase029/task001.md), [오래된 import 소유권 보호](phase029/task002.md). 이 완료는 해당 계약/source의 scoped 결과이며 최신 전체 제품 인증이 아니다. 같은 경계를 다시 개발하지 않는다.
- 보관 당시 미완료 승계(현재 상태 아님): phase029/task003의 production writer inventory는 활성 task001~045에서 마감했다. 아래 초기 checkpoint의 잔여 I/O·성능·삭제 비활성은 당시 상태이며 현재 Phase1~3 완료를 되돌리지 않는다.
- 기록 충돌 정정: 보관 state/task에는 import consumer12369가 실행 중으로 남아 있으나 이번 확인의 `/tmp/cabinet-import-status-claim-green.log`는 27 passed/0 failed/0 ignored/0 filtered의 종료 요약을 담고 있다. 이는 import suite 근거만 추가하며 전체 writer 완료로 확대하지 않는다.
- 성능의 과거 기준선: 보관된 Native 전체 소비자는 86 PASS/1 FAIL이며 QuickCapture p95 303ms로 300ms 기준을 초과했다. 이 기록과 후속 실패는 보존한다. task008의 좁은 보완 후 최신 Native12suites/207 PASS/p95 253ms가 전체 명령에서 통과했으나 이후 변경의 gate와 최종 제품 성능 인수는 남아 있다.
- task001 Phase 1A 완료: core/port23855는741 PASS/exit0, adapter79975는611 PASS/exit0(ignored1은 부모가 실행한 subprocess helper)다. Adapter21518의354 PASS/1 FAIL/exit101을 보존하고 journal live-lock 실제 RED→stable OS lock 보완→직접 adapter59/Native214 및 전체 회귀를 확인했다. 파일 I/O·QuickCapture 성능은 미해소이며 이 PASS로 Phase 1 전체 또는 삭제 gate를 완료하지 않는다. 상세 source/로그는 task001이 소유한다.
- task002의 Store17 PASS와 Native 기능53 PASS는 scoped 근거다. 전체 Native에서 capture p95 856ms FAIL, 단독278ms PASS, 동일5 suites 재검증54 PASS/p95 292ms가 기록됐다. 재검증 PASS로 이전 실패 원인이나 성능 안정성이 입증된 것은 아니므로 Phase 1C를 유지한다. 상세 source/종료 근거는 task002가 소유한다.
- 권장 보관 방식은 phase029에 이미 적용됐으므로 중복 보관하지 않는다. 주요5문서의 오래된 첫 단계 설명을 실제 진행 상태에 맞춘다. 상세 수치와 source identity는 task/receipt가 소유하고 주요 문서는 지원 상태·순서만 소유한다.
- 권장안 재확정 결정: phase029 보관과 기존 활성 기록을 유지하며 phase030 재보관은 하지 않는다. 완료는 각 task의 source·실제 종료 증거에만 귀속된다. 범위·300ms 기준·삭제 비활성 조건은 바꾸지 않는다.
- 이전 `권장안` 승인도 Update로 적용했다. 당시 활성 root 기록43개와 phase001~029 보관 디렉터리29개를 유지했으며, 당시 첫 단계는 task041의 Native 결과 확인이었다. 현재 첫 단계는 아래 최신 상태와 Next Actions를 따른다. Inspect가 제시한 phase030은 새 보관 후보일 뿐 실행 대상이 아니다. 승인 자체로 task 또는 A1을 완료 표시하지 않는다.
- 승인 시점의 검증 경계: task041 직접93 PASS와 directory descriptor 정책 검증, 변경 전 Native214 PASS/1 FAIL·p95 353ms를 승계했고 Native80668은 당시 종료 미확인이었다. 이후 실제 종료 확인 결과는 아래 최신 상태와 task041에 기록한다. 승인 자체를 검증 통과로 취급하지 않으며 주요5문서는 잔여 감사→전체 gate→삭제 runtime→Assets→앱 인수 순서를 유지한다.

- 이전 task043 checkpoint(현재 상태 아님): 당시 task001~042는 계약별 scoped 완료였고 task042의 고정 잔여 계약은 current publication과 Graph owned I/O 두 항목이었다. Task043의 normal/compensation publication·readback 집중7PASS와 직접78PASS 뒤 Native13은234PASS/1FAIL·QuickCapture p95318ms로300ms 기준을 초과했다. Stage 측정·단독299ms는 진단 근거이며 이 실패를 대체하지 않는다. 당시 task043/A1은 미완료였고 다음은 중복 body read 제거 후보의 실제 RED→보완→동일 Native13 검증이었다. 이후 task043 scoped 완료는 위 현재 판정과 task043이 소유한다. 과거 실패는 보존하고 최신 전체gate 전 삭제action은 비활성이다.
- 이전 task020 gate: Native23751 exit0/209 PASS/12summaries, 같은 debug/serial20warmup200samples p95284ms≤300로 scoped 완료했다. 이전318/317/338/386ms FAIL과 window306ms를 보존하며 이 PASS로 host 안정성·원인 또는 전체Phase1 완료를 주장하지 않는다. Home namespace/publication, queue directory policy와 bounded worker full-sync/join/readback 계약은 승계한다.

## 3. Architecture and Boundaries

Domain=삭제 자격/상태 전이, UseCase=expected version/operation identity·순서·복구 판단, Port=참조/claim/journal/storage/search 계약, Adapter=durable I/O와 mapper, React/Tauri=표현/조립. UI에서 삭제 자격을 재계산하지 않는다.

같은 bootstrap app-root authority에서 shared store gate→workspace exclusive claim→Doc lock 순서를 유지한다. Authoritative reload부터 mutation/readback/파생 handoff까지 lease를 보유하고 borrowed proof의 exact root/issuer를 검증한다. Worker는 outer lease 반환 뒤 별도 admission한다. Claim/journal/live import epoch를 backup payload로 교체하지 않는다.

Current catalog/exact version/Ready association/archived-inclusive Canvas가 현재 참조 authority다. History/stale projection/남은 pointer/화면 일부는 참조 증거가 아니다. 등록·연결·해제·원본 삭제를 별도 유스케이스로 유지한다. Markdown canonical, Milkdown presentation, CodeMirror 원문 modal과 공통 workspace shell은 변경하지 않는다.

## 4. Cross-Cutting Rules

- C1 경계/설정: Clean/Layered·명시적 DI, 외부 I/O는 port 뒤에서 수행. 환경은 bootstrap 1회 읽어 불변 config로 전달. 기본 로컬 실행은 외부 DB/검색 서버/Git CLI/Node 설치·수동 설정 없이 자동 초기화.
- C2 TDD/Tidy: 실제 실패 테스트→최소 구현→review→직접 소비자 회귀. 정리와 기능 변경은 분리. Fake port/config/clock/logger 사용. 기존 dirty 변경 보존, 자동 commit·일괄 포맷 금지.
- C3 복구: complete-or-error, exact expected version/operation, durable checkpoint/readback. Busy/corrupt/redirect/limit/drift는 no-write 또는 RecoveryRequired. 재시도 중 version/association 중복 금지. 원본 삭제 성공은 exact absence와 reservation 해제 readback 이후에만 반환.
- C4 상태/로그: 명시적 state/event/guard/실패/종료. Product/Field Debug/Development 로그 분리. 원문/bytes/제목/경로/secret 비노출. Field Debug 승인·범위·만료, Development production 기본 비활성.
- C5 증거: terminal exit·대상·ignored/filtered·fixture·source/artifact identity 기록. 빈 출력/timeout/과거 receipt는 PASS가 아니다. 같은 Mac synthetic만 사용. Hang은 실제 프로세스/자식 진행으로 진단하며 수치·표본·durability를 낮춰 통과시키지 않는다.
- C5 실행 보완(2026-10-08 WindowServer 진단 후): 자체 Cargo 빌드는 `-j 1`, 테스트는 `--test-threads=1`로 수행하고 GUI/패키지 실행과 중첩하지 않는다. 기존 출력 경로를 재사용한다. 이 제한은 OS 장애의 원인 확정이나 안정성 인증이 아니며 기능·성능 합격 조건은 변경하지 않는다.
- C6 문서: PROJECT=요구/지원, README=사용 안내, ROADMAP=장기/유예, SCHEDULE=실행 순서, MVP_RELEASE=artifact 증거, plan=범위, task/receipt=상세 검증. 링크/source index를 확인하고 root recent shortcuts·마지막 문서 재개·내부 ID 비노출을 유지.

## 5. Implementation Phases

### Phase 1 — 저장 경로 보호와 알려진 실패 마감

Status: Completed — task045 최신 전체 gate와 동일 source Native PASS / C1–6

- 목표/대상: Native 실제 entry와 관련 import/Inbox/Canvas/document/attachment/projection/backup/migration adapter. Inventory를 재생성하지 않고 누락 authority/scope/readback만 닫는다. Private draft/operation intent도 backup membership과 부작용을 근거로 분류한다.
- 먼저 실패할 테스트: Completed import status의 store/Doc 경합·관련/독립 reservation·삭제 current no-queue; Inbox/import journal의 corrupt/redirect/partial publication no-success; 남은 writer 우회 no-write. Source 의심은 실제 RED 전까지 결함 확정으로 표시하지 않는다.
- 최소 구현: 실제 실패가 확인된 admission·bounded/plain I/O·durable sync/readback만 보완한다. QuickCapture 303ms 실패는 단계별 측정으로 좁히고 중복 I/O를 줄이되 claim/file sync/readback을 제거하지 않는다.
- 작업 분할: 1A 기존 full 실행 종료/source 확인과 inventory 마감, 1B 동일 계약별 안전성 보완, 1C QuickCapture 성능 보완. 각 보완에 RED/GREEN/review를 남기고 독립 변경을 같은 task에 섞지 않는다.
- 검증: `cargo test -p cabinet-ports -p cabinet-usecases --locked --offline`, `cargo test -p cabinet-adapters --locked --offline`; 최신 Native import/Inbox/QuickCapture/document authoring·mutation/attachment/Canvas/projection·repair/backup/migration 실제 소비자. 변경 소비자부터 실행하고 감사 종료 source에서 전체 gate를 판정한다.
- 완료: production entry의 미확인 매핑 0, 우회/false-empty/소유권 침해 0, 최신 관련 terminal PASS/review. QuickCapture 기존 warmup20/sample200/300ms 기준을 그대로 만족하며 이전 전체 실패를 재검증 결과와 함께 보존한다.
- 중단: 미확인 writer 또는 안전성/성능 실패가 남으면 Phase 2와 삭제 action 활성화 금지. 종료 증거 없는 실행은 확인 또는 미확인 기록 후 재실행하며 무조건 재시작하지 않는다.

### Phase 2 — 원본 삭제 runtime과 중단 복구

Status: Completed — task046~049 runtime/recovery·D1 Native88/core43/adapter246 직접 gate / C1–6

- 목표/대상: 기존 deletion preview/command/lifecycle을 object/catalog/FTS5/journal/startup recovery와 조립. 새 삭제 정책이나 public API를 만들지 않는다.
- 먼저 실패할 테스트: current Document·archived Canvas 공유 참조 차단, 미사용 삭제, stale preview no-write, 저장 단계별 중단/ambiguous commit/restart, 동일 operation replay, 같은 hash 재등록 뒤 old replay 보존.
- 최소 구현: preview/command 분리, reservation-first 및 expected guard, 정확한 원본/metadata/search 부재 확인, durable resolve, 동일 operation idempotent 재개. Missing original restore no-write와 미래 backup 제외를 직접 검증한다.
- 검증: 직접 Domain/UseCase/adapter/Native deletion·reference·claim·journal suites, 실제 격리 저장소 reopen/readback 및 backup/restore 소비자.
- 완료: D1이 실제 runtime에서 성립하고 history/다른 참조/독립 asset/기존 export 보존, 재시작 뒤 삭제 상태와 검색 일치, 실패를 성공으로 보고하지 않는다.
- 중단: 참조·ownership·복구 모호성이 있으면 action은 계속 비활성. Unknown을 참조 0으로 취급하지 않는다.

### Phase 3 — 기존 Assets 사용자 흐름 연결

Status: Completed — task052 차단·취소, task053 미사용 삭제·restart, task054 실제 중단 UI 재시도·restart PASS / C1–6

- 목표/대상: React/Tauri 기존 Assets의 삭제 확인·진행·차단·재시도 표현에 검증된 runtime을 연결한다. 첨부 preview geometry 수정은 기존 근거를 승계하며 UI 재설계하지 않는다.
- 먼저 실패할 테스트: 참조 중 삭제 불가, stale 확인 차단, 실패 후 selection/context 보존, 성공 후 목록/검색/연결 표시 refresh, 중단 operation 재개 및 내부 ID/경로 비노출.
- 최소 구현: backend eligibility/result만 표현하고 성공 전에 selection을 지우지 않는다. UI가 직접 참조 수나 삭제 자격을 계산하지 않는다.
- 검증: 직접 desktop TS/Tauri suites. Shell 영향 시 Home/Search/Document/Graph/Canvas/Assets/Backup route 회귀, editor 영향 시 Markdown 무손실 roundtrip/fallback.
- 완료: 기존 Assets에서 D1 확인→삭제→차단/재시도→재시작이 실제 backend와 일치하고 unlink와 원본 삭제가 별도 action으로 유지된다.
- 중단: UI가 guard를 우회하거나 새 UI/API가 필요하면 이번 목표를 확장하지 않고 해당 행동을 보류한다.

### Phase 4 — 같은 Mac 앱·성능·문서 인수

Status: Completed — task055~077 기능/성능·latest package/app/restart·topology·exact 삭제 저장·문서/자원 감사 / C1–6

- 목표/대상: 최신 동일 source의 unsigned app/DMG와 격리 synthetic profile initial→공유 참조 차단/삭제→중단 복구→restart. `scripts/build_unsigned_macos_release.mjs`의 실제 옵션/receipt 계약을 먼저 확인한다.
- 먼저 실패할 테스트/최소 보완: packaged readback/restart 데이터 손실·성능 초과·문서 상태 불일치를 실제 실패로 기록하고 해당 경계만 수정한다.
- 검증: `cargo test --workspace --locked --offline`, `node --experimental-strip-types --test --test-concurrency=1 apps/desktop/tests/*.ts`; 작성/첨부/diff/restore/Graph/Canvas/Search/Inbox/backup/초기화/migration 및 기존 opt-in REST 영향 회귀. Package는 동일 source/app/DMG identity를 기록한다.
- 성능: current/history/search/link/attachment metadata·표준 current↔version/version↔version diff/restore preview p95≤300ms. Release/serial 조건·데이터 크기·warmup/sample·host 기록, current body/history 전체 scan 부재 확인. 기존 10k FTS/freshness/topology 별도 budget도 완화하지 않는다.
- 문서: 주요 5문서의 현재/부분/미실행/과거/유예 구분, 요구→test/receipt 대응, local links/source index, `git diff --check`.
- 완료: 최신 기능/성능/app restart terminal PASS가 source/artifact identity와 일치하고 문서 모순 0. 같은 Mac 자동 검증을 사람 GUI/clean-machine/최종 RC로 주장하지 않는다.
- 중단: artifact drift/hang/미해소 skip은 미확인 유지. AGENTS의 clean-machine 설치 인증은 이번 사용자 제한에 따라 별도 릴리스 gate 미실행으로 표시한다.

## 6. Risks and Decisions

- 승인된 추가 제어 기록 정책(2026-10-08 사용자 `권장안`): 기존 byte 상한이 없는 복구·작업 큐 제어 기록은 파일별1MiB(1,048,576bytes)를 적용한다. 적용 대상은 production 호출 inventory에서 확정하며 기존 더 엄격한 한도를 확대하지 않는다. Reader는 bounded read와 typed error를 사용하고 producer는 실제 encoded byte 길이를 publication 전에 검증한다. 상한 초과 입력은 기존 기록을 변경하지 않고 실패하며 truncation·false-empty·자동 삭제를 금지한다. 이미 존재하는 초과 기록도 보존하고 명시적 오류/복구 절차를 제공한다. 문서·첨부 원본, Home/Inbox의 기존64MiB 캐시 정책과 current pointer/identity의 기존4096byte 계약은 변경하지 않는다. Task034와 섞지 않고 후속 독립 task에서 직전/정확/초과·Unicode·producer/reader 일치·부분 실패·재시작/재시도와 기존bytes 보존을 실제 검증한다. 정책 승인은 구현 완료나 Phase1 통과를 뜻하지 않는다.
- 목표 흔들림 방지: REQ-04 수명주기와 직접 영향 회귀만 활성. REQ-15 이후 미래 기능·MCP·신규 API 자동 편입 금지.
- 오래된 owner/rollback 부활: payload 밖 live ownership과 exact operation 검증 승계. 새로운 generation으로 원본/metadata가 재등록되면 old cleanup/replay 권한을 인정하지 않는다.
- 숨은 writer/조회 repair: 실제 entry와 snapshot membership으로 판정한다. 공개 메서드/테스트 존재만으로 production 등록을 추정하지 않는다.
- 완료 기준 축소 방지: 집중 PASS·과거 package·빈 로그로 전체 성공을 선언하지 않는다. 알려진 303ms 실패는 해결 전까지 남긴다.
- 승인된 캐시 정책(2026-10-08 사용자 `권장안`): Home/Inbox 캐시 파일별 읽기 상한은64MiB(67,108,864bytes)다. 상한 이하는 기존 데이터를 손실 없이 읽고, 초과는 typed error와 명시적 복구 경로를 제공하며 truncation·false-empty·자동 원본 삭제를 금지한다. 문서·첨부 원본의 크기나 저장 문서 수를 제한하는 정책이 아니다. Phase1/A1의 후속 독립 task에서 상한 직전/정확한 상한/상한 초과와 실패 후 원본 보존·복구를 실제 테스트하며 기존300ms 기준을 유지한다. 정책 승인과 구현 완료를 구분하고 task026에는 섞지 않는다. D1 변경·실사용 데이터/타 컴퓨터 접근·신규 외부 서비스는 별도 사용자 승인 전 실행하지 않는다.

## 7. Definition of Done

| 인수 기준 | 합격 조건 / 실패 조건 | 실행·판정 위치 |
| --- | --- | --- |
| A1 저장 안전성 | 전체 writer 매핑 완료와 변경 후 전체 회귀 PASS; redirect/corrupt/limit/drift에서 권한 없는 write 또는 false-empty가 발생하면 FAIL | Phase 1, task001 inventory + 계약별 RED/GREEN + 최신 adapter/Native 전체 gate |
| A2 삭제·복구 | 참조0만 삭제, 공유 참조/expected drift는 no-write; 단계별 중단·재시작·같은 operation 재시도에서 중복·잘못된 성공 없음 | Phase 2, 실제 격리 저장소 readback + reference/journal/recovery suites |
| A3 기존 Assets | backend 확인→삭제/차단→재시도와 성공 후 refresh가 일치; 실패 시 selection 보존, unlink와 삭제 분리 | Phase 3, TS/Tauri 소비자 테스트와 같은 Mac 앱 흐름 |
| A4 통합·성능·문서 | 최신 동일 source/artifact의 기능·restart PASS, 기존 조건·budget 유지, 문서 상태 모순0; 과거 receipt/단독 PASS로 최신 실패를 대체하면 FAIL | Phase 4, 전체 Rust/TS·성능 측정·app receipt·문서 링크 검증 |

전체 writer 보호와 known failure 마감, 실제 삭제/recovery/Assets, D1, 최신 기능·성능·앱 restart 증거와 주요 문서 통일을 모두 충족해야 완료다. 과거 완료 경계는 승계하되 변경 source의 소비자는 다시 검증한다. 미실행 외부 인증 gate는 명시한다.

## 8. Next Actions

현재 계획의 필수 다음 작업은 없다. [task077](task077.md)에서 A1~A4 모든 승인된 요구의 증거·문서·자원 감사를 완료했다. [task076](task076.md)의 actual deletion retry/restart 저장 검증과 task077 final receipt-bound 공식5stage/topology를 구분한다. 미실행 외부 인증과 다음 제품 범위는 별도 승인 전 활성화하지 않으며, 재보관·자동 commit은 하지 않는다.

1. Task043의 actual publication/recovery와 직접78PASS/Native235PASS/p95297ms를 승계한다. Root→Doc join·Ready, by-id snapshot/path mapping/identity/pointer guard·durable sync 계약을 유지한다. Diagnostic은 인수 gate가 아니며 이전312/318ms 실패를 삭제하지 않는다.
2. Task044의 Graph/control/Root 실제 RED/GREEN·직접/library·Native242PASS/p95262ms를 승계하고 같은 계약을 다시 구현하지 않는다. Current catalog·selected FTS5·recovery discovery도 승계하며 Graph snapshot에 제어 기록1MiB 정책을 임의 적용하지 않는다. 고정 목록 밖 새 후보는 production 호출과 D1/A1 영향 증거가 없으면 추가하지 않는다.
3. Task045의 전체 port/usecase/adapter1649PASS와 동일 source Native242PASS/p95262ms·고정 매핑·분류된ignore를 승계한다. 현재 code가 변경되지 않았으므로 같은 A1 gate를 중복 실행하지 않는다. 이후 변경에는 직접 소비자와 필요한 회귀를 다시 검증한다.
4. Task046~049 D1/runtime·task050~054 기존 Assets·task074~076 최신 앱 인수를 승계한다. 현재 다음 단계는 task077 최종 감사이며 task051을 다시 활성화하지 않는다. 자동 commit·재보관·신규 범위 편입은 하지 않는다.

과거 full gate의307/335/732ms 및 profile333ms 실패와 보완 경과는 [task022](task022.md)에 보존한다. 이후 집중 PASS는 해당 source·계약의 근거이며 과거 실패 원인, host 안정성 또는 최신 전체 인증을 대신하지 않는다. 현재 우선순위는 위 목록만 따른다.
