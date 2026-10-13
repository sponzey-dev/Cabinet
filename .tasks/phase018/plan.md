# macOS 개인 로컬 기능 완성과 문서 통일 계획

Status: Active

## 1. Goal and Scope

macOS 개인용 로컬 앱의 핵심 기능을 현재 소스 기준으로 점검하고, 빠진 동작만 구현해 성공·실패·재시작 후 데이터까지 검증한다. 각 요구사항의 상태와 증거를 주요 문서에서 같은 기준으로 설명한다. 기능 완료는 최종 RC·설치·사람 GUI 승인을 뜻하지 않는다.

- 포함: `PROJECT.md` REQ-02~14 및 이미 존재하는 opt-in loopback REST read/search(REQ-21)의 기능 경계, 테스트 가능한 로컬 앱 흐름과 그 결과의 문서화.
- 제외: MCP, 신규 API/REST 동작, shared/remote/server, 다중 사용자, AI, 다른 플랫폼 및 다른 컴퓨터 인증, DOC-09 저장 엔진 결정, 시각 재설계와 최종 RC 인증.
- 테스트 데이터는 격리된 synthetic profile만 사용한다. 사용자 문서·실제 첨부·Keychain credential은 조사나 시험에 사용하지 않는다.

## 2. Current Plan Assessment

- 처리 방식: 사용자의 “보관방식” 및 이전의 명시적 “보관 후 새 계획” 선택에 따라 기존 활성 계획과 최상위 작업 기록 16개를 `.tasks/phase017/`에 이동 보관했다. 기존 `.tasks/phase001/`~`.tasks/phase016/`은 그대로 유지했다.
- 승계 제한: 이전 task의 완료 표식, 테스트 수, 실행 cache와 package receipt를 새 계획의 완료 상태로 복사하지 않는다. 원래 기록은 `phase017`과 기존 archive에 남으며 각각의 source/artifact 범위에서만 유효하다.
- 현재 근거: `PROJECT.md` 요구사항 표는 여러 기능의 구현·집중 테스트 결과와 남은 검증을 함께 기록한다. 이 결과는 서로 다른 source identity에 귀속되며 전체 최신 source나 새 계획의 인수 완료를 증명하지 않는다. 최신 기능 상태는 각 phase에서 현재 code/test와 함께 다시 판정한다.
- 문서 정합성: `PROJECT.md`는 목표·요구 상태, `MVP_RELEASE.md`는 artifact별 증거, `README.md`는 진입 안내, `ROADMAP.md`는 제품 단계·유예 범위, `SCHEDULE.md`는 우선순위·의존 순서를 소유한다. 이 계획만 실행 순서를 소유한다.
- 확정 범위: 개인용 macOS 로컬 기능, MCP 제외, 다른 컴퓨터 검증 유예. 제품 계약 변경이나 새 연동은 이 계획에 암묵적으로 추가하지 않는다.
- 비차단 결정: DOC-09, clean-machine 설치 및 사람 GUI sign-off는 이 기능 계획 바깥에 둔다.

## 3. Architecture and Boundaries

`AGENTS.md`의 Layered/Clean Architecture를 적용한다. Domain은 규칙, UseCase는 명시적 입력·출력과 소비 계층의 port, Adapter는 React/Tauri/controller/presenter, Infrastructure는 local store/filesystem/search를 소유한다. 외부 의존은 바깥에서 안으로 향한다. Markdown source는 문서의 canonical 저장값이고 Milkdown/CodeMirror는 desktop presentation adapter다. current document, history, asset 원본/association 및 Graph·Canvas·search projection의 권위를 분리한다. `source.md`는 탐색용 cache이므로 계약 판단은 source와 test로 확인한다.

## 4. Cross-Cutting Rules

- C1 Scope: REQ-02~14와 기존 REQ-21 read/search만 다룬다. MCP, 신규 API, 서버·조직 기능과 유예 플랫폼은 제외한다.
- C2 Architecture: port/adapter와 명시적 DTO를 유지한다. UI, framework, DB, 파일시스템, 네트워크, 환경 설정 타입을 Domain/UseCase에 누출하지 않는다.
- C3 TDD/Tidy: 동작 변경은 실패 테스트→최소 구현→정리→회귀 순서다. 동작 없는 정리와 기능 변경은 분리한다.
- C4 Data safety: expected-version 충돌은 write 없이 실패한다. 여러 단계 write는 명시 상태·error code·idempotent operation identity·재시작 readback을 갖추고 history와 공유 asset을 보존한다.
- C5 Runtime/logging: 설정은 bootstrap에서 한 번 검증해 전달한다. Product/Field Debug/Development log를 구분하고 본문·첨부 bytes·secret·원본 경로를 남기지 않는다.
- C6 Verification: 현재 macOS source 기준의 영향 테스트와 격리 profile readback을 사용한다. 조회 p95 300ms, local 10k UI search p95 150ms, durable commit 후 index freshness p95 1초 목표를 corpus·host·sample과 함께 측정한다. MCP 제외 workspace aggregate나 다른 컴퓨터 인증은 gate가 아니다.
- C7 Documentation: 바뀐 의미 있는 source 경계는 가까운 `source.md`와 필요한 contract 문서를 동기화한다. PROJECT/README/ROADMAP/SCHEDULE/MVP_RELEASE의 문서 소유 역할을 지키고 링크·경로·상태 설명을 검증한다. source 문서화는 계획 수립 skill의 공통 계약에 따라 변경 범위부터 점진 적용한다.

