# 개인 로컬 첨부 수명주기와 원본 삭제 완결
Status: In Progress — Phase 1 실행 중, 개발 완료 아님
작성 기준: 2026-10-06 / macOS 개인 로컬 / Archive and create

## 1. Goal and Scope

REQ-04 첨부 원본 영구 삭제를 안전한 실제 macOS 앱 기능으로 완결하고, 연결·해제·복원·Canvas·검색·백업 사이의 데이터 수명주기를 통일한다. 기존 기능 전체를 다시 만드는 계획이 아니라, 하나의 미완료 기능을 데이터 보호부터 앱 검증까지 끝내는 수직 목표다.

- 포함: 남은 문서/current/restore/startup/legacy import 보호, 전체 관련 writer의 공통 authority 참여, canonical revision·association·projection 일치, 실제 삭제 runtime·기존 Assets action, 중단/재시작 복구, 영향 기능 회귀와 주요 문서 통일.
- 유지 D1: current Document와 current Canvas 참조가 모두 0일 때만 원본을 삭제한다. archived Canvas current 참조도 센다. history와 기존 backup/export는 보존한다. 삭제 bytes가 필요한 restore는 `BlockedMissingAssets`로 no-write, 미래 backup은 삭제 bytes를 제외한다.
- 제외: MCP, 신규 REST/write API, AI/provider, shared/server/SaaS/협업, 신규 import/export 형식, UI 재설계, 다른 컴퓨터·타 플랫폼, 실사용 데이터, 사람 GUI 인증, signing/notarization·최종 RC 승인. Windows/Linux/Web/iOS/Android는 `deferred_future`다. 기존 opt-in REST read/search는 영향 회귀만 수행한다.

## 2. Current Plan Assessment

- 처리: 사용자의 보관방식·권장안 선택으로 Archive and create를 확정했다. 기존 활성 plan/context/state/task001~003의 6개 파일을 `.tasks/phase025/`에 이동 보관했다. phase001~024와 소스/사용자 변경은 유지했다. 별도 복제본·원격 백업이 아니다.
- 구축 근거: phase020의 로컬 핵심 기능/package, phase021 삭제 정책, phase022 command/OS claim/durable journal, phase023 complete current reference reader·exact Search·common guard, phase024 direct/revisioned 첨부·import execution 보호를 승계한다. 소스가 존재하거나 과거 테스트가 통과했다는 이유로 현재 제품 완료를 선언하지 않는다.
- 기록된 완료: phase025/task001 startup import recovery는 focused core18/native60 및 usecase package579 PASS, task002 staged-only Native cancel은 native61 PASS다. 각각 당시 변경 범위의 근거이며 현 source 전체·최신 app/DMG 인증은 아니다.
- 승계 정리: phase025/task003의 restore startup 부분 구현을 활성 task001에서 재검증·보완했다. Root→Doc lease/reload·전체 old/new scope·required bytes·Native handoff, busy/reserved/unknown 유예와 삭제 current 재노출 차단이 검증됐다. 집중21/Native29 및 adapter package467 PASS(exit0, failed0, ignored1은 부모가 실행하는 subprocess helper)로 task001 완료다. 보관 기록을 고쳐 완료 cache로 복제하거나 최신 package 인증으로 승격하지 않는다.
- 일반 restore는 task002의 Root→Doc·complete old/new scope·borrowed origin과 usecase579/adapter470/Native30 검증으로 닫았다. task003 current create/update는 common authority·Known Ready/readback·obsolete replay를 adapter479/Native45와 release serial capture p95300ms 검증으로 닫았다. task004 capture outer authority와 receipt 없는 commit failure 복구는 shared1,407 PASS/failed0/ignored1(exit0, warnings0)로 닫았다. task005 current delete는 Native70/adapter481 검증으로 닫았다. task006~007 legacy scope/canonical bridge·조회·handoff를 Native98/adapter491로 닫았다. 남은 핵심은 constructor/시작 migration, Canvas/metadata/Search/backup 참여, 삭제 runtime/Assets와 최신 source package/restart다. 보호되지 않은 production entry가 하나라도 남으면 삭제 action을 활성화하지 않는다.
- 문서 판단: 기존 문서의 “활성 task001/002”는 보관 후 phase025 경로로 정정한다. historical test count와 package receipt는 원래 identity에 귀속한다. 최신 미확인·부분 구현·유예를 완료와 구분한다.
- 확정/가정: D1과 개인 로컬 범위를 유지한다. 실행 task는 1~2개 밀접한 행동 단위로 분해하며 작은 가역적 구현 세부만 기존 패턴을 따른다. 독립 공백은 후속 후보로 기록한다. 확인된 제품 정책 충돌·미해결 decision gate는 없다. 이번 작업은 계획/문서만 변경하며 구현·테스트 실행 승인이 아니다.

