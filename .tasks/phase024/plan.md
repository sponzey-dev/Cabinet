# 개인 로컬 첨부 수명주기 완결과 기능 회귀

Status: In Progress — Phase 1 실행 중, 개발 완료 아님

## 1. Goal and Scope

macOS 개인용 로컬 앱의 알려진 REQ-04 공백인 첨부 원본 영구 삭제를 끝까지 안전하게 연결한다. 첨부 연결·해제·복원·Canvas·검색·백업이 같은 데이터 수명주기를 따르게 하고, 기존 개인 로컬 기능의 영향 회귀와 주요 문서의 상태를 통일한다. 독립 기능을 묶어 무한 확장하지 않는 하나의 완결 목표다.

- 포함: 실제 mutation 참여 조립, current 참조와 revision/association 일치, 원본 삭제 runtime/Assets 연결, 중단·재시작 복구, 삭제 후 restore/backup 정책 및 REQ-02~14·기존 opt-in REQ-21 read/search 영향 회귀.
- 확정 D1: current Document와 current Canvas 참조가 모두 0일 때만 삭제한다. archived Canvas의 current 참조도 센다. history를 보존하고 삭제 bytes가 필요한 restore는 `BlockedMissingAssets`로 write 없이 거부한다. 이후 backup은 삭제 bytes를 제외하며 기존 backup/export는 변경하지 않는다.
- 제외: MCP, 신규 REST route/write API, AI/provider, shared/server/SaaS/협업, 새 import/export 형식, 타 플랫폼·다른 컴퓨터, UI 재설계, 실사용 데이터, 사람 GUI 인증, 서명/notarization/최종 RC 승인. 장기 플랫폼은 `deferred_future`다.

## 2. Current Plan Assessment

- 처리: 사용자의 보관방식·권장안 선택에 따른 Archive and create. 기존 활성 기록 7개를 `.tasks/phase023/`에 이동 보관했다. phase001~022와 소스/사용자 변경은 유지한다. 별도 복제·원격 백업이 아니다.
- 승계: phase022 task002~004에 삭제 command, OS claim, durable journal 근거가 있다. phase023 task001/002에는 complete current 참조 및 exact Search adapter의 focused/release 검증 기록(합계 97 PASS), task003에는 target-aware common guard와 실제 claim/journal 검증 기록(42 PASS)이 있다. 이번 계획 작성에서는 재실행하지 않았으며 새 phase 완료로 복제하지 않는다.
- 계획 수립 시 미확인: phase023/task004는 In Progress/Not run으로 보관됐다. 이후 task001~004에서 direct/revisioned 첨부 entry와 import execution의 참여·current 일관성을 focused 검증했다. 최신 native 4 suites 57/57, publisher/linker adapter 18/18 PASS다. startup recovery/current writers와 전체 participating writer 연결은 여전히 남아 있다.
- 구조적 공백: direct 변경 경로는 task002에서 canonical revision/Ready marker와 complete count 일치를 검증했다. legacy NoChange의 Unknown→Known 승격은 task002에서 append-only로 수정하고 restart count와 projection capacity preflight를 검증했다. reader 차단을 느슨하게 풀지 않고 writer의 metadata 일관성을 완성한다. 별도 Assets history adoption은 전체 bootstrap authority와 충돌 위험이 있어 제거하고 기존 app migration을 유지한다.
- 과거 package 근거는 phase020 당시 source/app/DMG identity에 한정된다. 현재 worktree나 새 삭제 flow의 인증이 아니다. 작은 참조 조회 fixture 및 in-memory Search 수치는 대규모 durable/runtime/package 성능을 증명하지 않는다.
- 가정: 기존 dirty worktree를 보존하며 구현 시 1~2개 밀접한 행동 단위 task로 나눈다. 제품 결정은 D1을 유지하고 비차단 구현 세부만 기존 구조에 맞춘다. 독립 기능 공백은 별도 후속 후보이며 자동 편입하지 않는다. 미해결 제품 decision gate와 확인된 정책 충돌은 없다.

