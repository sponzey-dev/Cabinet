# P2 Quick Capture and Inbox Plan

작성일: 2026-08-18  
기준 문서: `AGENTS.md`, `PROJECT.md`, `ROADMAP.md`, `README.md`, `SCHEDULE.md`  
이전 계획: `.tasks/phase009/plan.md` (P1 완료)

## 1. Goal and Scope

P2는 macOS 앱 실행 중 `⌥⌘N` 또는 상태바에서 작은 입력창을 열어 한 줄·Markdown·URL·명시적으로 붙여넣은 plain text를 일반 문서로 저장한다. 문서는 Inbox에서 정리하고 Milkdown, FTS5 검색, 재시작·backup/restore에서 같은 current identity를 사용한다.

포함:

- 전체 단축키, 상태바 메뉴, focus 가능한 capture window, main hide와 명시적 종료
- 캡처당 canonical Markdown 문서 1개, 첫 줄 제목, UTF-8 64KiB 제한과 linked origin/time/Inbox metadata
- `Cmd+Enter`, 중복 방지, 실패·close·crash 뒤 draft/operation 복구
- Document/sidebar newest-first Inbox, 처리 완료, Milkdown 열기
- durable current/search, restart·backup/restore와 package evidence

제외:

- 별도 note body, Canvas/프론트매터/UI preference를 Inbox authority로 사용
- 자동 `Cmd+C`, 선택 영역 감시, Accessibility 권한, clipboard 자동 수집·로그
- rich text/HTML/image/file capture, URL metadata fetch·preview와 외부 network 호출
- 로그인 시 자동 실행, 단축키 사용자 설정 UI, 외부 REST/MCP write
- shared server/identity, Web/iOS/Android/Windows/Linux, signing/notarization과 SaaS/협업

## 2. Current Plan Assessment

- P1 root 75개는 `.tasks/phase009`에 보관했고 이전 phase는 유지했다. P2는 selected FTS5/current 계약을 재사용한다.
- P0가 언급한 `CaptureNote`는 source에 없다. 기존 idempotent `CreateDocumentRevisionUsecase` 위에 capture metadata/recovery orchestration을 추가한다.
- document-tree group은 UI local preference라 Inbox/backup authority가 될 수 없다.
- Tauri core tray/menu capability는 있으나 shortcut/tray/capture runtime은 없다. native host가 최소권한 window lifecycle을 소유한다.
- `README.md`, `ROADMAP.md`, `PROJECT.md`, `SCHEDULE.md`의 활성 상태는 아직 P1로 남아 있다. P2 구현 evidence와 함께 P2 active/P1 completed로 고쳐야 하며 현재 완료 증거로 사용하지 않는다.

확정 요구:

- 실행 중 `⌥⌘N`/상태바가 같은 flow를 열고 main close는 hide, 상태바 `종료`만 process를 끝낸다.
- 캡처당 일반 Markdown 1개와 첫 줄 제목을 만들고 성공 후 닫거나 Milkdown으로 연다.
- Inbox는 Document/sidebar newest-first이며 explicit 처리 완료만 pending을 바꾸고 문서는 보존한다.
- explicit plain-text paste만 허용하고 empty는 거부하며 save/close 실패 draft를 보존한다.

위임된 가정:

- warm open p95 150ms, durable success p95 300ms, search p95 1초, 10k Inbox p95 300ms를 측정한다.
- `capture_origin`은 invocation 기준 `GlobalShortcut | StatusBar` enum이다. raw source-app name, clipboard content와 URL은 metadata/log에 기록하지 않는다. shortcut 충돌 시 상태바 진입은 유지한다.
- old workspace/backup에는 capture metadata가 없으므로 일반 문서로 그대로 읽고 Inbox에는 자동 분류하지 않는다.

미해결 decision gate: 없음. macOS global-shortcut dependency가 GPL/commercial 배포 또는 최소 capability를 충족하지 못하면 native integration 전에 중단하고 대체 adapter를 제안한다.

## 3. Architecture and Boundaries