## 5. Implementation Phases

각 phase는 현재 소스와 테스트를 확인한 뒤, 관찰된 공백만 수정한다. 한 phase의 인수 기준이 충족되어야 다음 phase로 이동한다.

### Phase 1 — 문서 작성과 공통 진입 (REQ-02/03)

Status: Complete — 2026-10-01 current-source evidence: TypeScript 144/144 and durable Rust create/reopen/update/restart 1/1 PASS. The suite exposed and closed a stale recent-list gap: the active authoring document now wins beyond the recent-page limit, and successful create/save/autosave/restore refreshes root shortcuts. No app/package or human GUI receipt was produced.

- 범위: canonical Markdown 편집·저장, 첫 줄 제목, source-edit modal/fallback, current read, recent shortcuts, Document 재개와 명시적 Search 진입.
- 검증: apply/cancel, unsupported Markdown 보존, save/reopen, route 전환 뒤 root-owned recent list와 last document 동작을 current-source test로 확인한다.
- 완료: 저장 본문·제목·표시가 일치하고 route 전환이나 취소가 문서 내용을 바꾸지 않는다. C1–C7.

### Phase 2 — 첨부 생명주기 (REQ-04)

- 범위: picker 입력, 검증·staging·object 저장·metadata·document association, 지원 preview/inspector geometry, 취소·실패·재시도 및 공유 asset unlink.
- 검증: no-commit/불확실 commit 실패, same-operation 재시작, 중복 방지, orphan 부재, 다른 문서·Canvas 참조 및 원본 bytes 보존, 좁은/넓은 viewport의 이미지·텍스트 preview containment와 action 도달성을 확인한다.
- 완료: 완료 응답과 durable association이 일치하고 실패가 부분 완료나 공유 원본 삭제를 남기지 않는다. C1–C7.

Status: Complete — 2026-10-01 current-source import/recovery 103/103, shared unlink 60/60 (29 desktop controller tests overlap the import suite), and freshly rebuilt desktop CSS rendering/geometry 35/35 PASS. Covers cancellation/compensation/restart replay, stale unlink no-write, shared document/Canvas references and exact bytes, and preview containment/action access at narrow and wide widths. No new app/DMG receipt or human GUI approval.

### Phase 3 — 이력·diff·복원 (REQ-05/06/07)

Status: Complete — 2026-10-01 current-source query/diff 43/43, guarded restore success 9/9, restore failure/restart recovery 22/22 PASS. On Apple M2 Max (arm64, rustc 1.94.0), small 50-document/20-sample lookup p95: current 0.071ms, history 0.270ms, specific version 0.084ms; 1,024-line Markdown with 5 warmups/20 samples: current↔version 1.452ms, version-pair 1.503ms, restore preview 1.537ms (all <=300ms). Synthetic focused measurements only; no new package receipt or human GUI approval.

- 범위: current/history 분리, current↔version 및 version↔version diff, 첨부 association 요약, guarded append-only restore.
- 검증: 중간 줄 삽입, 한글/Unicode/긴 줄, stale expected version no-write, append/current/projection 실패·재시작 복구, 동일 operation 재시도와 durable readback을 확인한다.
- 완료: 과거 snapshot을 덮지 않고 본문·제목·첨부·파생 projection이 current version과 일치한다. C1–C7.

### Phase 4 — 문서 완전 삭제 (REQ-08)

Status: Complete — 2026-10-01 current-source focused evidence: task011 delete contract/runtime 5/5, task012 fan-out `RecoveryRequired` and same-request retry 1/1, task013 saved-only confirmation/identity/Home/Graph UI 8/8, and task014 native binary process-restart preservation smoke 1/1 PASS. Across separate initial/restart OS processes, the synthetic workflow confirms deleted current absence, preserved history and shared asset bytes/association, surviving document/Canvas reference, and drained projections. No new `.app`/DMG receipt, human GUI approval, clean-machine validation, or final RC claim.