## 3. Architecture and Boundaries

`AGENTS.md`를 기준으로 Domain은 순수 삭제 자격/상태 전이, UseCase는 expected version·operation identity·복구, Port는 complete 참조·claim·journal·storage/Search, local adapter는 durable I/O를 소유한다. Composition root가 같은 app-root/workspace authority를 주입한다. Tauri/React는 기존 action과 확인·결과만 표시한다.

Markdown source는 canonical, Milkdown은 presentation adapter, CodeMirror는 명시적 원문 modal이다. current catalog·exact version/revision·Ready attachment marker·Canvas current record가 참조 authority다. history, stale projection, UI page 일부나 남은 pointer로 현재 참조를 추정하지 않는다. 문서 current 삭제·첨부 연결 해제·asset 원본 삭제는 별도 유스케이스다. 공통 계층에 macOS/UI/파일시스템 타입을 누출하지 않는다.

Local workspace claim은 shared store gate→workspace exclusive→Doc 순서다. Whole-store migration은 exclusive store/journal gate로 미발견 workspace writer까지 제외하고 complete reservations를 검증한다. 검증된 warm bootstrap은 읽기 전용이며 새 mutation 또는 zero-ref 인증이 아니다.

## 4. Cross-Cutting Rules

- C1 경계/설정: Layered/Clean과 명시적 DI를 유지하고 외부 I/O는 port/adapter 뒤에 둔다. 환경은 bootstrap에서 1회 읽어 검증한 불변 config로 전달한다. singleton·숨은 설정 조회·실행 중 환경 변경을 금지한다. 기본 로컬 실행은 외부 DB/검색 서버/Git CLI/Node 설치·수동 설정 없이 초기화되고 migration을 검증한다.
- C2 TDD/Tidy: 실패 테스트→최소 구현→정리→영향 회귀. 정리와 동작 변경은 별도 작업/커밋으로 분리한다. dirty worktree와 기존 사용자 변경을 보존하며 일괄 포맷·덮어쓰기·자동 commit하지 않는다.
- C3 삭제/복구: exclusive claim 안에서 expected version과 complete current 참조를 재검증하고 destructive write 전에 durable reservation을 기록한다. incomplete/stale/corrupt/limit/conflict는 fail-closed다. ambiguous failure는 exact checkpoint `RecoveryRequired`, 같은 operation은 idempotent다. object/metadata/catalog/Search absence readback와 reservation resolve 뒤에만 성공한다.
- C4 참여/일관성: import/attach/link/unlink/current/restore/startup recovery, Canvas current, 실제 metadata/archive, Search worker/rebuild, backup 생성·적용이 같은 authority에 참여한다. 전체 old/new asset scope를 검증하고 unknown을 empty로 치환하지 않는다. 효과/readback/파생 handoff까지 lease를 유지하며 nested claim을 피한다. 독립 asset은 허용하되 workspace snapshot/rebuild는 pending reservation을 차단한다. backup apply가 authority/journal을 덮어쓰지 못하게 한다.
- C5 상태/로그/UX: 첨부·복원·삭제의 상태/이벤트/guard/실패/종료를 명시하고 독립 테스트한다. restore는 preview expected version, 새 version append, 이전 current 보존, durable readback와 파생 일치를 유지한다. Product/Field Debug/Development Log를 분리하고 원문/bytes/제목/경로/secret을 기록하지 않는다. Field Debug는 명시적 범위·만료·승인, Development는 production 기본 비활성이다. 내부 ID/Git 비노출, root-owned 최근 문서와 마지막 문서 재개를 보존한다.
- C6 검증/성능: fake·actual adapter/runtime·package evidence를 구분한다. 같은-Mac synthetic profile만 사용하고 final exit·fixture·host·source/artifact identity를 기록한다. current/history/검색/링크/첨부 metadata와 표준 diff/restore preview의 p95 300ms를 데이터 크기·warmup·sample과 함께 측정한다. body/history 전체 scan을 기본 조회로 쓰지 않는다. hang/timeout은 원인·실제 종료를 진단하며 PASS로 세지 않는다.
- C7 문서: PROJECT=요구/지원 상태, README=사용자 기능/실행, ROADMAP=장기 방향/유예, SCHEDULE=현재 우선순위, MVP_RELEASE=artifact evidence, plan=활성 실행 범위다. 변경 source/test의 의미 있는 `source.md`, 조건부 module header·계약 가치가 있는 declaration을 같은 작업에서 동기화한다. path/link/중복/누락/실제 계약을 검사한다. generated/vendor/build output은 제외하고 인덱스는 탐색 캐시로만 사용한다.

