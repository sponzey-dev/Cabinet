# 개인 로컬 기능 완결 및 문서 기준 통일 계획
Status: Planned

## 1. Goal and Scope

macOS 개인용 로컬 앱의 현재 핵심 기능을 실제 source/test 근거에 맞춰 정리하고, 확인된 첨부 원본 영구 삭제 공백을 안전하게 닫는다. 사용자가 기능 상태와 데이터 영향을 오해하지 않도록 주요 문서의 역할·상태·근거를 통일한다.

- 기능 범위: 기존 REQ-02~14 핵심 개인 로컬 흐름의 회귀 확인, REQ-04 current asset 원본 영구 삭제의 end-to-end 구현, 기존 opt-in REQ-21 read/search 회귀 확인. 기존 Assets 진입점에 필요한 최소 command 연결만 포함하며 UI 재설계는 하지 않는다.
- 승인 정책 D1: current Document/Canvas 참조가 0일 때만 원본 삭제 허용. 역사 version은 보존하고 삭제 bytes가 필요한 restore는 `BlockedMissingAssets`로 write 없이 막는다. 이후 backup은 삭제 bytes를 제외하고 기존 backup/export는 변경하지 않는다.
- 성공 결과: 최신 source에서 핵심 기능의 지원/검증 상태를 구분할 수 있고, 참조·경합·부분 실패·재시작에도 첨부 삭제가 fail-closed/idempotent하며, PROJECT/README/ROADMAP/SCHEDULE/MVP_RELEASE가 같은 사실을 서로 다른 역할로 설명한다.
- 제외: MCP, 신규 REST route/write API, AI/provider, 새 import/export 형식, 협업·서버·SaaS, 타 플랫폼/다른 컴퓨터, UI 재설계·사람 GUI 인증, 서명·notarization·최종 RC 승인.

## 2. Current Plan Assessment

- 처리: 사용자의 권장안 승인에 따라 Archive and create. 활성 `.tasks` 기록 13개를 `.tasks/phase021/`에 이동 보관했고 기존 phase 폴더는 유지했다. archive의 이동은 복제 백업이 아니다.
- 새 범위는 개인 로컬 기능의 근거 정리와 알려진 REQ-04 삭제 공백이다. 과거 기능 완료 표식이나 receipt를 새 기능의 증거로 승계하지 않는다.
- 확인된 문서 충돌: 보관된 `phase021/state.md`는 task010/Phase 2 진행, `phase021/plan.md`는 계약 gate 완료를 나타냈지만 README/PROJECT/ROADMAP/SCHEDULE는 일부 “미착수”로 서술했다. 활성 task001에서 주요 문서의 상태/범위를 정정하고 현재 UseCase 계약 11 suites 48/48을 확인했다. `MVP_RELEASE.md`의 마지막 artifact 기록은 2026-10-02 source에 한정하며 이후 source/package 인증을 대체하지 않는다.
- 기존 코드·테스트 변경이 다수 있는 dirty worktree를 보존한다. 계획 수립 과정에서는 기존 `.tasks` 이외의 파일을 수정하지 않았으며 구현 상태를 새로 통과했다고 주장하지 않는다.
- 요청된 판단: 기능 범위는 사용자가 정한 개인 로컬 앱으로 한정한다. Phase 1에서 REQ-02~14 및 기존 REQ-21의 source/test/evidence를 분류하되, 첨부 삭제와 무관한 새로운 기능 요구가 발견되면 자동 편입하지 않고 별도 결정 대상으로 남긴다.

## 3. Architecture and Boundaries

Domain은 삭제 자격·수명주기 규칙만 소유한다. UseCase는 expected version, 현재 Document/Canvas 참조, operation identity와 실패/복구를 조정하고 Port로 요청한다. Local adapter는 journal, object/catalog, Search projection, workspace mutation claim을 구현한다. Tauri/React는 기존 Assets entry와 안전한 결과 표현만 연결한다. 공통 계층에 macOS, UI, 파일 경로와 구현체 타입을 넣지 않는다.

## 4. Cross-Cutting Rules