- 범위: 저장 완료 문서의 expected-version delete, projection fan-out, pointer 정리 및 성공/실패 후 selection 갱신.
- 검증: stale conflict no-write, `RecoveryRequired`와 동일 요청 재개, 재시작 current not-found/history 보존, 공유 asset 보존을 확인한다.
- 완료: 삭제 성공 뒤 current 조회·Graph·최근 목록이 수렴하고 실패 전 선택 상태가 보존된다. C1–C7.

### Phase 5 — 링크와 Graph 계약 (REQ-09)

Status: Complete — 2026-10-01 current-source evidence: task015 authoritative catalog/relation filtering 14/14; task016 resolver/link/catalog lifecycle 11/11; task017 canonical parser plus Local/Global runtime tags 18/18; task018 safe filter/group/tag-node/preference contracts 50/50; task019 same-fixture Local/Global runtime parity 7/7. Verified deleted/stale exclusion, dangling-edge removal, unresolved/orphan/existing-only policy, canonical wikilink/relative path and backlink projection, 64-tag/96-character bounds and exclusions, safe query fail-closed, default-off non-navigable presentation tags, preference/layout isolation, and matching shared node DTOs/edges. Corrected stale usecase source index path. No new app/DMG receipt or human GUI review.

- 범위: current catalog와 relation projection, wikilink/backlink/unresolved/orphan/existing-only, bounded Markdown tag와 safe filter/group query.
- 검증: stale/deleted 제외, tag/query 경계·fail-closed, Global/Local 결과 일치, presentation preference가 topology를 바꾸지 않는지 확인한다.
- 완료: current source에 없는 문서·관계를 재노출하지 않고 Graph의 태그/필터가 문서 본문·ID·UI 추정에 의존하지 않는다. C1–C7.

### Phase 6 — Canvas 내구성 (REQ-10)

Status: Complete — 2026-10-01 current-source evidence: task020 revision guard/no-write usecase 9/9, native runtime 10/10, desktop queue/controller/transport 19/19; task021 archive/recovery usecase 2/2, durable repository 8/8, native runtime 10/10; task022 target safety/Graph relation usecase 5/5, adapter 2/2, native runtime 10/10, UI policy 5/5; task023 durable repository 8/8, native catalog 2/2, native runtime 10/10, viewport/catalog UI 10/10. Verified durable nodes/edges/geometry/viewport/last selection, terminal archive and bounded corruption recovery, missing-target safe presentation and idempotent derived-edge cleanup. Synthetic viewport projection: 2,000 nodes/4,000 edges, 200 samples, p95 0.145ms on current host; not release-scale or package evidence. No new app/DMG receipt or human GUI review.

- 범위: Canvas lifecycle, revision guard, node/edge/geometry/viewport와 document·asset target 참조.
- 검증: stale/invalid no-write, archive·corrupt recovery, target 삭제 후 안전 표시, Graph 관계 영향과 process restart readback을 확인한다.
- 완료: Canvas 데이터가 함께 복구되고 Canvas 작업이 문서나 asset 소유권을 변경하지 않는다. C1–C7.

### Phase 7 — 검색과 기존 local REST (REQ-11/21)

Status: Complete — 2026-10-01 current-source evidence: task024 current-only search/projection/recovery 63/63; task025 existing REST boundary/security/lifecycle/settings 77/77; task026 desktop↔actual REST same-profile current-candidate parity plus current-source search freshness measurement. On Apple M2 Max arm64, rustc 1.94.0, release measurements: selected FTS5 desktop v2 with 10,000 documents + 5,000 asset metadata, 20 warm-ups/200 samples, p95 15.409ms (<=150ms); actual loopback REST over 10,000 current documents, 20 warm-ups/200 samples, search/read p95 12.834/7.483ms (<=300ms); canonical durable update→projection→desktop search readback on a one-document synthetic fixture, 20 warm-ups/200 samples, p95 116.095ms (<=1s). All benchmarks use synthetic fixtures; REST took 156.50s. No package receipt, Keychain credential access, clean-machine test or human GUI review.

- 범위: current-only indexed document/asset search, freshness·repair, bounded pagination 및 이미 있는 opt-in loopback REST read/search.
- 검증: create/edit/delete/restore 후 freshness, 삭제/stale fail-closed, UI/REST parity, 기존 opt-in·credential/audit/rate 경계와 release-mode local-10k 성능을 확인한다. API 추가는 금지한다.
- 완료: current 외 결과가 재노출되지 않고 기존 150ms/1초 및 p95 300ms 기준을 통과하거나, 미달 근거와 차단 조건이 수치로 기록된다. C1–C7.

