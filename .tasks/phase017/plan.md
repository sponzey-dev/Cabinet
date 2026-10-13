# macOS 개인 로컬 기능 완성과 문서 기준 통일 계획

Status: Active

## 1. Goal and Scope

현재 macOS 개인용 로컬 앱의 기능 계약을 성공·실패·재시작 복구까지 일관되게 완성하고, 사용자와 개발자가 보는 주요 문서의 현재 범위·상태·근거를 하나의 기준으로 맞춘다. 완료는 아래 기능 phase의 current-source 증거를 뜻하며 최종 RC 인증은 뜻하지 않는다.

- 기능 범위: `PROJECT.md` REQ-02~14의 local 기능, 기존 opt-in REQ-21 REST read/search 회귀, 기능 경로 검증에 필요한 workspace shell/native adapter. 신규 API·동작은 추가하지 않는다.
- 제외: MCP, 다른 컴퓨터·clean-machine 인증, 사람 GUI 승인, 시각 재설계, 서명/notarization·공개배포, DOC-09 저장엔진 결정, Web/iOS/Android 및 Windows/Linux 인증, AI/provider·팀/SaaS/CRM 확장.
- 실패 재현·수정은 격리 synthetic 데이터만 사용한다. 실제 사용자 자료와 Keychain secret은 테스트하지 않는다.

## 2. Current Plan Assessment

- 처리 방식: 사용자의 “보관방식”과 앞서 선택한 “보관 후 새 계획”에 따라 기존 활성 plan/context/state/task001–009 및 영수증 3개를 `.tasks/phase016/`에 이동 보관했다. `.tasks/phase001/`~`.tasks/phase015/`는 유지했다. 완료 checkbox, 테스트 수, 실행 cache는 새 계획의 완료 근거로 승계하지 않는다.
- 현재 코드에는 첨부 import 실패·취소·복구를 위한 미완료 변경이 있고, 최신 변경 이후 전체 검증 결과가 없다. 이전 task007/008 완료 기록과 task009 초안은 `.tasks/phase016/`의 당시 소스 범위에만 귀속된다. 이전 task001–006/package receipt도 기록된 source identity의 과거 증거다.
- 주요 문서에는 phase015 보관 경로, 이전 phase 번호와 현재 작업 상태가 남아 있었다. 이번 계획부터 실행 순서는 이 문서, 제품 요구·상태는 `PROJECT.md`, 사용자/개발 진입 요약은 `README.md`, 장기 단계와 유예 범위는 `ROADMAP.md`, 우선순위·의존성은 `SCHEDULE.md`, artifact별 검증 증거는 `MVP_RELEASE.md`가 소유한다.
- 확정 범위: 개인용 macOS 로컬 기능만 진행한다. MCP는 제외하고 다른 컴퓨터 검증은 유예한다. 구현·검증 진행 중 새 제품 계약은 승인 없이 활성 범위에 추가하지 않는다.
- 미해결이나 현재 계획을 막지 않는 항목: DOC-09, clean-machine 설치 및 사람 GUI sign-off는 별도 사용자 결정 전까지 이 기능 계획의 완료 조건이 아니다.

## 3. Architecture and Boundaries

`AGENTS.md`와 현재 제품 계약은 `PROJECT.md`가 권위다. Domain은 규칙, UseCase는 명시적 입력·출력과 port 조합, Adapter는 React/Tauri/controller/presenter, Infrastructure는 local store/filesystem/search 구현을 소유한다. 의존성은 바깥에서 안쪽으로만 흐른다. 현재 document catalog/pointer와 history, asset object와 association, Graph/Canvas/search projection을 별도 권위·소유 경계로 유지한다. `source.md`는 탐색 인덱스이며 실제 동작·오류·계약은 source와 test로 확인한다.

## 4. Cross-Cutting Rules

- C1 Scope: 현재 macOS personal-local 기능과 이미 존재하는 opt-in REST read/search만 다룬다. MCP·새 API·미래 플랫폼·서버/조직 기능은 제외한다.
- C2 Architecture: Layered/Clean Architecture, port/adapter 및 명시적 DTO를 유지한다. UI/platform/filesystem/framework 의존성을 Domain/UseCase에 넣지 않는다.
- C3 TDD/Tidy: 동작 변경은 실패 테스트→최소 구현→정리→회귀 순서다. 동작 없는 정리와 기능 변경을 분리하고, 테스트하기 어려운 구조는 경계를 개선한다.
- C4 Data and recovery: expected-version conflict는 write 없이 실패한다. append·association·projection·migration 등 단계형 command는 명시 상태, 안정적 error code, operation identity, idempotent retry 및 durable readback을 갖춘다. 실패를 성공으로 보고하지 않고 공유 asset/history를 암묵 삭제하지 않는다.
- C5 Runtime and logs: 설정은 bootstrap에서 1회 검증해 immutable config로 전달한다. Product/Field Debug/Development log를 분리하고 원문·첨부 bytes·secret·절대경로를 남기지 않는다.
- C6 Evidence and performance: phase별 영향 테스트를 current source에서 실행하고 저장 경계는 재시작 readback으로 검증한다. 조회 p95 300ms 목표와 기존 local-10k 검색 150ms·색인 반영 1초 기준을 유지하고 corpus/sample/source identity를 기록한다. MCP 제외 workspace aggregate는 필수 gate로 만들지 않는다.
- C7 Documentation: 변경된 의미 있는 source 디렉터리의 `source.md`와 필요한 contract 문서를 같은 작업에서 갱신한다. `PROJECT`는 요구 상태, `MVP_RELEASE`는 artifact 증거를 갱신하고 `README`/`ROADMAP`/`SCHEDULE`은 현재 범위·순서가 달라질 때만 동기화한다. 경로·링크·상태 문구를 검사한다.
- C8 Platform and data: 검증은 임시 synthetic profile의 macOS 앱만 대상으로 한다. 실제 사용자 데이터와 Keychain을 보존하며 다른 플랫폼 및 사람 승인으로 완료 범위를 넓히지 않는다.