- **C1 경계/설정/I/O:** Layered/Clean Architecture와 명시적 DI를 유지한다. 외부 I/O는 adapter에서만 한다. 새 환경 설정은 만들지 않으며 불가피하면 bootstrap에서 1회 검증·주입한다.
- **C2 TDD/Tidy:** 실패 테스트→최소 구현→정리→회귀 순으로 진행한다. 동작 없는 구조 정리는 기능 변경과 분리한다.
- **C3 삭제/복구:** stale version·현재 참조 있음·불완전 조회·claim 충돌은 destructive write 없이 거부한다. 첫 destructive write 전 durable reservation, resolve까지 새 참조와 불일치 backup 차단, exact-stage `RecoveryRequired`, 같은 operation 재시도, 최종 durable readback을 요구한다. Attach/import/link/unlink/restore, Canvas current mutation, Search projection worker/rebuild, backup과 삭제는 같은 workspace mutation 경계로 직렬화한다.
- **C4 데이터/로그:** history·다른 asset·기존 export를 보존한다. Product/Field Debug/Development Log를 구분하고 일반 UI/log에 본문, bytes, 원본 경로, 내부 ID를 노출하지 않는다.
- **C5 검증:** 변경한 기능은 해당 계층의 단위·계약·통합 테스트와 필요한 재시작 readback을 실행한다. 조회 성능 경로를 바꾸면 AGENTS의 p95 300ms 조건과 측정 데이터·host·sample을 기록한다.
- **C6 문서:** PROJECT는 요구/지원 상태, README는 사용자 기능·실행, ROADMAP은 장기 방향·유예, SCHEDULE는 현재 우선순위/활성 계획 요약, MVP_RELEASE는 artifact별 검증 증거를 소유한다. `.tasks/plan.md`는 실행 범위만 소유한다. 영향 source/test 경계의 `source.md`와 public 계약 문서를 같은 단계에서 갱신한다.
- **C7 범위:** macOS personal-local synthetic profile만 사용한다. MCP·신규 API·다른 컴퓨터·타 플랫폼·사람 GUI·실사용 데이터 및 최종 RC 인증은 현재 gate가 아니다.

## 5. Implementation Phases

### Phase 1 — 현재 기능 근거와 문서 기준선

Status: Complete — task001 source audit, 48/48 UseCase baseline and five-document status alignment

- 범위: REQ-02~14와 기존 REQ-21 read/search를 source, focused tests, 현존 receipt로 분류한다. 현재 source 실행 근거와 archive-only 근거, 미확인 항목을 분리하고 주요 문서의 역할·공통 상태 용어를 정한다. 코드 미착수/완료 주장을 증거와 맞게 바로잡는다.
- 검증: 관련 code/test를 직접 확인하고 변경 영향을 받은 소규모 focused suites만 실행한다. archive receipt는 역사 근거로만 표기한다. docs 내 활성 계획·phase·상태를 교차 검색한다.
- 완료: 핵심 개인 로컬 요구별로 `현재 source 검증 / 부분 구현 / 미확인 / 유예`와 경로 근거가 구분되고, 알려진 첨부 삭제 공백만 이 계획의 기능 작업으로 확정된다. 독립 요구 공백은 scope decision gate에 기록한다. C5–C7.

### Phase 2 — 삭제 정책과 command usecase 완성

Status: Complete — task002 command 17/17 and 25 related contract/regression tests PASS; real runtime pending Phase 3–4

- 범위: preview와 별도인 original-delete command, expected asset version, stable operation ID, current reference guard, workspace claim, reservation-first 순서, 단계별 오류·복구와 exact object/catalog/Search absence readback을 Domain/UseCase/Port에 완성한다.
- 검증: fake ports로 참조·stale/query/claim/reservation 충돌의 no-write, 성공 순서, 중간 실패, operation replay, 다른 target의 ID 재사용 거부와 final readback을 TDD로 검증한다.
- 완료: 기존 unlink/metadata removal은 원본을 지우지 않고 삭제 command만 D1에 따라 동작한다. 불확실한 상태는 성공으로 응답하지 않고 같은 checkpoint로 재개된다. C1–C4, C6.

### Phase 3 — 로컬 저장소·경합·재시작 복구

Status: In progress — task003 OS claim and task004 durable journal verified; reference readers/participating writers remain

- 범위: durable operation journal/reservation, complete current Document/Canvas reference reader와 common workspace mutation claim을 local adapter에 연결한다. attach/import/link/unlink/restore, Canvas current changes, asset Search worker/rebuild, backup snapshot이 삭제와 충돌하지 않도록 조립한다.
- 검증: deterministic failure injection과 별도 프로세스 readback으로 object/catalog/Search 각 경계의 중단·재시도, attach/Canvas/backup/Search 재색인 경합을 검증한다. 삭제 후 current reference 생성이나 stale Search 재등장이 없고 history·다른 asset·Canvas가 보존되는지 확인한다.
- 완료: 미완료 reservation 동안 참조 추가와 불일치 backup은 차단/재시도 가능하고, 모든 재시작 경계가 idempotent하게 수렴한다. 기존 backup은 불변이며 미래 backup은 삭제된 bytes를 포함하지 않는다. C1–5.