```text
Global shortcut / status-bar / capture window (macOS adapter)
  -> CaptureNote command + operation identity
  -> capture lifecycle usecase
       -> existing document revision commit port
       -> CaptureMetadataRepositoryPort
       -> existing projection handoff/readback ports
  -> normal current Markdown document -> FTS5 / Milkdown

Document Inbox presenter
  -> ListInbox / CompleteInboxItem usecases
  -> current-document guard + capture metadata query port
```

- content authority는 current Markdown이다. Immutable origin/time과 mutable Inbox status만 document-linked canonical metadata와 backup에 둔다.
- Domain/usecase는 Tauri, shortcut/tray/window, clipboard, filesystem, clock와 FTS5를 모르며 모든 I/O를 port로 주입한다.
- draft가 stable operation ID를 소유한다. journal claim은 commit 전에 document ID, injected clock으로 한 번 정한 `captured_at`, origin을 저장하며 재시도·재시작에서 다시 생성하지 않는다.
- `CaptureNote`는 document/metadata durable readback과 projection handoff를 한 idempotent operation으로 조정한다. handoff까지 실패하면 `RecoveryRequired`이며 성공을 반환하지 않는다. 실제 FTS5 가시성은 완료를 막지 않는 별도 p95 1초 freshness 의무다.
- lifecycle은 `Draft -> Validating -> Claiming -> CommittingDocument -> RecordingMetadata -> SecuringProjectionHandoff -> VerifyingCanonicalReadback -> Completed`와 `Failed/Cancelled/RecoveryRequired`다. Cancel은 commit 전에만 가능하고 같은 operation retry는 document/metadata/facts를 중복 생성하지 않는다.
- Inbox는 metadata와 current catalog를 join해 deleted/stale를 제외한다. `DocumentDeleted` fan-out은 capture metadata를 idempotent하게 tombstone/정리하고 실패 시 기존 삭제 순서 안에서 `RecoveryRequired`로 재개한다. 처리 완료는 expected metadata revision을 검증하고 Markdown/history를 바꾸지 않는다.
- draft는 UTF-8 65,536 bytes 이하 임시 recovery data다. whitespace-only는 empty로 거부하고 verified completion/explicit discard 때만 제거하며 canonical backup에서 제외한다.
- quick-capture window capability는 capture/draft command와 필요한 window event만 허용한다. clipboard는 webview paste event로만 받고 native background 읽기·감시는 금지한다.
- root-owned recent shortcuts는 유지하며 Inbox query/preference로 대체하지 않는다.

## 4. Cross-Cutting Rules

- **P2-TDD**: 실패 테스트→최소 구현→정리→전체 회귀로 domain/usecase, adapter, native/UI, package evidence를 쌓는다.
- **P2-TIDY**: 필요한 동작 보존 이름·fixture·seam 정리는 별도 작은 task와 기존 테스트로 먼저 검증하고 큰 editor/shell 구조 변경을 선행 조건으로 만들지 않는다.
- **P2-BOUNDARY**: dependency는 adapter/infrastructure→port/usecase/domain 방향이며 platform type과 storage row를 내부 계약에 누출하지 않는다.
- **P2-DATA**: Markdown은 content authority, capture metadata는 document-linked authority, search는 rebuildable projection, draft는 미저장 임시 데이터로 구분한다.
- **P2-STATE**: capture와 Inbox mutation은 typed state/error, expected revision와 idempotent operation identity를 사용하고 partial success를 성공으로 반환하지 않는다.
- **P2-SECURITY-LOG**: body/draft/clipboard/URL/title/path/internal ID는 금지하고 operation/state/count/latency bucket/stable error만 기록한다.
- **P2-CONFIG**: shortcut·path·limit은 bootstrap에서 한 번 검증해 주입하고 외부 DB/service, 환경 변수와 수동 설정을 요구하지 않는다.
- **P2-UI**: keyboard-only, focus restore, VoiceOver name, reduced motion, 200% text zoom과 unsaved-draft close/discard 흐름을 검증한다.
- **P2-PERF**: warm panel p95 150ms, durable success p95 300ms, searchable p95 1초와 Inbox p95 300ms를 release fixture/sample/fingerprint와 함께 측정한다.
- **P2-DOC**: 변경 디렉터리의 `source.md`, public contract와 기준 문서를 함께 갱신하고 source/test/schema로 검증한다.