## 5. Implementation Phases

### Phase 1 — 복구 진행 작업 정리와 문서 writer 완결
Status: In Progress — task001~007의 startup/restore/current/capture/delete/legacy 경계 완료; constructor/시작 migration 등 Phase 미완료
- task004 capture는 Root→Doc·private draft·receiptless retry/receipt-bearing no-recommit을 shared1,407 PASS/failed0/ignored1(exit0, warnings0)와 release serial p95300ms로 검증했다.
- task005 current delete는 exact-origin scope·durable current/pointer absence·retry를 Native70/adapter481 PASS로 검증했다. history와 공유 asset은 보존한다.
- task006 legacy scope/readback은 Native77/adapter488 PASS로 검증했다. task007 canonical compatibility publication·조회·same-request repair·Rename handoff·deleted identity no-write는 Native98/adapter491 PASS/failed0/exit0/warnings0로 완료했다. Adapter ignored1은 부모 subprocess helper다. 다음 task008은 constructor/시작 migration 참여다.
- 목표/계층: phase025/task003의 실제 source와 terminal 결과를 재조정한 뒤 normal current/restore/startup projection·legacy import를 C4에 연결한다. Root→Doc 순서와 borrowed guard, canonical revision·association·Ready marker·파생 handoff를 같은 version에 맞춘다.
- TDD/검증: busy/reserved/corrupt/incomplete와 missing bytes no-write, authoritative reload, legacy preimage, 전체 old/new scope·독립 asset, newer-current no rollback·동일 operation replay·restart count를 검증한다. `local_restore_projection_recovery_runtime_tests`, `local_restore_document_revision_runtime_tests` 및 관련 authoring/mutation/import/attachment/migration suites를 `cargo test -p <package> --test <suite> --locked --offline`로 실행한다. shared contract 변경은 영향 package 전체를 회귀한다.
- 완료: production 문서/첨부 entry가 예약을 우회하지 않고 complete reader와 current 참조가 일치한다. 삭제 current를 pointer로 재노출하지 않으며 startup 유예는 intent/metadata를 보존해 앱 진입과 재시도를 허용한다. 누락 원본 restore는 no-write, shared unlink는 타 참조/원본 보존이다. C1–7.
- 중단: 기록이 낡았거나 최종 종료가 없으면 미확인으로 유지한다. reader fallback으로 불일치를 숨기지 않는다.

### Phase 2 — 전체 writer와 실제 원본 삭제 runtime
Status: Not started — Phase 1에 의존
- 목표/계층: actual Canvas/metadata/Search/backup production entry의 참여 목록을 완성하고 selected object store/catalog/FTS5와 삭제 command/journal을 조립한다. startup·명시적 동일-operation 재시도를 exact checkpoint에서 수렴시킨다.
- TDD/검증: archived Canvas, metadata version drift, stale Search upsert/rebuild, backup snapshot/apply, 별도 process 경합, 단계별 중단·ambiguous commit·restart를 deterministic interleaving 및 actual synthetic 저장소로 검증한다. 관련 Rust integration/claim subprocess suites를 `--locked --offline`로 실행한다.
- 완료: 보호되지 않은 production 경로가 없고 pending 삭제 중 새 참조/검색 재등장/불일치 backup이 없다. 효과 비중복·durable absence·reservation resolve를 확인하고 history/타 asset/기존 export를 보존하며 미래 backup은 삭제 bytes를 제외한다. C1–7.
- 중단: 참여 누락·authority 교체·불완전 조회·복구 불확실성은 fail-closed다. 없는 metadata UI를 신설하지 않는다.

