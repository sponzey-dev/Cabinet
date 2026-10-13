# 개인 로컬 첨부 수명주기 완결과 기능 회귀

Status: In Progress — Phase 1 실행 중, 개발 완료 아님

## 1. Goal and Scope

macOS 개인용 로컬 앱의 REQ-04 첨부 원본 영구 삭제를 안전한 실제 앱 기능으로 완결한다. 연결·해제·복원·Canvas·검색·백업의 데이터 수명주기를 통일하고 기존 로컬 기능의 영향 회귀를 검증한다. 독립 신규 기능은 편입하지 않는 하나의 완결 목표다.

- 포함: 미완료 startup recovery/current writer, 전체 변경 경로의 공통 authority 참여, canonical revision/association/projection 일치, 원본 삭제 runtime/기존 Assets action, 중단·재시작 복구, 삭제 후 restore/backup 정책, REQ-02~14 및 기존 opt-in REQ-21 read/search 영향 회귀, 주요 문서 통일.
- 확정 D1: current Document와 current Canvas 참조가 모두 0일 때만 원본을 삭제한다. archived Canvas의 current 참조도 센다. history를 보존하며 삭제 bytes가 필요한 restore는 `BlockedMissingAssets`로 어떤 write도 하지 않는다. 미래 backup은 삭제 bytes를 제외하고 기존 backup/export는 변경하지 않는다.
- 제외/유예: MCP, 신규 REST route/write API, AI/provider, shared/server/SaaS/협업, 신규 import/export 형식, UI 재설계, 타 플랫폼·다른 컴퓨터, 실사용 데이터, 사람 GUI 인증, 서명/notarization·최종 RC 승인. Windows/Linux/Web/iOS/Android는 `deferred_future`다.

## 2. Current Plan Assessment

- 처리: 사용자의 보관방식·권장안 선택을 재사용한 Archive and create. 활성 기록 8개를 `.tasks/phase024/`에 이동 보관했으며 phase001~023과 모든 소스/사용자 변경을 유지했다. 별도 복제본이나 원격 백업은 아니다.
- 승계 근거: phase021은 삭제 계약, phase022는 command/OS claim/durable journal, phase023은 complete current reference reader·exact Search·common guard의 focused 검증 기록이다. phase024/task001~004에는 direct/revisioned 첨부와 import execution 보호 및 current 일관성의 검증 기록이 있다. 마지막 기록된 native 4 suites 57/57, publisher/linker 18/18은 해당 시점 focused 근거이며 현 source 전체 인증이 아니다.
- 미완료 승계: phase024/task005의 startup reservation metadata 제거 RED를 승계했다. 활성 task001에서 per-operation claim/authoritative reload/complete reference reader와 보존/유예 계약을 확인했다. focused core recovery/guard 18/18, native 4 suites 60/60 PASS다. 공유 usecase package 전체 회귀 579/579 PASS(exit 0, ignored 0)이며 task001 완료이며 전체 Phase 완료는 아직 아니다. task002는 Native staged-only 취소도 같은 Root lease에 참여시켰고 native 4 suites 61/61을 통과했다. 원본/metadata/association 삭제가 아닌 명시적 empty asset scope다.
- 남은 핵심: 문서 current/restore 및 startup projection, legacy import의 canonical 일관성, Canvas/metadata/Search/backup 전체 참여, 삭제 runtime/Assets 제품 흐름과 최신 package/restart 근거. 보호되지 않은 경로가 남으면 삭제 action을 활성화하지 않는다.
- 과거 package: phase020 Task 020 receipt는 당시 source/app/DMG에만 귀속된다. 작은 참조 fixture와 in-memory Search benchmark는 대규모 durable/runtime/package 성능을 증명하지 않는다. 이번 계획 수립에서는 기능 테스트나 앱을 실행하지 않았다.
- 가정/결정: 기존 dirty worktree를 보존하고 실행 시 1~2개 밀접한 행동 단위 task로 분해한다. D1을 유지하며 비차단 구현 세부만 기존 패턴에 맞춘다. 독립 공백은 후속 후보로 기록한다. 확인된 정책 충돌·미해결 제품 decision gate는 없다.

