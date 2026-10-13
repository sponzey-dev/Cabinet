# macOS 개인 로컬 기능 완성 계획

Status: Active

## 1. Goal and Scope

현재 macOS 개인용 로컬 앱의 핵심 기능이 저장·재시작·오류 복구까지 계약대로 동작하도록, PROJECT.md의 현행 기능 REQ-02~14를 사용자 흐름별로 검증하고 실제 공백만 TDD로 보완한다. REQ-12는 현 기능 완료 근거를 회귀 기준으로 보존한다. opt-in REST read/search(REQ-21)는 기존 계약 유지 범위에서 통합 확인한다.

- 포함: 문서 작성/저장/이력/비교/복원, 첨부, 완전 삭제, Graph·링크, Canvas, 검색, 백업·복구·지원 migration의 현행 macOS 개인 로컬 계약. 동작 경로상 필요한 desktop UI/controller/native adapter 테스트는 포함하지만 시각 재설계는 하지 않는다.
- 완료 의미: 각 phase의 기능 계약, 실패·재시도, durable readback, 필요한 재시작 및 합성 macOS package smoke가 통과한 상태. 앱 전체 RC, 다른 요구군 완료 또는 사용자 GUI 승인을 뜻하지 않는다.
- 제외: clean-machine·다른 컴퓨터·사람 GUI 승인, 서명·notarization, 새 REST 기능, MCP, web/mobile/native 기타 플랫폼, AI/provider, 고급 템플릿·OCR·전체 import/export, collaboration/SaaS/RBAC, Git-engine RC 결정(DOC-09). 사용자 app-data는 테스트하지 않는다.

## 2. Current Plan Assessment

- 처리 방식: 사용자의 이전 “보관방식” 선택에 따라 미완료 REQ-08 plan/context/state/task001 총 4개 항목을 `.tasks/phase015/`에 이동 보관했고 phase001~014는 유지했다. 과거 체크박스·완료 상태는 새 계획에 승계하지 않았다.
- 목표 크기: 전체 제품의 aspirational backlog가 아니라 현행 macOS local 기능 계약을 수직 사용자 흐름 7개로 나눈다. 한 phase의 인수와 증거를 마친 뒤 다음 phase로 이동하고, RED로 증명되지 않은 결함은 고치지 않는다.
- 근거: `PROJECT.md` 요구사항 표는 REQ-02/04~11/13/14를 부분 구현 또는 최신 통합 미실행으로 표시하고 REQ-12를 기능 경계 완료로 표시한다. task004의 이전 합성 package evidence는 첨부→복원→backup/restart 흐름에만 귀속된다. 새 REQ-08 연동은 source test를 실행했으나 첨부 보존 포함 packaged 삭제는 아직 미검증이다.
- 최근 기준선: Phase 1 REQ-08은 완료했다. `delete_document_tests` 3, `document_mutation_runtime_tests` 9, `projection_runtime_tests` 9, `document_attachment_mutation_runtime_tests` 7개 Rust 테스트 및 관련 desktop deletion/controller/wiring 85개 TypeScript 테스트가 통과했다. 추가 native test는 삭제 뒤 version history와 다른 문서의 공유 첨부 association·metadata·bytes를 runtime reopen 뒤 확인한다. 이어 current source/app/DMG의 동일 receipt에서 packaged `initial,restart,preservation,preservation_restart,rest`가 통과했고 별도 process readback에서 삭제 current 부재, history 4개, 공유 asset·Canvas 참조 보존과 deleted-document Graph projection 제거를 확인했다. Exact artifact identity와 test command는 `MVP_RELEASE.md` 및 `.tasks/task002.md`를 따른다. 이는 Phase 1의 synthetic local 기능 증거이며 plan 전체 통과가 아니다.
- 문서 역할: `PROJECT.md`는 계약·REQ 상태, `README.md`는 사용자/개발자 현재 요약, `ROADMAP.md`는 제품 단계, `SCHEDULE.md`는 우선순위·의존성, `MVP_RELEASE.md`는 source/app/DMG별 증거를 소유한다. 이 plan은 실행 순서의 단일 현재본이다.
- 확정 범위: 개인용 macOS 로컬 기능, 기능 중심(시각 UI 재설계 제외), 기존 결정의 MCP 제외. 미해결 기능 제품 계약은 없다. DOC-09와 다른 플랫폼/clean-machine 인증은 이 계획을 막지 않는 별도 결정·유예다.