## 3. Architecture and Boundaries

`AGENTS.md`를 기준으로 Domain은 삭제 자격·순수 상태 전이, UseCase는 expected version/operation identity/복구, Port는 complete 참조·claim·journal·storage/Search 계약을 소유한다. Local adapter는 durable I/O, composition root는 같은 app-root/workspace authority 주입, Tauri/React는 기존 action·확인·결과만 담당한다. 프레임워크/경로 타입은 공통 계층으로 새지 않는다.

Markdown source가 canonical이며 Milkdown은 presentation adapter, CodeMirror는 원문 modal이다. current document catalog와 exact revision/Ready attachment marker 및 Canvas current record가 참조 authority다. history·UI 목록·stale projection으로 현재 참조를 추정하지 않는다. 문서 삭제는 history/공유 원본을 지우지 않는다.

## 4. Cross-Cutting Rules

- C1 경계/설정/I/O: Layered/Clean, 명시적 DI, 소비 계층 가까운 port. 환경은 bootstrap에서 1회 검증해 불변 config로 전달한다. 숨은 설정 조회·새 수동 설정·로컬 실행의 외부 DB/검색 서버/Git CLI/Node 의존을 만들지 않는다. 최초 실행 자동 초기화와 지원 migration을 회귀한다.
- C2 TDD/Tidy: 실패 테스트→최소 구현→정리→회귀. 동작 없는 정리와 기능 변경을 분리한다. 기존 dirty 변경을 일괄 포맷·덮어쓰기·commit하지 않는다. 계획 수립은 구현·배포 승인이 아니다.
- C3 삭제/복구: claim 안에서 expected version/완전한 current 참조를 재검증한다. destructive write 전에 durable reservation을 저장한다. incomplete/stale/corrupt/limit/query/conflict는 fail-closed다. partial/ambiguous failure는 exact checkpoint `RecoveryRequired`, 같은 operation은 idempotent다. object/internal metadata/catalog/Search absence readback 및 reservation resolve 뒤에만 성공한다.
- C4 참여/일관성: import/attach/link/unlink/문서 current writer/restore, Canvas current writer, 실제 metadata/archive writer, Search worker/rebuild, backup 생성·적용과 삭제를 같은 authority에 연결한다. 대상 scope는 전체 old/new 참조이며 unknown을 empty로 대체하지 않는다. 독립 asset을 불필요하게 차단하지 않고 workspace snapshot/rebuild는 pending reservation을 차단한다. lease를 전체 효과·readback·handoff까지 유지하고 중첩 취득을 피한다. backup apply는 journal/claim authority를 덮어쓰지 않는다.
- C5 상태/오류/로그: 첨부·복원·삭제의 상태/guard/실패/종료를 명시하고 독립 테스트한다. restore는 expected current guard, 새 version append, current 전환, 파생 요청·durable readback 계약을 지킨다. Product/Field Debug/Development Log를 분리하고 원문·bytes·제목·경로·secret을 기록하지 않는다. UI에는 내부 ID/Git 용어를 노출하지 않는다.
- C6 검증/성능: fake·actual adapter/runtime·package 근거를 구분한다. synthetic 같은-Mac profile만 사용한다. current/history/검색/링크/첨부 metadata·표준 diff/restore preview의 p95 300ms 목표는 host/데이터/샘플/source를 기록한다. body/history 전체 scan을 조회 기본값으로 삼지 않는다. 대규모 complete 참조 조회가 목표를 넘으면 비동기 job 경계를 적용하고 그 완료·취소·복구를 검증한다. hang/timeout은 stage와 terminal status를 진단하며 성공으로 세지 않는다.
- C7 문서: PROJECT=요구/지원 상태, README=사용자 기능/실행, ROADMAP=장기 방향/유예, SCHEDULE=현재 우선순위, MVP_RELEASE=artifact evidence, plan=실행 범위. 변경 source/test의 의미 있는 `source.md`, 조건부 module header와 계약 가치가 있는 public declaration을 같은 task에서 동기화한다. path/link/누락/중복/실제 계약을 검증한다. 인덱스는 탐색 캐시이고 generated/vendor/build output은 제외한다.