## 5. Implementation Phases

### Phase 1. Capture and Inbox Contracts

- 목표/경계: `CaptureNote`, `ListInbox`, `CompleteInboxItem`, origin/status/time/revision, journal/lifecycle/draft port를 정의하고 create/first-line title을 유지한다.
- RED/GREEN: empty/UTF-8 byte boundary/invalid origin, claim 재시도, clock/storage/handoff 실패, deleted current, stale completion revision과 raw-content log를 먼저 실패시키고 transition/orchestration을 최소 구현한다.
- 검증/완료: pre-commit cancel은 canonical write 0회, retry는 동일 document ID/time/origin과 document/metadata 1개를 유지한다. canonical current·metadata readback과 durable projection handoff 뒤 Completed이며 search 가시성은 freshness evidence로 분리한다.
- 중단/규칙: capture를 별도 document model로 만들거나 usecase가 filesystem/Tauri를 알아야 하면 중단한다. `P2-TDD`, `P2-BOUNDARY`, `P2-DATA`, `P2-STATE`, `P2-SECURITY-LOG`, `P2-DOC`.

### Phase 2. Durable Local Capture Composition

- 목표/경계: document-linked capture metadata/journal/draft의 versioned atomic local adapter, bounded Inbox index/query, backup/restore classification과 desktop capture runtime을 조립한다.
- RED/GREEN: corrupt record, transition별 crash, post-commit metadata 실패, out-of-order retry, delete fan-out 실패/재시도, restore/old backup, 10k pagination/restart를 먼저 실패시키고 atomic recovery/readback을 구현한다.
- 검증/완료: fresh install/restart/backup restore, 삭제 후 metadata 정리와 history 보존, 10k newest-first p95 300ms가 통과하며 FTS5 worker를 우회하지 않는다.
- 중단/규칙: whole document/history scan이나 UI localStorage가 Inbox authority가 되면 중단한다. `P2-TDD`, `P2-TIDY`, `P2-BOUNDARY`, `P2-DATA`, `P2-STATE`, `P2-CONFIG`, `P2-PERF`, `P2-DOC`.

### Phase 3. macOS Quick-Capture Host

- 목표/경계: native composition에 `⌥⌘N`, status bar, 별도 `quick-capture` window capability, main hide/explicit quit와 registration failure를 추가한다. app 실행 중에만 제공한다.
- RED/GREEN: shortcut collision, repeated open, multi-monitor/focus, main close, explicit quit, draft close/reopen, second-instance/event duplication과 unavailable native adapter를 먼저 실패시키고 tray/shortcut/window lifecycle을 구현한다.
- 검증/완료: 두 entry가 single window를 focus하고 main close 후에도 동작한다. capability matrix/test가 main과 quick-capture 권한을 분리하며 등록 실패는 status-bar fallback/stable message를 준다.
- 중단/규칙: native dependency의 GPL/commercial·capability gate 실패 또는 broad OS permission 요구는 구현 중단 사유다. `P2-TDD`, `P2-BOUNDARY`, `P2-STATE`, `P2-SECURITY-LOG`, `P2-CONFIG`, `P2-UI`, `P2-DOC`.

### Phase 4. Capture Window and Inbox Experience

- 목표/경계: 64KiB plain Markdown editor, explicit paste, `Cmd+Enter`, saved/open-document affordance, draft recovery/discard와 Document/sidebar Inbox list·처리 완료를 React presentation/controller에 연결한다.
- RED/GREEN: blank/oversize, paste of plain URL/text, double submit, save failure, Escape/window close, focus restoration, processed/deleted/stale item, route round-trip와 root recent shortcut invariance를 먼저 실패시키고 adapters를 연결한다.
- 검증/완료: 성공 전 draft를 보존하고 성공 후 Inbox/search에 같은 문서가 나타난다. 열기는 Milkdown을 사용하고 처리 완료는 문서를 바꾸지 않는다.
- 중단/규칙: Inbox가 새 top-level route 또는 document-tree preference authority가 되거나 UI가 domain rule을 복제하면 중단한다. `P2-TDD`, `P2-TIDY`, `P2-BOUNDARY`, `P2-DATA`, `P2-UI`, `P2-PERF`, `P2-DOC`.