## 5. Implementation Phases

각 phase의 scope와 인수 경계를 바꾸는 새 요구는 이 계획에 몰래 넣지 않고 새 decision/task로 분리한다. 한 phase의 검증이 끝난 뒤에만 다음 phase로 넘어간다.

### Phase 1 — 첨부 생명주기 실패·취소·복구 (REQ-04)

- 범위: 기존 변경을 먼저 검토하고 선택→검증→staging→object 저장→metadata→document association의 성공, 취소, 실패, startup/retry recovery를 닫는다. 공유 asset unlink는 다른 document/Canvas 참조·metadata·bytes를 보존한다.
- 검증: import operation ID 재사용, staging cleanup, definite no-commit 실패의 새 orphan metadata 제거, 불확실한 post-commit 오류의 `RecoveryRequired`, 같은 operation 재시작 replay를 TDD로 검증한다. 문서 revision·association·object가 중복되지 않는지 읽는다.
- 완료 조건: cancel/failure/recovery 응답이 durable 상태와 일치하고 실패는 부분 association/orphan을 남기지 않으며 공유 원본을 지우지 않는다. 영향 Rust/usecase/adapter/desktop tests와 restart readback 통과. C1–C8.

### Phase 2 — 문서 작성·저장·이력·비교·복원 (REQ-02/05/06/07)

- 범위: Markdown canonical body, Milkdown presentation과 CodeMirror raw modal, first-line title, current/history query 분리, current↔version·version↔version diff, preview 및 새 version append restore.
- 검증: unsupported Markdown 보존/fallback, stale expected version no-write, 한글·Unicode·긴 줄·중간 삽입 diff, restore 재시도·실패복구, title/projection/association durable readback 및 재시작을 확인한다.
- 완료 조건: current와 history가 혼동되지 않고 과거 snapshot을 덮어쓰지 않으며 본문·제목·링크·Graph/search·첨부가 복원 version과 일치한다. C1–C8.

### Phase 3 — 문서 완전 삭제 (REQ-08)

- 범위: 저장 완료 current 삭제, exact expected-version guard, projection fan-out/pointer 정리와 성공 후 UI route/selection 갱신.
- 검증: conflict 무변경, fan-out 실패 `RecoveryRequired`·같은 요청 재시도, 재시작 current not-found/history 보존, 다른 문서·Canvas가 참조하는 asset 보존을 확인한다.
- 완료 조건: 성공 전 열린 문서/selection을 지우지 않고 성공 뒤 current·Graph·recent 목록이 수렴한다. 최신 source synthetic package/restart 증거를 남긴다. C1–C8.

### Phase 4 — 링크·Graph 데이터와 탐색 계약 (REQ-09)

- 범위: current document catalog와 relation projection 권위, wikilink/backlink/unresolved/orphan/existing-only, bounded Markdown tag metadata, safe filter/group matcher, Global/Local 일관성 및 mode preference.
- 검증: 삭제·복원·수정 뒤 stale node/edge 부재, tag/query fail-closed·경계값, candidate count snapshot 기준, 화면 설정 변경의 topology/layout 비변경을 source/restart test로 확인한다.
- 완료 조건: ID/path/body/DOM/stale projection 추정이 없고 current source 기반 Graph 결과가 재시작·Global/Local에서 동일하다. C1–C8.

### Phase 5 — Canvas 내구성 (REQ-10)

- 범위: Canvas 생성·조회·수정·보관·복구와 document/asset/text node, edge, geometry·viewport revision.
- 검증: stale/invalid command 무변경, 손상 recovery, 삭제된 target의 참조 표현, shared asset ownership, process restart readback을 확인한다.
- 완료 조건: node/edge/geometry/viewport가 함께 복원되고 Canvas 작업이 document/asset 소유권을 침범하지 않는다. C1–C8.

### Phase 6 — 검색과 기존 REST read/search 회귀 (REQ-11/21)