## 3. Architecture and Boundaries

`AGENTS.md`가 개발 기준이다. Domain은 순수 삭제 자격/상태 전이, UseCase는 expected version·operation identity·복구, Port는 complete 참조·claim·journal·storage/Search 계약, Local adapter는 durable I/O, composition root는 같은 app-root/workspace authority 주입을 소유한다. Tauri/React는 기존 action과 확인/결과 표시만 담당하며 공통 계층에 프레임워크·파일 경로를 누출하지 않는다.

Markdown source가 canonical이다. Milkdown은 presentation adapter, CodeMirror는 명시적 원문 modal이다. current document catalog·exact revision/Ready attachment marker·Canvas current record가 참조 authority이며 history·UI 일부 목록·stale projection으로 현재 참조를 추정하지 않는다. 문서 current 삭제와 첨부 원본 삭제는 별도 유스케이스다.

## 4. Cross-Cutting Rules

- C1 경계/설정: Layered/Clean과 명시적 DI, 소비 계층 가까운 port를 유지한다. 외부 I/O는 adapter 뒤에 둔다. 환경은 bootstrap에서 1회 검증해 불변 config로 전달한다. 전역 singleton·숨은 설정 조회·실행 중 환경 변경을 금지한다. 기본 로컬 실행은 외부 DB/검색 서버/Git CLI/Node 설치·수동 설정 없이 자동 초기화하며 migration을 회귀한다.
- C2 TDD/Tidy: 실패 테스트→최소 구현→정리→영향 회귀. 정리와 동작 변경은 별도 작업/커밋으로 분리한다. 기존 사용자 변경을 일괄 포맷·덮어쓰기·commit하지 않는다. 계획 수립은 구현·배포 승인이 아니다.
- C3 삭제/복구: claim 안에서 expected version과 완전한 current 참조를 재검증하고 destructive write 전 durable reservation을 저장한다. incomplete/stale/corrupt/limit/query/conflict는 fail-closed다. ambiguous failure는 exact checkpoint `RecoveryRequired`, 동일 operation 재시도는 idempotent다. object/internal metadata/catalog/Search absence readback와 reservation resolve 뒤에만 성공한다.
- C4 참여/일관성: import/attach/link/unlink/문서 current/restore/startup recovery, Canvas current, 실제 metadata/archive, Search worker/rebuild, backup 생성·적용과 삭제의 production entry를 공통 authority에 연결한다. 전체 old/new scope를 검증하고 unknown을 empty로 바꾸지 않는다. 독립 asset은 허용하되 workspace snapshot/rebuild는 pending reservation을 차단한다. 효과/readback/handoff까지 lease를 유지하고 중첩 취득을 피한다. backup apply가 journal/claim authority를 덮어쓰지 않게 한다.
- C5 상태/로그/UX: 첨부·복원·삭제의 상태/이벤트/guard/실패/종료를 독립 테스트한다. restore는 preview expected current guard·새 version append·current 전환·파생 요청과 durable readback을 유지한다. Product/Field Debug/Development Log를 분리하고 원문/bytes/제목/경로/secret을 기록하지 않는다. 일반 UI에 내부 ID/Git 용어를 노출하지 않는다. root-owned 최근 문서와 마지막 문서 재개 계약을 보존한다.
- C6 검증/성능: fake·actual adapter/runtime·package 근거를 구분하고 같은-Mac synthetic profile만 사용한다. current/history/검색/링크/첨부 metadata·표준 diff/restore preview의 p95 300ms는 host·데이터·샘플·source를 기록한다. body/history 전체 scan을 기본 조회로 쓰지 않는다. 대규모 조회가 목표를 넘으면 비동기 job/pagination/cache 경계를 검증한다. hang/timeout은 stage와 terminal status를 진단하며 PASS로 세지 않는다.
- C7 문서: PROJECT=요구/지원 상태, README=사용자 기능/실행, ROADMAP=장기 방향/유예, SCHEDULE=현재 우선순위, MVP_RELEASE=artifact evidence, plan=활성 실행 범위다. 의미 있는 변경 source/test의 `source.md`, 조건부 module header·계약 가치가 있는 public declaration을 같은 작업에서 동기화한다. path/link/누락/중복/실제 계약을 검사하며 generated/vendor/build output은 제외한다. 인덱스는 탐색 캐시다.