### Phase 5. Release Evidence and Documentation

- 목표/경계: current fingerprint의 package/recovery/performance/accessibility 회귀 evidence와 P3 read-only 재사용 경계를 확정한다.
- RED/GREEN: stale fingerprint, package 오표시, 민감 로그, duplicate capture, 미검증 native entry, backup/source 문서 drift를 gate에서 거부한다.
- 검증/완료: Rust/TypeScript/assets, unsigned package initial/restart, 실제 shortcut/status-bar/close/quit, 200-sample latency, 10k Inbox, search, backup/restore와 diff gate가 같은 fingerprint에서 통과한다.
- 중단/규칙: automated simulation만으로 OS-wide shortcut·status-bar release를 주장하거나 P3 write/server를 P2 완료로 표시하면 중단한다. 모든 P2 규칙.

## 6. Risks and Decisions

- `CaptureNote`는 기존 document create command의 UI 별칭이 아니다. metadata와 projection까지 verified하는 application operation이며 direct create와 같은 canonical document contract를 재사용한다.
- 문서 commit 후 metadata 실패를 rollback delete로 보상하지 않는다. durable recovery가 metadata와 handoff를 완성하고 draft/operation을 보존한다.
- Inbox status는 first-line title이나 Markdown tag로 추론하지 않는다. frontmatter를 삽입해 제목·원문을 오염시키지 않는다.
- OS-wide shortcut은 app-running capability다. login item/helper process는 P2 밖이며 main-window close와 process quit를 구분한다.

## 7. Definition of Done

- [x] `CaptureNote`가 normal current Markdown, journal에 고정한 document ID/time/origin, pending Inbox metadata와 projection handoff를 idempotent하게 생성하고 partial failure를 복구한다.
- [x] empty/UTF-8 65,536-byte/Unicode/Markdown/URL/plain paste, duplicate/retry/cancel/crash/corruption과 stable safe error 계약이 통과한다.
- [x] Inbox pagination·pending/processed/restore가 current catalog와 expected metadata revision을 따르고 삭제 fan-out 재시도가 metadata를 정리하며 history를 보존한다.
- [x] draft는 save/close/crash 뒤 복원되고 verified save 또는 explicit discard 때만 삭제되며 backup canonical content로 오분류되지 않는다.
- [x] `⌥⌘N`, status bar, single capture window, main hide와 explicit quit가 macOS package에서 동작하고 shortcut conflict fallback이 있다.
- [x] capture window가 plain text만 받고 Accessibility/background clipboard 권한 없이 keyboard/focus/VoiceOver/200% zoom 기준을 통과한다.
- [x] 저장된 문서는 기존 Milkdown에서 열리고 Home/Document/Search/Graph/Canvas/Assets/Backup shell과 root recent shortcuts가 회귀하지 않는다.
- [x] canonical+metadata readback와 durable handoff p95 300ms, 별도 search freshness p95 1초, warm panel p95 150ms와 10k Inbox p95 300ms가 통과한다.
- [x] capture metadata가 backup/clean restore와 restart에서 보존되고 old workspace/backup은 migration 없이 일반 문서로 안전하게 열린다.
- [x] Product/Field logs, UI와 DTO에 body/draft/clipboard/URL/path/internal ID가 노출되지 않는다.
- [x] source indexes, capability matrix, `PROJECT.md`, `README.md`, `ROADMAP.md`, `SCHEDULE.md`와 dependency/license 표가 구현·package evidence와 동기화된다.
- [x] shared/API/MCP write, login item, rich/file capture, URL fetch, signing/notarization과 타 플랫폼이 완료로 오표시되지 않는다.

## 8. Next Actions

1. Phase 1 첫 task에서 current document create/journal/projection seam을 fixture로 고정하고 capture lifecycle의 commit-after-failure RED tests를 작성한다.
2. capture metadata와 draft가 canonical/rebuildable/temporary 중 어디에 속하는지 backup classification contract test로 고정한다.
3. native dependency를 추가하기 전 macOS shortcut/tray adapter의 license, package footprint와 least-privilege capability를 evidence로 검증한다.