### Phase 3 — 기존 Assets action과 같은-Mac 앱 검증
Status: Not started — Phase 2에 의존
- 목표/경계: 기존 Tauri/Assets에 preview/command, 영구 삭제 확인, expected version/operation identity, 참조 차단·진행·복구 결과를 연결한다. UI 재설계·신규 API 없이 실제 로컬 workflow를 완결한다.
- 검증: 영향 Rust/Tauri/TS 및 package smoke 계약을 실행한다. 최신 동일 source unsigned app/DMG의 initial→삭제→restart에서 durable current/history/asset/Search readback와 D1을 확인한다. 작성/첨부/diff/restore/Graph/Canvas/Search/Inbox/backup/최초 실행/migration·기존 opt-in REST read/search를 회귀한다. C6 성능 및 source/app/DMG identity를 receipt로 연결한다. shell 변경은 전체 route 회귀, editor 변경은 Markdown 무손실 roundtrip/fallback을 포함한다.
- 완료: 참조 중 거부·미사용 원본 삭제·stale no-write·중단 복구·missing-asset restore no-write·미래 backup 제외가 actual 앱 경로에서 통과한다. 같은-Mac 자동 검증을 사람 GUI/clean-machine/최종 RC 승인이라고 부르지 않는다. C1–7.
- 중단: locked session/hang/artifact drift는 미확인으로 기록하고 진단한다. MCP를 aggregate 필수 gate에 넣지 않는다.

### Phase 4 — 주요 문서 통일과 완료 감사
Status: Not started — 앞 단계 evidence에 의존
- 목표: 주요 5개 문서의 요구 상태·우선순위·archive 링크·source/artifact·유예 용어를 최종 task/receipt와 대조한다. historical 수치와 신규 결과를 혼합하지 않는다.
- 검증: REQ-04 및 영향 요구의 인수 기준→test/receipt 추적, `git diff --check`, 변경 source index path/link/누락/계약 검사, `plan_workspace.py validate`를 수행한다.
- 완료: 부분 구현·최신 미확인·유예가 일관되고 Definition of Done에 미검증 항목이 없다. 계획 작성 완료와 개발 완료를 구분한다. C7.

## 6. Risks and Decisions

| 위험 | 통제 |
| --- | --- |
| 진행 source와 오래된 task 기록 불일치 | 첫 task에서 실제 종료·현재 source·문서 계약 재조정; 완료 cache 복제 금지 |
| startup cleanup/restore가 예약 우회 또는 삭제 문서 재노출 | exact reload·current authority·required bytes preflight·no-write 유예 |
| legacy/association/canonical 불일치 | full old/new scope·Ready marker·restart count; false-empty 금지 |
| nested lease·존재 확인 이후 경합 | borrowed guard·Root→Doc·효과와 handoff 전체 lease |
| Canvas/Search/backup의 숨은 writer | production 참여 목록·경합/중단/restart 증거 |
| query 한계/손상/partial durable commit | complete-or-error·exact CAS/readback·checkpoint 복구 |
| 과거 package/작은 benchmark를 최신 인증으로 오인 | source/host/artifact 귀속·새 durable/package 검증 |
| 개발 중 목표 확대 | 독립 공백은 후속 후보, 사용자 결정 없이 편입하지 않음 |

D1과 AGENTS의 데이터 보호 정책 사이에 확인된 충돌은 없다. 필수 제품 결정이 새로 발견되면 해당 행동만 decision gate에서 멈추고 근거·대안을 제시한다.

## 7. Definition of Done

- 모든 actual 참여 writer가 같은 authority/claim/reservation을 사용하고 canonical current·association·projection·complete reader가 일치한다.
- current Document 또는 archived 포함 Canvas가 참조하면 원본을 삭제하지 않는다. 성공은 exact durable absence와 reservation resolve로 확인한다.
- 모든 삭제 중단 단계의 동일-operation 복구가 수렴하고 history/공유 참조/타 원본/기존 export를 보존한다. missing-asset restore no-write와 미래 backup 제외가 통과한다.
- 최신 source의 영향 기능/성능과 같은-Mac packaged initial/restart가 identity 연결 근거를 가진다. 미실행/timeout/옛 receipt는 PASS가 아니다.
- 주요 문서·source indexes의 경로/계약/상태가 일치하고 제외/유예를 필수 gate로 넣지 않는다. plan은 목표 12,000자·200줄, 절대 20,000자·300줄 이내다.

## 8. Next Actions

1. task001~007의 scoped writer 검증을 닫았다. task008에서 authoring/projection constructor의 revision migration과 main의 store migration을 공통 authority에 연결한다. 보관 작업을 불필요하게 다시 구현하지 않는다.
2. 남은 current/restore/legacy import를 1~2개 행동 단위로 실행하고 production writer 참여 증거 목록을 유지한다. 새 task/state/context는 실행 시 만들며 과거 cache를 복제하지 않는다.
3. Phase 1·2 완료 뒤에만 삭제 action과 최신 app/DMG 회귀를 수행한다. 독립 후속 기능과 최종 RC는 별도 계획이다.