## 5. Implementation Phases

### Phase 1 — startup 복구와 문서 current 계약 완결

Status: In Progress — startup cleanup/공유 package 회귀 통과, 남은 participating writer 보호 중

- 목표/계층: phase024/task005의 실제 결과를 재확인하고 startup import cleanup, 남은 문서 current/restore/startup projection 및 legacy import를 C4에 연결한다. borrowed guard로 중첩 claim을 피하고 canonical revision·association·Ready marker·파생 work를 같은 version에 맞춘다.
- TDD/검증: pending target·claim conflict·corrupt journal no-write, authoritative reload, known Document/archived Canvas metadata 보존, unknown 참조 유예, 예약 해제 후 같은 intent 재개, 전체 old/new scope·독립 asset 허용·expected version conflict·동일 operation replay·restart count를 검증한다. `recover_asset_imports_tests`, `workspace_asset_mutation_guard_tests`, `asset_import_operation_runtime_tests`, `document_assets_runtime_tests`, `document_attachment_mutation_runtime_tests`와 관련 current/restore/migration suite를 `cargo test -p <package> --test <suite> --locked --offline`로 실행한다. 공통 계약 변경 시 영향 package 전체를 회귀한다.
- 완료: production 문서/첨부 entry가 reservation을 우회하지 않고 restart 후 complete reader가 정확한 count를 반환한다. stale/누락 원본 restore는 no-write, shared unlink는 원본/타 참조를 보존한다. startup 유예는 intent/metadata를 보존하고 앱의 복구 진입을 막지 않는다. C1–7.
- 위험/중단: reader fallback으로 불일치를 숨기지 않는다. 보관된 RED나 미확정 테스트를 PASS로 승격하지 않는다.

### Phase 2 — 전체 writer 참여와 실제 삭제·복구 runtime

Status: Not started; Phase 1에 의존

- 목표/계층: actual Canvas/metadata/Search/backup entry를 대조해 C4 참여 목록을 완성하고 selected object store/catalog/FTS5와 삭제 command/journal을 조립한다. startup 및 명시적 동일-operation 재시도를 exact checkpoint에서 수렴시킨다. 없는 metadata UI를 새로 만들지 않는다.
- TDD/검증: archived Canvas, metadata version drift, stale Search upsert/rebuild, backup snapshot/apply, 별도 process 경합과 object/catalog/Search/journal 단계별 중단·ambiguous commit·restart를 deterministic interleaving 및 actual synthetic 저장소로 검증한다. 관련 Rust integration/claim subprocess suite를 `--locked --offline`로 실행한다.
- 완료: 보호되지 않은 production 경로가 없고 pending 삭제 중 새 참조/검색 재등장/불일치 backup이 없다. 효과 비중복·완전 absence·reservation resolve가 검증된다. history/타 asset/기존 export를 보존하고 미래 backup은 삭제 bytes를 제외한다. C1–7.
- 위험/중단: 참여 누락·authority 교체·손상·복구 불확실성은 fail-closed이며 기능 완료로 보고하지 않는다.

### Phase 3 — Assets 제품 흐름과 같은-Mac 기능 회귀

Status: Not started; Phase 2에 의존

- 목표/경계: 기존 Assets/Tauri에 별도 preview/command, 영구 삭제 확인, expected version/operation identity와 참조 차단·진행·복구 결과를 연결한다. 화면 재설계·신규 API 없이 로컬 workflow를 완결한다.
- 검증: 영향 Rust/Tauri/TS 및 package smoke 계약을 실행한다. 최신 동일 source의 unsigned app/DMG를 같은-Mac synthetic profile에서 initial→삭제→restart로 실행하고 durable current/history/asset/Search readback과 D1을 확인한다. 작성/첨부/diff/restore/Graph/Canvas/Search/Inbox/backup/최초 실행/migration 및 기존 opt-in REST read/search를 회귀한다. C6 성능과 source/app/DMG identity·terminal status를 receipt로 연결한다. shell 변경 시 전체 route 회귀, editor 변경 시 Markdown 무손실 roundtrip/fallback을 검증한다.
- 완료: 참조 중 삭제 거부·미사용 원본 삭제·stale no-write·중단 복구·missing-asset restore no-write·미래 backup 제외가 actual 앱 경로에서 통과한다. 같은-Mac 자동 검증을 사람 GUI/clean-machine/최종 RC 승인으로 부르지 않는다. C1–7.
- 위험/중단: 잠긴 세션·hang·artifact drift는 미확인으로 기록하고 원인을 진단한다. MCP aggregate를 필수 gate로 만들지 않는다.