- 범위: current-only indexed search, title/content/asset metadata, bounded pagination/ranking, freshness/repair와 기존 opt-in loopback REST read/search. API 확장은 하지 않는다.
- 검증: create/edit/delete/restore 뒤 결과 freshness, stale index repair, bounded response, 실패·권한 경계와 release-mode local-10k p95를 측정한다. UI/native와 REST의 current result 일관성을 확인한다.
- 완료 조건: 삭제·stale 문서가 재노출되지 않고 기존 150ms/1초 및 p95 300ms 기준을 만족하거나, 실패 근거와 차단 조건을 정확히 기록한다. C1–C8.

### Phase 7 — Quick Capture·Inbox·공통 진입 흐름 (REQ-03/12)

- 범위: 기존 Quick Capture save/handoff, Inbox pending/completed lifecycle, root-owned recent shortcuts, Document 재개 및 명시적 Search action.
- 검증: capture→durable document→Inbox 상태 전이→restart→Home/recent/Search readback, keyboard/IME가 기존 native contract 안에서 동작하는지 확인한다.
- 완료 조건: route 전환만으로 recent list/context가 바뀌지 않고 저장 성공·Inbox 상태·재시작 결과가 일치한다. 시각 redesign·사람 GUI 승인은 제외한다. C1–C8.

### Phase 8 — Backup·최초 초기화·지원 migration/recovery (REQ-13/14)

- 범위: 기본 workspace 자동 초기화, 지원 schema의 backup/restore와 legacy/corrupt/future input 오류·복구 경계.
- 검증: 앞 phase의 current/history, asset bytes/association, Graph, Canvas, search 데이터를 synthetic profile로 백업·복원하고 별도 process에서 재조회한다. 잘못된 input이 기존 workspace를 덮지 않는지 확인한다.
- 완료 조건: 지원 입력은 소유권·identity를 보존해 읽히고 미지원/손상 입력은 기존 data를 보존한 명시 오류를 반환한다. C1–C8.

### Phase 9 — 통합 기능 회귀와 증거 종결

- 범위: 위 기능을 연결하는 제한된 macOS personal-local workflow, latest source/app/DMG receipt, 문서 상태/증거 마감.
- 검증: 격리 profile의 initial/restart/preservation 흐름, 관련 targeted Rust·desktop tests, performance gates와 digest-bound package probe를 실행한다. 같은 receipt와 source identity를 기록한다.
- 완료 조건: 영향 기능의 통합 흐름·restart readback·보안·성능이 통과하고 프로젝트 문서의 범위/상태/증거가 서로 맞는다. MCP 제외 aggregate, clean-machine, 사용자 GUI 및 public RC 인증은 주장하지 않는다. C1–C8.

## 6. Risks and Decisions

| 위험 또는 결정 | 통제 |
| --- | --- |
| 현재 worktree의 첨부 recovery 변경을 검증 완료로 오인 | Phase 1에서 diff 검토·RED 재현·focused test부터 수행하고 기존 receipt와 분리 |
| 기록된 package/test 결과를 새 source에 재사용 | 모든 결과를 정확한 source/app/DMG identity에 귀속하고 필요한 phase를 재실행 |
| 기능 작업 중 scope drift | 승인 범위를 macOS local REQ-02~14와 기존 REQ-21 read/search로 제한; 인접 확장은 별도 결정 |
| 실패·복구가 history/association/projection을 부분 변경 | expected-version guard, idempotent operation, RecoveryRequired, durable readback 요구 |
| 문서 간 활성 계획/상태 불일치 | 문서 역할 계약을 사용하고 plan 및 evidence 변경 시 소유 문서만 갱신 |
| MCP/tooling 때문에 전체 테스트가 대기 | MCP 제외 범위를 유지하고 영향받는 target을 serial/focused 실행; aggregate 미실행을 통과로 쓰지 않음 |

## 7. Definition of Done

- Phase 1–8 기능 계약이 현재 source의 성공·충돌·실패·재시도 test와 저장 경계의 restart readback으로 증명됐다. 공백이 없으면 불필요한 production 변경 없이 evidence로 닫을 수 있다.
- Phase 9의 동일 identity package flow, 영향 테스트, 검색/조회 성능과 민감정보 검사 통과가 기록됐다.
- 각 REQ 상태는 `PROJECT.md`, artifact 근거는 `MVP_RELEASE.md`에 정확히 반영되고 `README.md`/`ROADMAP.md`/`SCHEDULE.md`는 같은 활성 범위·계획을 가리킨다.
- 바뀐 source 책임과 port/contract는 해당 `source.md` 및 contract 문서에 동기화됐고 링크·상태 경로 검사가 통과했다.
- 현재 기능 계획 완료를 최종 RC, clean-machine/사람 GUI, 타 플랫폼 또는 MCP 완료로 표현하지 않는다.

## 8. Next Actions

1. `.tasks/phase016/`에 보관된 task009 및 현재 worktree diff를 검토하고, 첨부 cancel/failure/recovery의 최신 source 기준선 테스트를 실행한다.
2. 실패하는 durable assertion으로 빠진 계약을 확정한 후 Phase 1만 완료한다. 이전 archived task의 checkbox나 결과를 다시 사용하지 않는다.
3. 각 phase 종료 때 요구 상태와 source/artifact identity를 갱신하고 다음 phase는 인수 후 시작한다.