## 5. Implementation Phases

### Phase 1 — 문서·첨부 참여와 current 일관성

Status: In Progress — direct/revisioned/import execution 검증 완료; startup recovery/current writer 조립 미완료

- 목표/계층: 보관된 task004의 실제 결과부터 확인하고 직접 Assets와 revisioned attachment/import/current 문서·restore 경로를 C4에 연결한다. runtime/adapter/port의 명시적 guard 전달로 중첩 claim을 피하고 canonical revision·association·Ready marker·파생 work를 같은 version에 맞춘다.
- TDD/검증: pending target/claim collision/corrupt journal no-write, 독립 asset 허용, asset 존재 확인과 연결 사이 삭제 경합, expected version conflict, operation replay와 restart 후 complete reader의 정확한 count를 검증한다. `document_assets_runtime_tests`, `document_attachment_mutation_runtime_tests`, `asset_import_operation_runtime_tests` 및 관련 adapter/usecase suites를 `cargo test -p <대상 package> --test <대상> --locked --offline`로 실행한다.
- 완료: 직접 link→restart→complete 참조 조회가 불일치 오류 없이 양수이고 unlink 후 다른 참조/원본은 보존된다. import·저장·restore가 reservation을 우회하지 않으며 누락 원본 restore는 no-write다. C1–7.
- 위험/중단: authority 간 불일치를 reader fallback으로 숨기지 않는다. 부분 보호만으로 삭제 action을 활성화하지 않는다.

### Phase 2 — 나머지 참여 writer와 실제 삭제·복구 runtime

Status: Not started; Phase 1에 의존

- 목표/계층: actual Canvas/metadata/Search/backup production entry를 대조해 C4를 완성하고, 선택된 실제 object store·catalog·FTS5와 삭제 command/journal을 조립한다. startup 및 명시적 동일-operation 재시도를 exact checkpoint에서 수렴시킨다. 존재하지 않는 metadata UI는 새로 만들지 않는다.
- TDD/검증: archived Canvas 참조, Search stale upsert/rebuild, backup snapshot/apply, metadata version drift, 별도 process 경합을 deterministic interleaving으로 검증한다. object/catalog/Search/journal 경계 중단·ambiguous commit·process 종료 후 restart를 actual synthetic 저장소에서 재현한다. 관련 Rust integration suites와 claim subprocess 계약을 `--locked --offline`로 실행한다.
- 완료: production 참여 목록에 보호되지 않은 경로가 없고 pending 삭제 중 새 참조/검색 재등장/불일치 backup이 없다. 동일 operation 재시도는 효과를 중복하지 않으며 완전 absence+resolve 뒤에만 성공한다. history·다른 asset·기존 export는 유지하고 미래 backup에는 삭제 bytes가 없다. C1–7.
- 위험/중단: incomplete 참여 목록, journal 손상·authority 교체·복구 불확실성은 fail-closed며 기능 완료로 승격하지 않는다.

### Phase 3 — 기존 Assets action과 같은-Mac 앱 기능 회귀

Status: Not started; Phase 2에 의존

- 목표/경계: 기존 Assets/Tauri에 별도 preview/command, 명시적 영구 삭제 확인, expected version/operation identity, 참조 차단·진행·복구 결과를 연결한다. 화면 재설계와 신규 API 없이 현재 로컬 앱 workflow를 검증한다.
- 검증: 영향 Rust/Tauri/TS suites 및 package smoke 계약을 실행한다. 최신 동일 source의 unsigned app/DMG를 같은-Mac synthetic profile에서 initial→삭제→restart로 실행해 current/history/asset/Search readback과 D1을 확인한다. 문서 작성/첨부/diff/restore/Graph/Canvas/Search/Inbox/backup/migration 및 기존 opt-in REST read/search를 회귀하고 C6 성능을 측정한다. source/app/DMG identity와 terminal status를 receipt로 묶는다.
- 완료: 참조 중 삭제 거부, 미사용 원본 삭제, stale no-write, 중단 후 복구, 삭제 원본 restore no-write와 미래 backup 제외가 actual 앱 경로에서 통과한다. 같은-Mac 자동 검증을 사람 GUI/clean-machine/최종 RC 승인으로 부르지 않는다. C1–7.
- 위험/중단: 잠긴 세션·hang·artifact drift는 미확인으로 기록하고 종료 원인을 좁힌다. MCP aggregate를 gate로 강제하지 않는다.