### Phase 4 — 문서와 전체 완료 감사

Status: Not started; 앞 단계 evidence에 의존

- 목표: 주요 5개 문서의 요구 상태·우선순위·archive 링크·날짜/source/artifact·유예 용어를 최종 task/receipt와 대조한다. 역사 수치와 신규 결과를 혼합하거나 상세 로그를 중복하지 않는다.
- 검증: REQ-04 및 영향 요구의 인수 기준을 test/receipt에 대응시키고 `git diff --check`, 변경 source index path/link/누락/계약 검사, `plan_workspace.py validate`를 실행한다.
- 완료: 부분 구현·최신 미확인·유예가 일관되며 아래 완료 조건에 미검증 항목이 없다. 계획 작성 완료와 개발 완료를 구분한다. C7.

## 6. Risks and Decisions

| 위험 | 통제 |
| --- | --- |
| startup cleanup이 예약 metadata를 제거 | actual claim·authoritative reload·complete 참조·유예/재개 검증 |
| legacy/current association과 canonical revision 불일치 | writer 완결·Ready marker·restart count, reader 차단 유지 |
| nested lease·asset 존재 확인 후 삭제 경합 | 명시적 borrowed guard, 전체 효과 구간 lease와 version 재검증 |
| Canvas/Search/backup 등 숨은 writer 누락 | production 참여 목록과 경합/중단/restart 증거 |
| query 상한/손상/partial journal commit | complete-or-error·exact CAS/reload, false zero/success 금지 |
| 과거 package/작은 benchmark를 최신 인증으로 오인 | fixture/host/identity 귀속과 새 durable/package 검증 |
| 개발 중 독립 공백 발견으로 목표 확대 | 후속 후보 기록, 사용자 결정 없이 편입하지 않음 |

## 7. Definition of Done

- 전체 actual 참여 writer가 같은 authority/claim/reservation을 사용하고 canonical current/association/projection과 complete reader가 일치한다.
- current Document 또는 archived 포함 Canvas가 참조하면 원본이 삭제되지 않는다. 성공은 exact durable absence와 reservation resolve로 확인한다.
- 동일-operation 복구가 모든 중단 단계에서 수렴하며 history/공유 참조/타 원본/기존 export를 보존한다. missing-asset restore no-write와 미래 backup 제외가 통과한다.
- 최신 source의 영향 기능/성능 및 같은-Mac packaged initial/restart 결과가 근거로 연결된다. timeout/미실행/옛 receipt는 PASS가 아니다.
- 주요 문서/source indexes의 경로·계약·상태가 일치하고 제외/유예를 gate에 넣지 않는다. plan은 목표 12,000자·200줄, 절대 20,000자·300줄 이내다.

## 8. Next Actions

1. task001 startup cleanup(core18/native60/usecase579)과 task002 Native cancel common lease(native61)를 완료했다. 다음 task003에서 restore startup의 claim·reservation 참여와 no-write 유예를 검증하고 남은 current/restore/legacy import로 이어간다.
2. 남은 current/restore/startup projection·legacy import를 1~2개 행동 단위 task로 실행하고 participating writer 증거 목록을 유지한다. 새 task/state/context는 실행 시 생성하며 과거 완료 cache를 복제하지 않는다.
3. Phase 1·2 완료 뒤에만 삭제 action과 최신 app/DMG 회귀로 진행한다. 독립 후속 기능과 최종 RC는 별도 계획으로 남긴다.