## 3. Architecture and Boundaries

현 계약은 `AGENTS.md`와 `PROJECT.md`가 권위다. Domain은 규칙, UseCase는 입력/출력과 port 조합, Adapter는 desktop/Tauri/controller/presenter, Infrastructure는 local stores·filesystem·search 구현을 소유한다. 의존 방향은 바깥에서 안쪽으로만 흐르며 Domain/UseCase에 UI, framework, filesystem 또는 platform 타입을 넣지 않는다. current document catalog/pointer와 history, asset object와 document association, Graph/Canvas/search projection은 서로 다른 소유 경계로 취급한다. 기존 `source.md`는 탐색에만 사용하고 실제 계약·오류는 source와 test로 확인한다.

## 4. Cross-Cutting Rules

- C1 TDD/Tidy: 동작 변경은 실패 테스트→최소 구현→정리→회귀 순서다. 동작 없는 정리는 별도 변경으로 두고 대규모 선행 리팩터링을 금한다.
- C2 Ports/State: 외부 I/O는 port/adapter에 둔다. 복잡하거나 부분 완료 가능한 작업은 상태·guard·실패·terminal·재시도를 명시하고 idempotent하게 검증한다.
- C3 Data/Security: stale expected version은 write 없이 충돌한다. 실패를 성공으로 표시하지 않는다. 문서 삭제는 history·공유 asset bytes를 제거하지 않고, unlink는 다른 reference를 제거하지 않는다. 로그·UI·receipt에서 secret, 본문 원문, 절대 경로와 비노출 내부 token을 지킨다.
- C4 Config/Logs: 외부 설정은 bootstrap에서 1회 검증 후 immutable object로 전달한다. Product/Field Debug/Development 로그를 구분하고 민감 데이터 정책을 지킨다.
- C5 Performance: 정상 local index 상태의 사용자 facing 조회는 p95 300ms 이내를 목표로 하고 해당 요구에 더 엄격한 기존 gate가 있으면 그 gate도 유지한다. 측정 시 corpus, warmup, sample 수와 source identity를 기록한다.
- C6 Source Docs: 책임·경계·public/local contract가 바뀐 의미 있는 source directory의 `source.md` 및 조건부 file/module/declaration 문서를 같은 변경에서 동기화한다. path/link/중복/누락을 검사한다. generated·vendored·build output은 제외한다.
- C7 Platform: 현재 release 증거는 synthetic fixture를 이용한 macOS 개인 로컬 앱만 대상으로 한다. deferred platform 및 MCP를 기본 gate로 확대하지 않는다. 실제 사용자 데이터/Keychain은 건드리지 않는다.

## 5. Implementation Phases

### Phase 1 — 문서 완전 삭제 (REQ-08, 완료 2026-10-01)

- 범위: exact expected-current-version guard, current projection·DocumentDeleted fan-out·pointer 정리, RecoveryRequired 및 같은 version 재시도, History와 공유 asset 보존, 성공 뒤 UI selection/route 갱신.
- 검증: 기존 usecase/runtime/projection/UI 테스트를 유지하고 공유 asset을 두 문서에 연결한 native runtime regression을 추가한다. conflict 무변경, 재시작 current 없음/history 유지, 다른 문서 association·metadata·bytes 보존을 확인한다. 성공 흐름은 임시 profile packaged delete→projection drain→process restart readback으로 묶는다. C1–C7.
- 완료 evidence: `task002` same-receipt macOS package run은 expected-version delete 뒤 projection을 drain하고 새 process에서 deleted current가 재노출되지 않으며 history 4개, 생존 문서 association·metadata·asset bytes·Canvas 참조가 보존되고 deleted Graph projection이 없는 것을 검증했다. 첨부 연결 정책은 별도 변경하지 않았다.
- 완료/중단: 성공 시 selection/route 처리와 current/history/share-asset 보존, projection 갱신 및 재시작 readback을 focused tests와 package smoke로 확인했다. 실패 injection의 기존 회귀가 유지되며 이 phase에서 불필요한 production 동작 변경은 하지 않았다.

### Phase 2 — 작성에서 복원까지 (REQ-02/03/05/06/07, 완료 2026-10-01)