### Phase 4 — 주요 문서와 완료 감사

Status: Not started; 앞 단계 evidence에 의존

- 목표: 주요 5개 문서의 요구 상태·현재 우선순위·active/archive 링크·날짜/source/artifact·유예 용어를 실제 task/receipt와 최종 대조한다. 역사 수치와 신규 결과를 섞거나 상세 로그를 복제하지 않는다.
- 검증: `git diff --check`, 변경 source index path/link/누락/계약 검사 및 `plan_workspace.py validate`를 실행한다. REQ-04와 영향 요구의 인수 기준을 테스트/receipt에 대응시킨다.
- 완료: 부분 구현·최신 미확인·유예를 일관되게 구분하며 아래 완료 조건에 미검증 항목이 없다. 계획 완료와 개발 완료가 별도다. C7.

## 6. Risks and Decisions

| 위험 | 통제 |
| --- | --- |
| legacy association만 바뀌어 complete 참조 조회가 계속 차단 | writer의 revision/Ready marker 일치 및 restart count 검증 |
| outer import와 inner linker의 중첩 claim 또는 존재 확인 경합 | 명시적 guard 전달, effect 전체 lease와 expected version 재검증 |
| Canvas/Search/backup 등 숨은 entry 누락 | production entry 증거 목록, 경합·재시작 integration |
| query 상한/손상 또는 journal partial commit | complete-or-error, exact checkpoint CAS/reload, no false zero/success |
| 좁은 benchmark·과거 package를 최신 인증으로 오인 | fixture/host/identity 귀속, 대규모 runtime·새 package 별도 검증 |
| 독립 공백 발견으로 목표 확장 | 후속 후보로 기록하고 사용자 결정 없이 현재 phase에 넣지 않음 |

## 7. Definition of Done

- actual 참여 writer 전체가 같은 claim/reservation을 사용하며 canonical current/association/projection과 complete reader가 일치한다.
- current Document/archived 포함 Canvas 참조가 있으면 원본이 삭제되지 않는다. 삭제 성공은 exact durable absence와 reservation resolve로 검증된다.
- 모든 중단 단계의 동일-operation 복구가 수렴하고 history·공유 참조·다른 원본·기존 export를 보존한다. missing-asset restore no-write와 미래 backup 제외가 통과한다.
- 최신 source의 영향 기능/성능 및 같은-Mac synthetic packaged initial/restart 결과가 실제 근거로 대응한다. timeout/미실행/옛 receipt를 PASS로 세지 않는다.
- 주요 문서·source indexes의 경로/계약/상태가 일치하고 제외·유예 범위를 release gate로 만들지 않는다. plan은 12,000자·200줄 목표, 20,000자·300줄 절대 상한을 지킨다.

## 8. Next Actions

1. task005에서 startup import metadata cleanup의 공통 authority와 pending-target 보존을 연결한다. 실제 복구 시 authoritative 재조회/영향 scope를 검증하고, 남은 문서 current/restore writer와 startup projection 경로를 이어서 보호한다.
2. Phase 1을 1~2개 행동 단위로 task화한다. 첫 수직 인수 기준은 direct link/unlink→canonical revision→restart→complete count 일치다.
3. 참여 경로/복구가 완성된 뒤에만 삭제 action과 새 package 검증으로 진행한다. 새 task/상태/캐시는 실행 시 생성하고 과거 완료 상태를 복제하지 않는다.