### Phase 4 — 기존 Assets 진입점과 개인 로컬 기능 회귀

Status: Not started

- 범위: 기존 Assets 동작에 명시 확인·정확한 대상·참조 영향·실패/복구 결과를 연결한다. 화면 재설계 없이 command 경로만 통합한다. 문서·restore·첨부·Graph/Canvas·Search/Inbox·backup/migration 및 기존 opt-in REST read/search의 변경 영향 회귀를 확인한다.
- 검증: 영향 대상 Rust/Tauri/TypeScript suites, packaged smoke contract, synthetic same-Mac app initial/restart preservation flow를 실행한다. 대상 미사용 삭제 성공, current Document/Canvas 참조 거부, 기존 backup 보존, missing-asset restore no-write, Search absence와 재시작을 readback한다. MCP workspace aggregate는 요구하지 않는다.
- 완료: 동일 packaged source identity에서 삭제 flow와 영향받은 개인 로컬 경로가 검증되고 기존 기능에 회귀가 없다. 다른 컴퓨터·수동 UI·최종 RC 인증을 주장하지 않는다. C1–7.

### Phase 5 — 주요 문서 최종 통일

Status: Not started

- 범위: Phase 1 근거와 Phase 2–4 결과에 따라 `PROJECT.md`, `README.md`, `ROADMAP.md`, `SCHEDULE.md`, `MVP_RELEASE.md`의 기능 상태·현재 범위·archive 경로·검증 수준을 각 소유 역할에 맞춰 동기화한다. 상세 task/test 로그를 중복 복사하지 않는다.
- 검증: REQ ID, “완료/부분/미확인/유예” 용어, 현재 plan 링크, 날짜·artifact identity·archive 경로의 상호 참조와 문서 내 모순을 검색한다. 모든 receipt 주장은 실제 receipt·종료 상태와 대조한다.
- 완료: 주요 문서는 동일한 현재 기능/미완료/제외 상태를 말하고 서로 다른 artifact evidence를 섞지 않는다. source indexes와 public contract 문서가 변경 목록과 일치한다. C6–7.

## 6. Risks and Decisions

| 위험/결정 | 통제 |
| --- | --- |
| 이전 문서의 “완료”나 receipt가 현재 source와 불일치 | Phase 1에서 source fingerprint와 현재 focused test 여부를 분리; 낡은 evidence는 historical로 한정 |
| attach/Canvas/backup/Search worker가 삭제와 경합 | common workspace claim, current ref 재검증, reservation, interleaving/restart tests |
| 역사 version에 삭제 asset이 남아 있음 | D1을 유지하고 restore를 `BlockedMissingAssets` no-write 처리; history 재작성 금지 |
| 조사 중 다른 미구현 요구 발견 | 자동으로 scope를 넓히지 않고 별도 결정/후속 계획으로 남김 |
| MCP와 현재 로컬 범위 혼동 | 모든 phase와 release evidence를 `personal_local_macos_desktop`로 제한 |

## 7. Definition of Done

- D1 삭제 guard, idempotent recovery, history/기존 export 보존 및 미래 backup 제외가 source·계약·통합 테스트에 일치한다.
- 부분 실패·중단·재시작 뒤 false success, 고아 참조, Search 재등장, 삭제 중 attach/Canvas/backup race가 없다.
- 영향받은 개인 로컬 핵심 흐름은 현 source 기반 focused regression과 same-Mac synthetic package flow에서 통과한다.
- PROJECT/README/ROADMAP/SCHEDULE/MVP_RELEASE가 구현 상태와 현재 근거를 역할별로 정확히 설명하고 미검증 사항을 숨기지 않는다.
- MCP, 새 API, 타 플랫폼/컴퓨터, 사용자 데이터 및 최종 RC 작업은 수행하지 않는다. plan은 12,000자·200줄 이내다.

## 8. Next Actions

1. Phase 1에서 현재 source와 focused tests를 기준으로 기존 요구 상태 및 문서 불일치를 다시 판정한다.
2. Phase 2에서 보관된 task010의 실제 변경 상태를 확인한 뒤 삭제 command 테스트부터 이어간다.
3. 기능·검증 결과가 생길 때마다 phase 종료 기준에 맞춰 주요 문서 상태를 동기화한다.