### Phase 8 — Quick Capture와 Inbox (REQ-12)

- 범위: 기존 quick capture 저장·Document handoff·Inbox pending/completed 및 공통 workspace shell 연동.
- 검증: capture→durable document→Inbox 전이→restart→Home/Search readback과 기존 adapter·keyboard contract를 synthetic profile에서 확인한다.
- 완료: 저장 결과, Inbox 상태, recent/search 결과가 같은 문서를 가리킨다. 사람 GUI·다른 컴퓨터 인증은 요구하지 않는다. C1–C7.

### Phase 9 — 초기화·백업·migration (REQ-13/14)

- 범위: 기본 workspace 최초 초기화, 지원 backup/restore, schema migration과 손상·legacy·future 입력 경계.
- 검증: 문서 current/history, 첨부 bytes·association, Graph, Canvas, search를 격리 profile에서 복원 후 별도 process로 읽는다. 실패·미지원 입력이 기존 데이터를 덮지 않는지 확인한다.
- 완료: 지원 입력은 소유권·identity를 보존하고 잘못된 입력은 기존 workspace를 보존한 명시 오류를 반환한다. C1–C7.

### Phase 10 — 통합 회귀와 문서 종결

- 범위: 최초 실행→문서/첨부/Graph·Canvas/search→Quick Capture/Inbox→backup/restore→재시작 readback의 synthetic 개인 로컬 흐름과 주요 문서 상태 통일.
- 검증: focused Rust/desktop tests와 source-bound performance를 확인한다. 최신 unsigned app/DMG를 새 receipt로 만들고 같은 receipt를 지정한 local package probe의 initial/restart/preservation/REST 시나리오를 실행한다. PROJECT 요구 상태, MVP_RELEASE artifact 증거, README 진입 안내, ROADMAP 단계, SCHEDULE 순서가 서로 일치하는지 확인한다.
- 완료: end-to-end 데이터 readback과 같은 app/DMG identity의 package probe가 통과하고 문서가 같은 범위·상태를 가리킨다. MCP 제외 aggregate·다른 컴퓨터·사람 GUI·최종 RC 승인을 주장하지 않는다. C1–C7.

## 6. Risks and Decisions

| 위험 또는 결정 | 통제 |
| --- | --- |
| 과거 task/test/receipt를 최신 source 근거로 오인 | `.tasks/phase017/`과 이전 archive에 보존하고 새 phase는 자체 source/test identity로 검증 |
| 기존 uncommitted 변경과 기능 계획 범위 혼합 | 작업 전 현재 diff·관련 source를 확인하고 사용자 변경을 되돌리거나 무관 변경과 합치지 않음 |
| 기능 구현과 시각·출시 인증 범위 혼동 | 기능 route/adapter 검증만 포함; clean-machine·사람 GUI·서명·공개 RC는 유예 |
| 문서 간 상태·우선순위 분기 | 각 문서의 소유 역할대로 갱신하고 `MVP_RELEASE`는 새 artifact 생성 때만 추가 |
| 검색·조회 성능 주장에 측정 조건 누락 | source identity, host, corpus 크기, warm-up/sample과 p95를 함께 기록 |

## 7. Definition of Done

- REQ-02~14와 기존 REQ-21의 포함된 동작이 각 phase의 성공·실패·충돌·재시도 테스트를 current source에서 통과한다.
- 저장 경계를 가진 흐름은 격리 profile 및 process restart 뒤 current/history, association, projection의 durable readback이 일치한다.
- 검색/조회 SLO는 측정 조건과 결과가 기록되고, 미달은 숨기지 않고 차단 요인으로 남는다.
- 기능 결함이 없으면 불필요한 production 변경 없이 검증 evidence로 phase를 닫을 수 있다.
- 주요 문서가 같은 현재 범위·순서·요구 상태를 설명하고 artifact 증거가 정확한 source/app/DMG identity에 귀속된다.
- 완료 표현은 개인용 로컬 기능 계획 범위에 한정하며 최종 RC, clean-machine, 다른 컴퓨터, 사람 GUI, MCP 또는 유예 플랫폼 완료를 뜻하지 않는다.

## 8. Next Actions

1. Phase 8 Quick Capture와 Inbox (REQ-12)에서 기존 capture save, Document handoff, Inbox completion, keyboard/route contracts를 current-source synthetic profile로 확인한다.
2. capture→durable document→Inbox transition→restart→Home/Search readback이 같은 document를 가리키는지 확인한다. 다른 컴퓨터·사람 GUI·clean-machine 인증은 요구하지 않는다.
3. 각 phase 종료 시 요구 상태와 근거 문서를 소유 역할에 맞춰 동기화한 뒤 다음 경계로 진행한다.