- 범위: Markdown canonical body의 create/edit/save, 첫 줄 제목·root recent 동기화, current/history 분리, current↔version 및 version↔version 비교, expected-version 복원과 새 version append.
- 검증: unsupported Markdown 안전 fallback·저장/durable readback·stale restore conflict·같은 operation 재시도·process restart를 관련 Rust/desktop tests로 확인하고, 한글·Unicode·삽입 diff와 첨부 snapshot 일관성을 포함한다. C1–C6.
- 완료 evidence: task003–006은 canonical Markdown/title/recent/current/history readback, current↔version 및 version↔version compare, middle insertion 뒤 동일 line 유지, Unicode/긴 줄 deterministic output, restore expected-version conflict no-write, appended restore revision, same-operation replay와 projection-recovery/restart 경계를 확인했다. 최신 source/app/DMG same-receipt package `initial,restart,preservation,preservation_restart,rest`가 모두 통과했고 restore·current/history·Graph/Canvas/asset readback을 포함한다. Exact identity는 `MVP_RELEASE.md` 및 `.tasks/task006-phase2-final-receipt.json`에 기록했다.
- 완료/중단: UI 표현과 canonical 저장 source가 일치하고 history overwrite, dirty data 손실, stale restore write 또는 성공 응답 전 projection 불일치가 없음을 focused tests와 package smoke로 확인했다. 더 넓은 UI 승인과 지원 범위 밖 Markdown/asset failure matrix는 각기 기존 제외·후속 phase 경계를 유지한다.

### Phase 3 — 첨부 생명주기 (REQ-04)

- 범위: 파일 선택부터 validating/staging/storing/associating, metadata/preview/readback, link/unlink/cancel/failure/recovery까지. asset 원본, metadata, 문서 association과 Canvas reference를 구분한다.
- 검증: 실패 경계에서 부분 association·고아 metadata가 남지 않고 같은 operation 재시도가 중복되지 않는지 확인한다. 두 문서/Canvas가 공유할 때 한 association 해제가 다른 참조·원본을 보존하는지 재시작 후 읽는다. C1–7.
- 완료/중단: 성공·실패·취소·RecoveryRequired의 사용자-facing 결과가 저장 상태와 일치하고 reference가 남은 원본은 삭제되지 않는다. 시각 검수와 미지원 파일 형식 확대는 제외한다.

### Phase 4 — 링크와 Graph (REQ-09)

- 범위: current document catalog와 Graph projection 권위, wikilink/backlink·unresolved·orphan·existing-only, bounded Markdown tag metadata, safe filter/group query, global/local topology 및 삭제/복원 갱신.
- 검증: 삭제·복원·본문 수정 뒤 stale/deleted document node가 재등장하지 않고, malformed query/tag는 fail-closed, current tag parser·matcher와 Global/Local 결과가 일치하는 Rust/desktop 재시작 테스트를 실행한다. C1–6.
- 완료/중단: 문서 본문/ID/path 추정이 없고 visual preference 변경이 topology/layout generation을 불필요하게 변경하지 않는다. AI/CRM/조직 관계는 제외한다.

### Phase 5 — Canvas 내구성 (REQ-10)

- 범위: Canvas create/read/update/archive/recovery와 문서·asset·text node, edge, geometry·viewport, stale revision conflict, 앱 재시작 readback.
- 검증: invalid/stale command가 partial write하지 않고, 현재 문서/asset identity가 사라지거나 바뀔 때 dangling reference의 표시·회복 계약을 확인한다. 관련 runtime·adapter·desktop tests를 사용한다. C1–6.
- 완료/중단: 같은 데이터가 재시작 뒤 복구되고 문서·첨부 소유권을 침범하지 않는다. heading-map, section embed/변환, CRM node는 제외한다.

### Phase 6 — 검색과 발견성 (REQ-11, REQ-21 read/search)

- 범위: current-only FTS 검색, title/content·asset metadata query, index freshness/repair, bounded pagination·ranking 및 기존 opt-in local REST read/search 계약의 회귀. public API 확장은 금지한다.
- 검증: UI/native·REST가 같은 current state와 안전한 오류/권한 범위를 쓰는지, 삭제/복원 직후 결과 및 stale index recovery를 확인한다. local 10k fixture p95와 저장소에서 정의한 stricter release gate를 같은 source/app receipt에 기록한다. C1–7.
- 완료/중단: deleted/stale documents가 재노출되지 않고 p95 기준을 만족한다. semantic/AI search, MCP, remote/shared transport는 제외한다.

### Phase 7 — 데이터 소유·설치 내 복구 (REQ-13/14)

- 범위: 현재 지원 workspace backup/restore·기본 초기화·지원 legacy migration/corruption recovery의 기능 계약. 별도 backup format이나 destination은 추가하지 않는다.
- 검증: Phase 2–6에서 실제 쓰인 synthetic 문서·이력·공유 asset·Graph·Canvas를 package/restore/reopen해 identity·association·projection readback을 확인하고, 잘못된/미래 schema와 실패/재시도의 안전 오류를 집중 migration tests로 검증한다. Source/app/DMG가 같은 receipt일 때만 packaged evidence로 남긴다. C1–7.
- 완료/중단: 복구 뒤 current/history·원본 bytes·association·Graph/Canvas가 같은 source identity를 가리키고 잘못된 입력이 기존 workspace를 덮어쓰지 않는다. clean-machine, 외부 storage와 모든 포맷 지원은 제외한다.

## 6. Risks and Decisions

| 위험 | 통제 |
| --- | --- |
| REQ-02~14를 한 번에 구현하는 큰 목표로 해석 | 7개의 독립 사용자 흐름으로 쪼개고 phase DoD를 충족해야 다음으로 이동 |
| 기존 근거를 새 source의 완료로 오인 | 기존 test를 current source에서 재실행; artifact evidence에는 source/app/DMG identity 유지 |
| 데이터 손실이 있는 삭제·restore·attachment | synthetic fixture, expected-version guard, failure/retry, durable readback 필수; user app-data 금지 |
| 문서 간 상태 드리프트 | `PROJECT`=요구/상태, `README`=요약, `ROADMAP`=제품 단계, `SCHEDULE`=우선순위, `MVP_RELEASE`=artifact 증거, plan=실행 순서로 분리 |
| 새 서버·MCP·AI·플랫폼 work로 범위 팽창 | 현 macOS personal-local 계약 외에는 이 plan에서 활성화하지 않음 |

외부 시스템이나 irreversible product contract에 대한 미결 승인은 없다. 계획 밖의 clean-machine·human acceptance 및 DOC-09는 해당 의사결정이 필요해질 때 별도 기록한다.

## 7. Definition of Done

- 모든 phase가 각각 명시한 사용자 흐름의 성공·실패·복구 조건을 current source 테스트와 durable readback으로 증명했다. 공백이 없으면 코드 변경 없이 evidence 갱신으로 닫을 수 있다.
- 필수 workflow integration smoke는 격리 synthetic profile에서 통과하며 current/history/asset association/Graph/Canvas/query가 재시작 뒤 같은 identity를 가리킨다.
- 영향을 받는 Rust·desktop TypeScript/Tauri 테스트가 통과하고 `git diff --check` 및 관련 소스 문서 검증이 성공한다. MCP 제외 workspace aggregate의 미실행을 통과로 주장하지 않는다.
- 검색/조회 performance gate는 측정 조건과 source identity를 가진다. 사용자의 실제 자료·Keychain secret·비밀값을 smoke에 사용하지 않는다.
- README, PROJECT, ROADMAP, SCHEDULE, MVP_RELEASE는 위 문서 역할에 맞는 같은 활성 plan·범위·status를 가리키며, artifact 주장을 재사용할 때 receipt identity와 historical 범위를 보존한다.
- 이 계획의 완료를 final RC, clean-machine/다른 플랫폼 지원 또는 REQ-15~26 전부의 완료로 표현하지 않는다.

## 8. Next Actions

1. Phase 1/REQ-08과 Phase 2/REQ-02/03/05/06/07은 task001–006 및 `.tasks/task006-phase2-final-receipt.json` evidence로 완료했다.
2. Phase 3 task007의 synthetic import/replay과 task008의 공유 document/Canvas unlink/restart 검증을 완료했다. task009에서 cancel/failure/recovery 경계를 닫는다.
3. 각 phase 완료마다 PROJECT 상태를 evidence 수준으로 갱신하고, 마지막에는 최신 source의 동일 synthetic package 재시작 통합 흐름과 문서 간 정합성을 확인한다.
