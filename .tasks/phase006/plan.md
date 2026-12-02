# Milkdown-Based Unified Markdown Editor and Viewer Plan

작성일: 2026-07-23  
기준 문서: `PROJECT.md`, `AGENTS.md`, `README.md`, `MD-RESEARCH.md`  
현재 목표: 기존 자체 React WYSIWYG editor와 Markdown viewer/presentation renderer를 Milkdown 기반 단일 문서 surface로 통합하고, Milkdown playground와 같은 raw Markdown source 확인/수정 경험은 CodeMirror 기반 원문 편집 surface로 명시적으로 동기화한다. 이 완료 기준선 위에 `[[` 입력을 감지해 현재 workspace 문서를 추천하고 선택 결과를 기존 Markdown canonical body에 안전하게 삽입하는 위키링크 자동완성을 추가한다.

## 1. Project Goal

Sponzey Cabinet의 문서 작성 화면은 현재 자체 React WYSIWYG renderer, `packages/editor`의 Markdown presentation parser, CodeMirror 기반 `원문 편집` modal이 함께 동작한다. 이 구조는 기본 문서 화면에서 문서를 보여주는 viewer와 문서를 수정하는 editor가 실제로는 다른 모델처럼 동작하게 만들고, Obsidian과 같은 자연스러운 Live Preview/WYSIWYG 경험을 제공하기 어렵다.

이번 계획의 최종 목표는 다음과 같다.

- Milkdown을 기본 문서 surface로 도입한다.
- 현재 문서 viewer와 WYSIWYG editor를 Milkdown 기반 단일 surface로 통합한다.
- 사용자는 문서를 읽는 화면과 수정하는 화면을 별도로 전환하지 않고 같은 화면에서 읽고 수정한다.
- 저장 canonical form은 계속 Markdown source string으로 유지한다.
- CodeMirror는 기본 문서 surface가 아니라 `원문 편집` surface 전용 plain text editor로 유지한다.
- `원문 편집` surface는 초기 구현에서 modal로 제공하고, 후속 디자인 요구가 확정될 때만 docked side panel로 확장한다.
- Milkdown playground처럼 원문을 보여주는 기능은 Milkdown 내부 상태를 직접 저장하거나 노출하는 기능이 아니라 같은 Markdown body를 CodeMirror source surface와 동기화하는 기능으로 구현한다.
- 첫 번째 물리적 줄에서 문서 제목을 파생하는 기존 제품 계약을 유지한다.
- Wikilink, asset reference, table, checklist, code block, blockquote, fallback source editing을 data loss 없이 지원한다.
- Milkdown/ProseMirror/Remark runtime type은 desktop presentation adapter 경계 밖으로 누출하지 않는다.
- 문서 저장, diff, restore, search, Graph projection, attachment association은 기존 usecase/storage 계약을 변경하지 않고 Markdown body 기준으로 동작한다.

이번 계획은 macOS 개인용 로컬 데스크톱 앱의 문서 작성 경험을 개선하는 작업이다. Web/iOS/Android, Windows/Linux native certification, 멀티 사용자, 서버 호스팅, SaaS, 실시간 협업, 조직/RBAC, SSO, 관리자 콘솔은 이번 계획에 포함하지 않는다.

## 2. Current Plan Assessment

이 계획은 Milkdown 기반 단일 문서 surface와 CodeMirror 기반 `원문 편집` modal 전환을 위해 작성되었고, 2026-07-23 기준 task001-task015를 통해 개발 및 자동 검증 목표를 완료했다. 완료된 계획은 다음 개발 목표를 시작하기 전 phase archive로 이동한다.

Migration 시작 당시 기준선은 다음과 같았다.

- `apps/desktop/src/react_document_authoring_workbench.ts`가 문서 작성 화면의 주 React surface를 담당한다.
- `packages/editor/src/index.ts`가 자체 `createWysiwygMarkdownPresentationModel`, WYSIWYG block parser, inline wikilink/asset parser, checklist/table patch helper, WYSIWYG/plain text sync session을 제공한다.
- `apps/desktop/src/codemirror_document_editor.ts`는 CodeMirror Markdown source editor를 mount하고 `원문 편집` modal에서 사용한다.
- 당시 자체 renderer는 React element로 heading, paragraph, checklist, table, code block, blockquote, fallback block을 직접 렌더링했다.
- 현재 viewer와 editor가 별도처럼 보이는 원인은 Markdown source에서 presentation model을 만들고, 그 모델 위에서 부분 patch를 수행하는 방식 때문이다.
- 자체 WYSIWYG가 지원하지 못하는 복잡한 Markdown block은 fallback으로 처리된다.
- `MD-RESEARCH.md`는 Milkdown을 1순위 후보로 제안한다. 이유는 Markdown-first, ProseMirror/Remark 기반, plugin-driven, custom syntax 확장 가능성, headless design fit 때문이다.

현재 완료 기준선은 다음과 같다.

- 기본 문서 화면은 Milkdown 기반 WYSIWYG/Live Preview 단일 surface다.
- CodeMirror는 명시적 `원문 편집` modal의 plain text Markdown source editor로만 사용한다.
- canonical 저장 형식은 Markdown source string이며, Milkdown/ProseMirror internal state는 저장하지 않는다.
- Milkdown edit, toolbar command, CodeMirror source edit는 하나의 `DocumentMarkdownSession` body와 revision guard로 수렴한다.
- legacy React WYSIWYG renderer는 desktop authoring default path에서 제거되었다.
- UI action catalog와 requirement evidence catalog는 Milkdown/source modal action을 현재 기준으로 분류한다.
- README, PROJECT, AGENTS, MD-RESEARCH, ROADMAP, MVP_RELEASE는 Milkdown 기반 editor path를 현재 기준으로 설명한다.

현재 구조의 강점:

- Markdown source canonical 정책이 이미 정립되어 있다.
- CodeMirror source modal이 이미 desktop adapter 경계에 격리되어 있다.
- Wikilink, asset reference, table, checklist에 대한 최소 parser/test fixture가 `packages/editor`에 존재한다.
- 저장, diff, restore, Graph projection은 editor internal state가 아니라 Markdown body를 기준으로 설계되어 있다.
- AGENTS.md가 editor runtime 경계, 설정 정책, 로그 정책, TDD 정책을 명확히 정의한다.

현재 구조의 부족한 부분:

- 자체 WYSIWYG renderer가 editor framework가 아니므로 selection, IME, keyboard shortcut, table editing, paste, undo/redo, accessibility를 안정적으로 구현하기 어렵다.
- viewer와 editor가 같은 surface처럼 보이지만 실제로는 custom presentation model과 patch 함수에 의존한다.
- Markdown round-trip을 editor framework 수준에서 보장하지 않는다.
- 복잡한 Markdown 구조를 안정적으로 확장하려면 자체 parser를 계속 키워야 한다.
- Obsidian Live Preview와 같은 cursor-local syntax reveal, Markdown-first WYSIWYG 편집 UX를 제공하기 어렵다.
- plain text source modal과 WYSIWYG surface 사이의 sync guard는 있으나 editor runtime의 transaction 모델과 직접 통합되어 있지 않다.
- 현재 계획에는 Milkdown playground에서 보이는 raw source pane의 의미가 충분히 명시되어 있지 않다. Cabinet은 raw source pane을 Milkdown의 persistence model로 취급하지 않고, 같은 Markdown body를 편집하는 CodeMirror source adapter로 취급해야 한다.

아키텍처상 위험:

- Milkdown 도입 시 ProseMirror/Milkdown type이 `packages/editor`, `packages/ui`, usecase, Rust/Tauri runtime으로 확산될 수 있다.
- Milkdown internal document state를 저장 canonical으로 오인할 수 있다.
- Milkdown serializer가 Markdown source를 재포맷하면 diff/restore 결과가 커질 수 있다.
- Wikilink와 asset reference가 parse/export 과정에서 손실되면 Graph projection과 attachment association이 깨질 수 있다.
- source modal과 Milkdown surface가 동시에 body를 수정할 때 stale transaction 충돌이 발생할 수 있다.

테스트상 위험:

- browser DOM이 필요한 Milkdown runtime 테스트와 pure unit test가 섞일 수 있다.
- 기존 `packages/editor` parser 테스트가 Milkdown 런타임 테스트로 오염될 수 있다.
- IME, paste, table editing, checklist toggle, source modal sync는 단위 테스트만으로 부족하고 DOM adapter test와 packaged smoke가 필요하다.

## 3. Architecture Direction

### 3.1 Target Architecture

Milkdown은 desktop presentation adapter에만 배치한다.

```text
Document UseCase / Storage
  input/output: Markdown body string

packages/editor
  Markdown-agnostic contracts:
    - title derivation
    - wikilink extraction
    - asset reference extraction
    - formatting command contract
    - round-trip fixtures
    - editor runtime import guard tests

apps/desktop
  React Document Workbench
    -> MilkdownDocumentSurface
      -> Milkdown runtime
      -> Cabinet Milkdown plugins
      -> onMarkdownChange(markdown, revision)
    -> CodeMirrorPlainTextModal
      -> CodeMirror runtime
      -> onMarkdownChange(markdown, revision)
```

### 3.2 Dependency Direction

- `apps/desktop` may depend on `@milkdown/*`, ProseMirror runtime, React, CodeMirror.
- `packages/editor` must not depend on `@milkdown/*`, `prosemirror-*`, DOM, React, CodeMirror runtime.
- `packages/ui` must not depend on Milkdown runtime.
- Rust crates must not depend on editor runtime.
- usecase/domain/ports must continue to receive Markdown body strings and stable IDs only.

### 3.3 Unified Surface Rule

- Milkdown surface is the default and only document viewer/editor surface.
- The previous custom React WYSIWYG block renderer must be removed from the default path after Milkdown reaches feature parity.
- The default document surface must not switch between separate viewer and editor modes.
- Read-only or fallback blocks must still render inside the Milkdown surface.
- Source editing must open the CodeMirror plain text source surface and must sync back to the same Markdown body.
- The first implementation target is `SourceSurfaceMode.ModalOpen`.
- `SourceSurfaceMode.DockedOpen` is deferred until a separate design task explicitly replaces the modal with a docked panel.
- The source surface is not a second viewer/editor mode. It is an explicit raw Markdown editing tool for users who need exact Markdown text control.
- The product UI must label the action as `원문 편집` and must not imply that Milkdown stores a separate hidden source document.

### 3.4 Canonical Data Rule

- ProseMirror document JSON is not a persistence model.
- Milkdown internal state is not a persistence model.
- Markdown string remains the only document body canonical form.
- Diff, restore, history, search, Graph projection and attachment reference extraction consume Markdown string.
- If Milkdown cannot export a Markdown string without loss, the operation must fail with a user-facing recovery path instead of saving corrupted content.

### 3.5 Raw Source Editing Strategy

- Treat Milkdown playground-style source visibility as a synchronized source editor pattern.
- Implement raw source editing through a CodeMirror-backed source surface that shares one `DocumentMarkdownSession` with the Milkdown surface.
- `DocumentMarkdownSession` must contain:
  - `documentHandle`: user-facing route/session handle, not a displayed internal document ID.
  - `currentMarkdown`: current canonical Markdown body in memory.
  - `revision`: monotonic UI revision used only for sync conflict detection.
  - `activeSurface`: `MilkdownSurface` or `CodeMirrorSourceSurface`.
  - `dirtyState`: `Clean`, `DirtyFromMilkdown`, `DirtyFromSource`, `Saving`, `SaveFailed`.
  - `lastExportStatus`: `NotRequested`, `Succeeded`, `Failed`.
- Milkdown transaction output must update `currentMarkdown` only through the adapter export contract.
- CodeMirror source text changes must update `currentMarkdown` directly, then command Milkdown to apply the new Markdown body.
- A source edit must never bypass the existing document save usecase.
- A Milkdown export failure must keep the last durable Markdown body available and must block save until the user resolves the failure through source editing or retry.
- A source surface conflict must be detected with `revision`. If Milkdown changed the body after the source surface opened, the source apply path must either merge through a tested command or reject with a user-facing conflict message.
- The source surface must show raw Markdown markers exactly. It must not render chips, hide links, or replace attachment syntax.

### 3.6 Editor Session Boundary

Allowed flow:

```text
MilkdownSurface -> exportMarkdown() -> DocumentMarkdownSession -> SaveDocumentUseCase
CodeMirrorSourceSurface -> rawMarkdownChanged() -> DocumentMarkdownSession -> MilkdownSurface.applyMarkdown()
ExternalSnapshot -> DocumentMarkdownSession.applySnapshot() -> MilkdownSurface.applyMarkdown()
```

Forbidden flow:

```text
MilkdownSurface -> Save ProseMirror JSON
CodeMirrorSourceSurface -> Write storage directly
GraphProjection -> Read Milkdown document state
DiffUseCase -> Read editor transaction history
```

## 4. Development Principles

이 계획은 AGENTS.md 기준을 우선한다.

- Layered Architecture를 지킨다.
- Clean Architecture 경계를 유지한다.
- Tidy First로 경계 정리와 기능 변경을 분리한다.
- TDD로 실패하는 테스트를 먼저 작성한다.
- 외부 설정 파일을 추가하지 않는다.
- 환경 변수나 runtime 설정으로 editor provider를 중간에 바꾸지 않는다.
- Product Log, Field Debug Log, Development Log를 구분한다.
- editor migration 중 복잡한 상태 흐름은 명시적 상태머신으로 관리한다.
- 문서 조회와 저장은 p95 300ms 사용자-facing 목표를 해치지 않도록 검증한다.

## 5. Implementation Phases

## Phase 1. Editor Boundary Tidy First

- Goal:
  - Milkdown 도입 전에 현재 자체 WYSIWYG, CodeMirror source modal, usecase/storage 경계를 명확히 분리한다.
  - 기능 변경 없이 adapter 경계와 test guard를 먼저 정리한다.
- Scope:
  - `apps/desktop/src/react_document_authoring_workbench.ts`의 editor surface 부분을 분리 가능한 component boundary로 정리한다.
  - `CodeMirrorSourceRegion`은 plain text modal 전용 boundary로 명명한다.
  - `packages/editor`의 WYSIWYG parser/helper가 runtime-independent pure logic임을 테스트로 고정한다.
  - Milkdown 도입 전에는 user-facing behavior를 변경하지 않는다.
- Required Changes:
  - `apps/desktop/src/document_editor_surface_contract.ts`를 추가한다.
  - `DocumentEditorSurfaceAdapter` interface를 desktop presentation layer에 정의한다.
  - interface는 `body`, `documentId`, `revision`, `readOnly`, callbacks를 입력으로 받고 Markdown change를 출력으로 전달한다.
  - 기존 React WYSIWYG renderer를 `ReactWysiwygDocumentSurface`로 감싼다.
  - CodeMirror source modal은 `PlainTextMarkdownSourceModal`로 분리한다.
  - `packages/editor`에는 runtime import guard test를 유지하고 Milkdown 관련 import 금지를 추가한다.
- Architecture Notes:
  - 변경 계층은 desktop adapter와 test만이다.
  - domain/usecase/Rust/Tauri 변경을 하지 않는다.
  - interface는 `apps/desktop`에 둔다. `packages/editor`에 Milkdown-ready interface를 만들지 않는다.
  - existing WYSIWYG parser는 migration 중 fallback/reference로만 사용한다.
- TDD Requirements:
  - 실패 테스트를 먼저 작성한다.
  - React workbench가 editor surface adapter를 통해 기본 surface를 렌더링하는지 테스트한다.
  - CodeMirror source modal이 기본 surface에 포함되지 않고 modal open 상태에서만 mount되는지 테스트한다.
  - `packages/editor` source에 `@milkdown`, `prosemirror`, `HTMLElement`, `EditorView` import가 없는지 테스트한다.
- Configuration Rules:
  - editor provider 선택을 환경 변수로 두지 않는다.
  - migration 중 test-only composition은 test helper에서 명시적으로 주입한다.
  - 런타임 중간에 editor provider를 변경하는 설정 API를 만들지 않는다.
- Logging Rules:
  - 기능 변경이 아니므로 Product Log를 추가하지 않는다.
  - Development Log를 추가하지 않는다.
- State Management:
  - 이 phase에서는 상태머신을 추가하지 않는다.
  - 단, 후속 phase에서 editor migration state를 정의할 수 있도록 adapter lifecycle state 이름을 문서화한다.
- Validation:
  - 관련 React workbench 테스트 통과.
  - editor runtime import guard 테스트 통과.
  - 기존 authoring smoke 테스트 통과.
- Done Criteria:
  - 기존 WYSIWYG 동작이 변하지 않는다.
  - CodeMirror source modal은 기존처럼 작동한다.
  - Milkdown 도입 준비를 위한 boundary가 생긴다.
  - 기능 변경과 정리 작업이 분리되어 리뷰 가능하다.
- Risks:
  - boundary 정리 중 실제 렌더링 구조를 바꿀 수 있다.
  - 기존 테스트 이름과 실제 의미가 어긋날 수 있으므로 테스트명을 함께 정리한다.

## Phase 2. Milkdown Dependency and Adapter Skeleton

- Goal:
  - Milkdown runtime을 desktop adapter에만 도입하고, 아직 제품 기본 surface로 사용하지 않는 skeleton adapter를 만든다.
  - Milkdown surface와 CodeMirror source surface가 공유할 `DocumentMarkdownSession` 계약을 먼저 고정한다.
- Scope:
  - `apps/desktop/package.json`에 필요한 Milkdown dependency를 추가한다.
  - `apps/desktop/src/milkdown_document_surface.ts` 또는 `.tsx`를 추가한다.
  - Milkdown mount/update/destroy lifecycle을 adapter로 감싼다.
  - Markdown input/output callback contract를 만든다.
  - `DocumentMarkdownSession` pure model과 source sync state transition을 추가한다.
  - 제품 기본 UI에는 아직 연결하지 않는다.
- Required Changes:
  - dependency 후보:
    - `@milkdown/core`
    - `@milkdown/ctx`
    - `@milkdown/prose`
    - `@milkdown/preset-commonmark`
    - `@milkdown/preset-gfm`
    - `@milkdown/theme-nord` 또는 theme 없이 custom CSS
    - 필요한 경우 `@milkdown/plugin-listener`, `@milkdown/plugin-history`, `@milkdown/plugin-clipboard`, `@milkdown/utils`
  - 정확한 package set은 설치 전 npm metadata와 Milkdown 7.x 공식 guide를 확인해 lockfile에 고정한다.
  - `MilkdownDocumentSurfaceOptions`를 정의한다.
  - `DocumentMarkdownSession`을 desktop adapter 내부의 pure TypeScript module로 정의한다.
  - `DocumentMarkdownSession`은 Milkdown type, CodeMirror type, React type, DOM type을 import하지 않는다.
  - session input:
    - initial Markdown body.
    - initial UI revision.
    - source surface mode.
  - session output:
    - next Markdown body.
    - next UI revision.
    - sync command: `ApplyToMilkdown`, `ApplyToSource`, `BlockSave`, `Noop`.
    - stable error code.
  - mount lifecycle:
    - `Idle -> Mounting -> Ready -> Updating -> Destroyed`
    - 실패 시 `Failed`
  - `onMarkdownChange(nextMarkdown, source, revision)` callback을 제공한다.
  - external body update는 editor가 준비된 뒤 명시적 command로 적용한다.
- Architecture Notes:
  - Milkdown import는 `apps/desktop/src/milkdown_*` 파일에만 허용한다.
  - React workbench는 adapter interface만 알고 Milkdown type을 알지 않는다.
  - `packages/editor`와 Rust crates는 변경하지 않는다.
  - `DocumentMarkdownSession`은 desktop adapter layer에 위치하지만 pure state module로 유지한다.
  - source sync는 UI presentation state이며 domain/usecase state가 아니다.
- TDD Requirements:
  - Milkdown adapter source import boundary test를 먼저 작성한다.
  - adapter lifecycle test를 작성한다.
  - `DocumentMarkdownSession` pure state transition test를 작성한다.
  - mount/destroy가 중복 호출되어도 leaked instance가 남지 않는지 테스트한다.
  - external Markdown update가 `onMarkdownChange` loop를 만들지 않는지 테스트한다.
  - Milkdown change after source modal open produces a revision conflict instead of silently overwriting source text.
  - CodeMirror source change produces an `ApplyToMilkdown` command and increments UI revision.
- Configuration Rules:
  - Milkdown enable flag를 환경 변수로 만들지 않는다.
  - test에서는 adapter factory를 명시적 인자로 주입한다.
  - 제품 기본 path로 연결하지 않으므로 사용자 설정 화면도 만들지 않는다.
- Logging Rules:
  - Product Log 없음.
  - adapter mount failure는 user-facing error presenter로 전달할 안정적 error code를 준비한다.
  - Development Log를 추가하는 변경은 test-only logger double로 검증하고 production 기본 빌드에는 포함하지 않는다.
- State Management:
  - `MilkdownAdapterLifecycleState`를 명시한다.
  - `DocumentMarkdownSessionState`를 명시한다.
  - 전이:
    - `Idle + MountRequested -> Mounting`
    - `Mounting + MountSucceeded -> Ready`
    - `Mounting + MountFailed -> Failed`
    - `Ready + ExternalBodyReceived -> Updating`
    - `Updating + UpdateApplied -> Ready`
    - `Ready + DestroyRequested -> Destroyed`
    - `Failed + DestroyRequested -> Destroyed`
    - `Clean + MilkdownMarkdownChanged -> DirtyFromMilkdown`
    - `Clean + SourceMarkdownChanged -> DirtyFromSource`
    - `DirtyFromMilkdown + SourceSurfaceOpened -> SourceOpenWithRevision`
    - `SourceOpenWithRevision + MilkdownMarkdownChanged -> SourceConflict`
    - `SourceOpenWithRevision + SourceMarkdownChanged -> DirtyFromSource`
    - `DirtyFromSource + SaveRequested -> Saving`
    - `DirtyFromMilkdown + SaveRequested -> Saving`
    - `Saving + SaveSucceeded -> Clean`
    - `Saving + SaveFailed -> SaveFailed`
- Validation:
  - Node test로 adapter source contract와 lifecycle pure state test를 검증한다.
  - source sync state test가 stale source overwrite를 차단하는지 검증한다.
  - `npm install` 또는 lockfile update 후 package integrity를 확인한다.
- Done Criteria:
  - Milkdown dependency가 desktop app에만 추가된다.
  - adapter skeleton이 존재한다.
  - raw Markdown source editing의 의미가 CodeMirror-backed synchronized source surface로 고정된다.
  - 제품 UI 동작은 아직 변경되지 않는다.
  - import boundary가 테스트로 보호된다.
- Risks:
  - Milkdown package 조합이 과도하게 커질 수 있다.
  - Tauri build에서 ESM/CSS asset bundling 문제가 발생할 수 있다.

## Phase 3. Markdown Round-Trip Fixture Gate

- Goal:
  - Milkdown을 제품 surface로 쓰기 전에 Cabinet Markdown fixture가 손실 없이 round-trip되는지 검증한다.
- Scope:
  - Markdown input -> Milkdown editor state -> Markdown output을 검증한다.
  - Markdown input -> CodeMirror source surface -> session -> Milkdown apply path를 검증한다.
  - 아직 UI에 연결하지 않는다.
  - unsupported syntax는 저장 전 손실 여부를 감지한다.
- Required Changes:
  - `apps/desktop/tests/milkdown_markdown_roundtrip_tests.ts` 추가.
  - `apps/desktop/tests/document_markdown_session_tests.ts`에 source sync fixture를 추가한다.
  - fixture 목록:
    - empty document
    - Korean first-line title
    - `# 제목`
    - plain first-line title
    - paragraphs
    - ordered list
    - unordered list
    - checklist checked/unchecked
    - nested list
    - GFM table
    - table alignment
    - fenced code block
    - blockquote
    - Markdown link
    - wikilink
    - wikilink alias
    - asset reference
    - raw HTML
    - malformed Markdown
    - long line
    - Unicode and composed Korean
  - semantic equality helper를 작성한다.
  - exact equality가 불가능한 fixture는 허용 가능한 normalization rule과 diff/restore 영향 평가를 같은 test case에 명시한다.
  - raw source exact preservation fixture를 별도로 둔다.
  - source surface에서 수정한 원문은 사용자가 입력한 Markdown marker를 유지해야 한다.
- Architecture Notes:
  - round-trip helper가 Milkdown runtime을 쓰면 `apps/desktop` test support에 둔다.
  - `packages/editor`에는 fixture data와 editor-independent assertion helper만 둘 수 있다.
  - Markdown normalization은 diff/restore에 영향을 주므로 보수적으로 정의한다.
- TDD Requirements:
  - Milkdown adapter 구현 전 실패하는 round-trip tests를 먼저 작성한다.
  - Wikilink와 asset reference는 손실되면 실패해야 한다.
  - table alignment row가 사라지면 실패해야 한다.
  - first-line title source가 바뀌면 실패해야 한다.
  - source surface edit 후 Milkdown export가 semantic equality를 만족하지 못하면 실패해야 한다.
  - CodeMirror source text가 hidden WYSIWYG rendering으로 바뀌면 실패해야 한다.
- Configuration Rules:
  - test fixture path를 외부 config로 받지 않는다.
  - fixture는 repository test source에 둔다.
- Logging Rules:
  - Product Log 없음.
  - 실패 분석은 test output으로만 한다.
- State Management:
  - round-trip 자체에는 상태머신이 필요 없다.
- Validation:
  - 모든 round-trip fixture 통과.
  - 실패 fixture는 explicit unsupported list에 기록하고 제품 기본 전환 전에 해결한다.
- Done Criteria:
  - Milkdown이 Cabinet 핵심 Markdown을 손실 없이 처리할 수 있음이 테스트로 증명된다.
  - 허용 normalization rule이 문서화된다.
  - raw source surface의 exact marker visibility와 sync path가 테스트로 증명된다.
  - unsupported syntax는 fallback/source edit policy에 연결된다.
- Risks:
  - Milkdown serializer가 Markdown을 재포맷하여 diff noise를 만들 수 있다.
  - exact round-trip 요구가 너무 엄격하면 Milkdown 채택이 지연될 수 있으므로 semantic equality와 source-preservation 기준을 분리해야 한다.

## Phase 4. Cabinet Syntax Plugins for Milkdown

- Goal:
  - Milkdown surface 안에서 Cabinet 전용 Wikilink와 asset reference를 안전한 chip으로 표시하고 Markdown source로 보존한다.
- Scope:
  - Wikilink plugin.
  - Asset reference plugin.
  - fallback source edit plugin.
  - link/asset click action bridge.
- Required Changes:
  - `apps/desktop/src/milkdown_cabinet_wikilink_plugin.ts`
  - `apps/desktop/src/milkdown_cabinet_asset_plugin.ts`
  - `apps/desktop/src/milkdown_cabinet_fallback_plugin.ts`
  - Wikilink display:
    - `[[Target Document]]` -> resolved label chip.
    - `[[Target Document|Alias]]` -> alias chip.
    - unresolved link -> unresolved visual state.
  - Asset display:
    - `![[asset:asset-id|Label]]` -> attachment chip.
    - asset ID는 일반 UI label로 노출하지 않는다.
    - missing asset -> missing visual state.
  - chip actions:
    - open linked document
    - open asset preview
    - edit from source
  - serializer:
    - chip은 original Markdown syntax로 다시 serialize한다.
    - source range 또는 payload가 불확실하면 save를 막고 source edit fallback을 제공한다.
- Architecture Notes:
  - resolver 결과는 presentation display reference만 사용한다.
  - 실제 document open, asset open은 callbacks를 통해 desktop controller로 전달한다.
  - plugins must not call Tauri commands directly.
  - plugins must not query filesystem, network, DB or environment.
- TDD Requirements:
  - Wikilink chip render contract test.
  - Wikilink alias round-trip test.
  - Asset reference chip render contract test.
  - Missing asset/display fallback test.
  - Internal ID exposure audit test.
  - Source edit fallback test.
- Configuration Rules:
  - custom syntax plugin enablement은 항상 enabled로 둔다.
  - external config로 syntax를 바꾸지 않는다.
- Logging Rules:
  - Product Log는 plugin click에 남기지 않는다.
  - plugin parse failure는 기본 운영 로그가 아니라 user-facing fallback으로 처리한다.
  - repeated parse failure가 저장 불가로 이어질 경우 stable error code를 presenter에 전달한다.
- State Management:
  - chip resolution state:
    - `Unresolved -> Resolving -> Resolved`
    - `Resolving -> Missing`
    - `Resolving -> Failed`
  - 이 상태는 UI presentation state이며 usecase state가 아니다.
  - 실패 시 source edit fallback을 제공한다.
- Validation:
  - user-facing markup에 document ID, asset ID, version ID, file path가 노출되지 않는다.
  - Markdown source에는 stable asset identity가 보존된다.
  - Graph projection extraction과 editor plugin parse rule이 같은 fixture를 통과한다.
- Done Criteria:
  - Milkdown에서 Cabinet 전용 reference가 안전한 chip으로 보인다.
  - 저장 Markdown에는 원래 syntax가 보존된다.
  - chip action이 controller callback으로 연결된다.
- Risks:
  - ProseMirror node view와 Markdown serializer가 불일치할 수 있다.
  - asset ID hiding과 source preservation 요구가 충돌할 수 있다. 일반 UI에는 숨기되 source modal에는 Markdown source로 표시한다.

## Phase 5. Milkdown Unified Surface Integration

- Goal:
  - 기본 문서 화면의 viewer/editor를 Milkdown surface 하나로 통합한다.
  - `원문 편집`은 Milkdown playground와 같은 raw source 확인/수정 요구를 CodeMirror source modal로 충족한다.
- Scope:
  - `react_document_authoring_workbench.ts`에서 custom WYSIWYG block renderer default path를 Milkdown adapter로 교체한다.
  - 문서 본문 display와 editing이 Milkdown surface 하나에서 동작하게 한다.
  - `원문 편집` modal은 `CodeMirrorSourceSurface`로 유지하고 `DocumentMarkdownSession`에 연결한다.
  - 기존 toolbar command는 Milkdown command bridge로 연결한다.
- Required Changes:
  - `MilkdownDocumentSurface` React component 추가 또는 adapter mount component 추가.
  - `document-editor-surface` class/style을 Milkdown 기준으로 정리한다.
  - formatting command bridge:
    - heading
    - bold
    - italic
    - link
    - list
    - checklist
    - table
  - `onBodyChange`는 Milkdown markdown export 결과만 전달한다.
  - external `snapshot.body` 변경 시 Milkdown surface를 update한다.
  - source modal에서 수정한 body가 Milkdown surface로 즉시 반영된다.
  - Milkdown에서 수정한 body가 source modal을 열 때 최신 raw Markdown으로 표시된다.
  - source modal open 중 Milkdown change가 발생하면 revision conflict로 막고 사용자가 다시 열도록 안내한다.
  - Milkdown save/export failure 시 user-facing recovery banner를 표시한다.
- Architecture Notes:
  - React workbench는 Milkdown concrete type을 직접 조작하지 않고 adapter ref/contract로 명령을 보낸다.
  - CodeMirror source modal은 계속 separate adapter다.
  - 저장 controller와 Tauri transport는 변경하지 않는다.
  - existing `createWysiwygMarkdownPresentationModel`은 default path에서 제거한다.
- TDD Requirements:
  - 기본 document surface가 `data-editor-surface="milkdown"`을 렌더링하는 테스트.
  - default markup에 legacy `data-wysiwyg-block`이 나오지 않는 테스트.
  - plain text modal open 상태에서만 CodeMirror host가 mount되는 테스트.
  - Milkdown change -> `onBodyChange(markdown)` callback 테스트.
  - source modal change -> Milkdown surface update 테스트.
  - Milkdown change -> source modal open -> latest raw Markdown visible 테스트.
  - source modal opened at old revision -> Milkdown changed -> source apply rejected 테스트.
  - toolbar command -> Milkdown command bridge 테스트.
  - legacy source/split/preview wording regression test 유지.
- Configuration Rules:
  - user setting 없이 Milkdown이 기본 surface다.
  - fallback provider switching UI를 만들지 않는다.
  - test-only fake adapter는 명시적 factory injection으로만 사용한다.
- Logging Rules:
  - Product Log:
    - `document.editor.export_failed`는 저장을 막을 정도의 실패에만 사용한다.
    - 문서 본문, Markdown source, file path는 기록하지 않는다.
  - Field Debug Log:
    - 기본 비활성.
    - editor lifecycle, plugin parse status, fixture hash 정도만 허용한다.
  - Development Log:
    - local test에서만 사용한다.
- State Management:
  - Unified editor state:
    - `Idle`
    - `LoadingDocument`
    - `Editing`
    - `ApplyingExternalMarkdown`
    - `ExportingMarkdown`
    - `ExportFailed`
    - `SourceModalOpen`
    - `SourceConflict`
    - `Recovering`
  - 전이 조건:
    - `Editing + SourceModalOpened -> SourceModalOpen`
    - `SourceModalOpen + SourceChanged -> ApplyingExternalMarkdown`
    - `ApplyingExternalMarkdown + Applied -> Editing`
    - `SourceModalOpen + MilkdownChanged -> SourceConflict`
    - `SourceConflict + SourceModalClosed -> Editing`
    - `Editing + SaveRequested -> ExportingMarkdown`
    - `ExportingMarkdown + ExportSucceeded -> Editing`
    - `ExportingMarkdown + ExportFailed -> ExportFailed`
  - `ExportFailed`는 저장 성공으로 표시하지 않는다.
- Validation:
  - document authoring React tests 통과.
  - packaged UI smoke에서 문서 작성/수정/저장 확인.
  - title derivation이 기존과 동일.
  - Graph projection refresh가 기존과 동일.
  - attachment panel과 reference chip action이 기존과 동일.
- Done Criteria:
  - default 문서 화면은 Milkdown surface 하나로 읽기와 수정을 수행한다.
  - 기존 custom React WYSIWYG renderer가 default path에서 제거된다.
  - CodeMirror source modal은 유지된다.
  - CodeMirror source modal은 Milkdown playground-style raw source control을 제공한다.
  - 저장 body는 Markdown source다.
- Risks:
  - Milkdown CSS가 Penpot 20260721 design과 충돌할 수 있다.
  - IME와 Korean input 테스트가 부족하면 실제 편집감이 나쁠 수 있다.

## Phase 6. Remove Legacy Viewer/Editor Split

- Goal:
  - 기존 자체 viewer/editor 분리 흔적과 dead code를 제거하고 Milkdown 단일 surface를 공식 기준으로 고정한다.
- Scope:
  - legacy `renderWysiwygBlock`, `renderWysiwygInlineNode`, custom checklist/table patch helper default usage 제거.
  - `packages/editor`의 WYSIWYG presentation model은 migration support가 끝나면 제거하거나 compatibility fixture로 축소한다.
  - 테스트 이름과 문서에서 legacy 표현을 정리한다.
- Required Changes:
  - `react_document_authoring_workbench.ts`에서 legacy renderer 함수 제거.
  - legacy tests를 Milkdown tests로 치환.
  - `README.md`, `PROJECT.md`, `AGENTS.md`, `MD-RESEARCH.md`를 현재 구현 기준으로 업데이트.
  - release evidence catalog에서 Milkdown editor evidence를 추가한다.
  - UI action inventory에서 legacy WYSIWYG action을 제거하고 Milkdown command action을 등록한다.
- Architecture Notes:
  - 제거 작업은 Tidy First 성격으로 기능 변경과 분리한다.
  - `packages/editor`에 남길 것은 editor-runtime-independent Markdown helper뿐이다.
  - Milkdown migration 후에도 usecase/storage 계약은 변경하지 않는다.
- TDD Requirements:
  - source scan test:
    - default path에 `createWysiwygMarkdownPresentationModel` import가 없어야 한다.
    - default path에 `data-wysiwyg-block`이 없어야 한다.
    - `packages/editor`에 `@milkdown` import가 없어야 한다.
  - release evidence mapping test.
  - UI exposure audit test.
- Configuration Rules:
  - legacy editor fallback을 hidden config로 유지하지 않는다.
  - rollback은 Git history와 explicit branch로 처리하고 runtime hidden switch로 처리하지 않는다.
- Logging Rules:
  - Product Log 변경 없음.
  - legacy removal 자체는 로그 대상이 아니다.
- State Management:
  - legacy WYSIWYG patch state 제거.
  - Milkdown unified editor state만 유지.
- Validation:
  - full related Node tests.
  - selected Rust tests for document save/read/diff/restore unaffected.
  - manual desktop launch.
- Done Criteria:
  - 사용자-facing 문서 surface는 Milkdown 하나다.
  - viewer/editor split 표현이 사라진다.
  - 문서와 tests가 새 구조를 반영한다.
- Risks:
  - 기존 pure parser가 Graph/link extraction에도 쓰이고 있다면 잘못 제거할 수 있다. 제거 전 `rg`로 호출자를 확인한다.

## Phase 7. Packaged App Verification and Release Evidence

- Goal:
  - Milkdown 기반 단일 문서 surface가 실제 Tauri packaged app에서 동작함을 검증한다.
- Scope:
  - development app run.
  - packaged app smoke.
  - visual/accessibility evidence.
  - performance benchmark.
- Required Changes:
  - packaged UI smoke에 다음 흐름을 추가한다.
    - 앱 시작.
    - 최근 문서 열기.
    - Milkdown surface visible 확인.
    - 한글 제목 수정.
    - checklist toggle.
    - table cell edit.
    - wikilink chip 표시.
    - asset reference chip 표시.
    - 원문 편집 modal 열기.
    - CodeMirror에서 source 수정.
    - Milkdown surface sync 확인.
    - 저장.
    - 앱 재시작.
    - durable readback 확인.
  - visual evidence collector가 Milkdown surface를 캡처하도록 갱신한다.
  - accessibility evidence collector가 editor label, toolbar, chip focus path를 검증하도록 갱신한다.
- Architecture Notes:
  - packaged smoke는 adapter/runtime integration 검증이다.
  - domain/usecase logic 검증을 중복하지 않는다.
- TDD Requirements:
  - smoke contract test를 먼저 작성한다.
  - visual evidence contract test를 먼저 작성한다.
  - accessibility measurement contract test를 먼저 작성한다.
- Configuration Rules:
  - packaged smoke가 외부 서버, 외부 DB, Git CLI, 수동 env var에 의존하지 않아야 한다.
  - test workspace는 자동 생성한다.
- Logging Rules:
  - Product Log:
    - editor export failure, save failure, restore conflict 같은 사용자 영향 이벤트만 기록.
  - Field Debug Log:
    - smoke에서는 기본 비활성.
  - Development Log:
    - test harness 내부에만 허용.
- State Management:
  - smoke에서 unified editor state 전이를 관찰 가능 evidence로 남긴다.
  - 내부 ID나 body content는 evidence에 남기지 않는다.
- Validation:
  - `node --experimental-strip-types --test apps/desktop/tests/*.ts` 중 관련 테스트 통과.
  - `cargo test --workspace` 또는 문서 저장/조회/복원 관련 selected Rust tests 통과.
  - `scripts/run_desktop_app.sh`로 개발 앱이 실행됨.
  - packaged app smoke는 release 직전 필수 gate로 실행.
- Done Criteria:
  - 사용자가 실제 앱에서 Milkdown 기반 단일 문서 surface를 확인할 수 있다.
  - 저장/재시작 후 내용이 보존된다.
  - source modal과 Milkdown surface가 같은 Markdown body를 공유한다.
  - evidence catalog가 현재 구현을 정확히 설명한다.
- Risks:
  - Milkdown bundling이 packaged app에서 깨질 수 있다.
  - CSS/font/loading timing 때문에 smoke가 flaky할 수 있다.

## 6. TDD Strategy

TDD 순서는 모든 phase에서 다음을 따른다.

1. 실패하는 테스트를 먼저 작성한다.
2. 테스트를 통과하는 최소 구현을 작성한다.
3. 중복과 구조 문제를 정리한다.
4. 관련 테스트를 다시 실행한다.
5. affected dependency graph가 문서 저장, Graph projection, attachment association, route shell을 포함하면 해당 영역의 regression test를 실행한다.

필수 테스트 그룹:

- Import boundary tests:
  - Milkdown runtime import는 `apps/desktop` adapter에만 존재한다.
  - `packages/editor`, `packages/ui`, Rust crates에는 Milkdown/ProseMirror runtime import가 없다.
- Round-trip tests:
  - Markdown fixture가 Milkdown import/export에서 손실되지 않는다.
- Surface integration tests:
  - default document surface is Milkdown.
  - viewer/editor split이 없다.
  - plain text source surface is CodeMirror only.
  - source surface is opened only by explicit `원문 편집` action.
- Cabinet syntax tests:
  - wikilink chip.
  - wikilink alias.
  - asset reference chip.
  - missing reference fallback.
  - internal ID hiding.
- Sync tests:
  - Milkdown edit -> Markdown body.
  - CodeMirror source edit -> Milkdown update.
  - Milkdown edit -> source open -> latest raw Markdown visible.
  - stale source revision -> apply rejected.
  - external snapshot body update -> Milkdown update.
  - stale transaction/export failure handling.
- Persistence tests:
  - save uses Markdown body.
  - restart reads same body.
  - diff uses Markdown body.
  - restore writes new Markdown version.
- Performance tests:
  - standard fixture initial render.
  - edit latency.
  - markdown export.
  - source modal sync.

## 7. Configuration and Runtime Environment Policy

- Milkdown 도입은 외부 설정 파일에 의존하지 않는다.
- 사용자가 설정 파일을 직접 편집해야 editor가 동작하는 구조를 만들지 않는다.
- editor provider를 환경 변수로 바꾸지 않는다.
- 프로세스 중간에 editor provider, plugin set, parser option을 동적으로 재설정하는 기능을 만들지 않는다.
- Milkdown plugin set은 composition root에서 고정된 adapter construction으로 구성한다.
- 테스트에서 alternate adapter를 사용하는 test case는 명시적 factory 인자로 adapter를 주입한다.
- 로컬 기본 실행은 외부 서버, 외부 DB, Git CLI, Node.js 수동 설치를 요구하지 않아야 한다.
- npm dependency 설치는 개발/build 단계의 의존성이지 사용자 runtime 설정이 아니다.

허용:

```text
createDocumentWorkbench({
  editorSurfaceFactory: createMilkdownDocumentSurfaceFactory(),
  sourceEditorFactory: createCodeMirrorSourceEditorFactory(),
})
```

금지:

```text
if (process.env.EDITOR === "milkdown") ...
window.__setEditorProvider("legacy")
localStorage.setItem("editor-runtime", "legacy")
```

## 8. Logging Strategy

### Product Log

목적:

- 사용자 영향이 있는 editor 저장/export 실패를 추적한다.

허용:

- stable event name.
- masked workspace/document identity.
- error code.
- retryable 여부.
- duration bucket.

금지:

- Markdown body.
- selected text.
- diff hunk.
- file path.
- asset raw name/path.
- ProseMirror document dump.
- Milkdown transaction dump.

예시:

```text
WARN document.editor.export_failed correlation_id=... document=masked:... error_code=EDITOR_MARKDOWN_EXPORT_FAILED retryable=false
INFO document.editor.source_modal_opened correlation_id=... document=masked:...
```

### Field Debug Log

목적:

- 특정 사용자 환경에서 editor integration 문제를 제한적으로 확인한다.

허용:

- plugin status.
- fixture hash.
- lifecycle state.
- transaction count.
- export duration bucket.

금지:

- Markdown source.
- editor JSON.
- chip payload raw value.
- file path.

활성화:

- 기본 비활성.
- 범위와 만료 시간을 지정한 명시적 debug mode에서만 활성화한다.
- 현재 phase에서는 debug activation UI를 만들지 않는다.

### Development Log

목적:

- local test와 adapter 개발 중 문제를 확인한다.

허용:

- fake adapter call summary.
- fixture name.
- lifecycle transition.

금지:

- production default bundle에서 기본 활성화.
- 실제 사용자 문서 내용.

## 9. State Machine Strategy

Milkdown migration에는 두 종류의 상태를 명시한다.

### 9.1 Adapter Lifecycle State

States:

- `Idle`
- `Mounting`
- `Ready`
- `UpdatingFromExternalMarkdown`
- `ExportingMarkdown`
- `Failed`
- `Destroyed`

Events:

- `MountRequested`
- `MountSucceeded`
- `MountFailed`
- `ExternalMarkdownReceived`
- `ExternalMarkdownApplied`
- `ExportRequested`
- `ExportSucceeded`
- `ExportFailed`
- `DestroyRequested`

Failure States:

- `Failed`

Terminal States:

- `Destroyed`

Rules:

- `Destroyed` 이후에는 update/export를 수행하지 않는다.
- `Mounting` 중 external update가 들어오면 queue하거나 latest body만 보존한다.
- `ExportFailed`는 저장 성공으로 표시하지 않는다.
- adapter state transition은 테스트 가능해야 한다.

### 9.2 Unified Editor Interaction State

States:

- `ViewingEditing`
- `SourceModalOpen`
- `SourceConflict`
- `ApplyingSourceChange`
- `Saving`
- `SaveFailed`
- `Recovering`

Events:

- `MilkdownChanged`
- `SourceModalOpened`
- `SourceMarkdownChanged`
- `SourceModalClosed`
- `SourceApplyRejected`
- `SaveRequested`
- `SaveSucceeded`
- `SaveFailed`
- `RecoveryRequested`
- `RecoveryCompleted`

Rules:

- 기본 상태는 `ViewingEditing`이다. 별도 viewer mode와 editor mode를 만들지 않는다.
- `SourceModalOpen`에서도 canonical body는 하나다.
- source modal 변경은 revision guard를 통과한 뒤 즉시 Milkdown surface로 전달된다.
- source modal open 이후 Milkdown surface가 먼저 body를 변경하면 source apply는 `SourceConflict`로 전이하고 저장을 수행하지 않는다.
- `SaveFailed`는 기존 durable body를 보존하고 user-facing recovery action을 제공한다.

## 10. Dependency and Boundary Rules

- `@milkdown/*` imports are allowed only in:
  - `apps/desktop/src/milkdown_*`
  - `apps/desktop/tests/*milkdown*`
- `prosemirror-*` imports are allowed only in:
  - Milkdown adapter/plugin implementation files.
  - Milkdown-specific tests.
- `@codemirror/*` imports remain allowed only in:
  - `apps/desktop/src/codemirror_document_editor.ts`
  - CodeMirror-specific tests.
- `packages/editor` must remain editor-runtime-independent.
- `packages/editor` may keep Markdown helper functions and fixtures.
- `packages/editor` must not know Milkdown lifecycle or ProseMirror schema.
- Rust crates must receive Markdown body strings only.
- Tauri commands must not expose editor runtime state.

Review rejection conditions:

- usecase imports Milkdown/ProseMirror type.
- storage saves ProseMirror JSON.
- Graph projection reads editor state instead of Markdown body.
- source modal hides Markdown markers.
- default document surface uses separate viewer mode.
- source surface writes storage directly.
- source surface and Milkdown surface keep separate unsynchronized Markdown bodies.
- hidden runtime setting toggles legacy editor.

## 11. Risk and Mitigation

### Risk 1. Markdown Round-Trip Loss

- Problem:
  - Milkdown import/export may normalize or rewrite Markdown in a way that changes diff/restore behavior.
- Mitigation:
  - fixture-based exact and semantic round-trip tests.
  - unsupported syntax save blocker.
  - source edit fallback.
  - source surface exact marker visibility tests.

### Risk 1A. Source Surface Misinterpreted as Milkdown Persistence

- Problem:
  - Milkdown playground displays raw Markdown source, but product code may incorrectly treat that as Milkdown's canonical storage model.
- Mitigation:
  - Document `DocumentMarkdownSession` as the only UI-level sync model.
  - Keep canonical persistence as Markdown string from save usecase.
  - Add review rejection for saving ProseMirror JSON or source surface direct writes.
  - Add tests for Milkdown -> session -> source and source -> session -> Milkdown sync.

### Risk 2. Cabinet Syntax Loss

- Problem:
  - `[[...]]` and `![[asset:...]]` are not standard Markdown.
- Mitigation:
  - custom plugin.
  - source payload preservation.
  - internal ID exposure audit.

### Risk 3. Runtime Boundary Pollution

- Problem:
  - Milkdown/ProseMirror types may spread into common packages.
- Mitigation:
  - import guard tests.
  - adapter-only file naming.
  - review checklist.

### Risk 4. Bundle and Tauri Build Failure

- Problem:
  - Milkdown ESM/CSS dependencies may fail during desktop asset build or Tauri package.
- Mitigation:
  - adapter skeleton phase before product integration.
  - packaged smoke before default switch.
  - CSS imports controlled in desktop asset build.

### Risk 5. Korean IME and Editing Quality

- Problem:
  - WYSIWYG editors can mishandle Korean composition, selection and undo.
- Mitigation:
  - manual Korean editing smoke.
  - automated input tests where possible.
  - packaged UI smoke with Korean title/body.

### Risk 6. Performance Regression

- Problem:
  - Milkdown rendering/export may exceed p95 300ms on standard documents.
- Mitigation:
  - benchmark fixture.
  - bounded update.
  - delayed export only when safe.

### Risk 7. Legacy Test Drift

- Problem:
  - old WYSIWYG tests may pass but no longer describe the product.
- Mitigation:
  - rename tests during Tidy First.
  - source scan for stale wording.
  - release evidence mapping update.

## 12. Review Checklist

Before accepting Milkdown migration changes, verify:

- [ ] Milkdown runtime is imported only in desktop adapter files.
- [ ] ProseMirror JSON is not stored as document body.
- [ ] Markdown string remains canonical.
- [ ] Default document surface is Milkdown and unified viewer/editor.
- [ ] CodeMirror remains the plain text source surface implementation.
- [ ] Source modal shows raw Markdown markers.
- [ ] Source modal is implemented as CodeMirror-backed synchronized source surface, not as a separate persistence path.
- [ ] Milkdown playground-style raw source behavior is represented by tested session sync, not by hidden runtime state.
- [ ] Stale source edits are rejected or merged through a tested command before save.
- [ ] Wikilink and asset references round-trip without loss.
- [ ] General UI does not expose document ID, asset ID, version ID, snapshot path or Git terms.
- [ ] First-line title derivation is unchanged.
- [ ] Save, diff, restore, Graph projection still consume Markdown body.
- [ ] No environment variable or hidden runtime setting selects editor provider.
- [ ] Product logs do not contain Markdown body or editor internal dumps.
- [ ] Field Debug logs are disabled by default.
- [ ] Complex editor lifecycle transitions are tested as explicit states.
- [ ] Tidy First changes and functional Milkdown changes are reviewable separately.
- [ ] Packaged app smoke validates actual user-visible behavior.

## 13. Definition of Done

The plan is complete when all of the following are true:

- Milkdown is the default document surface.
- The default document surface unifies viewer and editor behavior.
- Existing custom React WYSIWYG renderer is removed from the default path.
- CodeMirror source surface remains available and plain text.
- Milkdown edits update the canonical Markdown body.
- Source modal edits update the Milkdown surface.
- Source modal opens with the latest Markdown exported from the current editor session.
- Stale source modal edits cannot overwrite newer Milkdown changes silently.
- Wikilink, asset reference, checklist, table, code block, blockquote and fallback blocks are supported without data loss.
- Save/restart preserves the same Markdown body.
- Diff/restore behavior remains Markdown body based.
- Graph projection updates from Markdown links remain correct.
- All related Node tests pass.
- Relevant Rust persistence/usecase tests pass.
- Desktop development app launches.
- Packaged UI smoke passes before release claim.
- README, PROJECT, AGENTS, MD-RESEARCH and evidence catalog describe Milkdown accurately.

## 14. Prohibited Implementation Patterns

- Do not save Milkdown or ProseMirror JSON as canonical document body.
- Do not remove CodeMirror plain text source modal.
- Do not hide Markdown markers in the source modal.
- Do not describe or implement Milkdown raw source visibility as a separate canonical storage model.
- Do not let CodeMirror source surface save directly to storage.
- Do not keep independent Milkdown and CodeMirror document bodies without `DocumentMarkdownSession` revision guard.
- Do not create separate viewer mode and editor mode for the default document surface.
- Do not import Milkdown/ProseMirror into domain, usecase, ports, Rust crates, `packages/editor` or `packages/ui`.
- Do not rely on environment variables to switch editor runtime.
- Do not add external config files for editor behavior.
- Do not log Markdown body, selected text, editor JSON or raw file paths.
- Do not treat unsupported Markdown parse as successful save.
- Do not expose internal IDs in chips or normal UI.
- Do not break first-line title derivation.
- Do not implement custom syntax only visually without serializer tests.
- Do not leave legacy WYSIWYG renderer active in default path after Milkdown integration.

## 15. Next Actions

1. Treat the Milkdown migration plan as implemented through `.tasks/task015.md`.
2. Do not create another Milkdown migration task unless a new defect or user-facing requirement is identified.
3. Before a release claim, run the full verification set again:
   - `node scripts/build_desktop_assets.mjs`
   - `node --experimental-strip-types --test apps/desktop/tests/*.ts`
   - `cargo test -p cabinet-usecases --test document_diff_tests --locked --offline`
   - `cargo test --workspace`
   - `scripts/run_desktop_app.sh` from a clean `5173` port.
4. Perform manual GUI verification in the macOS app:
   - Open an existing document.
   - Confirm the default surface is Milkdown-based WYSIWYG/Live Preview.
   - Edit Korean text, headings, table, checklist, wikilink and asset reference.
   - Open `원문 편집`.
   - Confirm raw Markdown markers are visible.
   - Save, close, reopen and verify durable readback.
5. If manual GUI verification finds a defect, create the next `.tasks/taskXXX.md` for that defect only and keep the task to two or three functional units.

## 16. Execution Completion Status

Status updated on 2026-07-24:

- Phase 1 through Phase 6 are implemented through task001-task014.
- Phase 7 automated verification is recorded in task015.
- `node scripts/build_desktop_assets.mjs` passes.
- `node --experimental-strip-types --test apps/desktop/tests/*.ts` passes with 786 tests.
- `cargo test -p cabinet-usecases --test document_diff_tests --locked --offline` passes with 9 tests.
- `cargo test --workspace` completes successfully. The run is slow because macOS delays startup of each Rust integration-test binary in the dynamic loader, but no test is skipped or replaced by historical evidence.
- `scripts/run_desktop_app.sh` starts without permission errors from a clean `5173` port and reaches the desktop app launch step. The command was terminated by a 25 second verification timeout to avoid leaving a GUI/dev-server process running.
- README, PROJECT, AGENTS, MD-RESEARCH and current requirement evidence catalog describe the Milkdown-based editor path.

Current plan completion judgment:

- The development and automated verification goals in this plan are complete.
- The remaining work before a release claim is manual macOS GUI verification. The long-running full Rust workspace gate is complete for the current source state.

## 17. Reopened Goal: Milkdown Crepe / Playground-Like Authoring Experience

Status as of 2026-07-23:

- The previous Milkdown migration completed the engine-level transition from the custom React WYSIWYG renderer to a Milkdown-based document surface.
- User verification identified a new product gap: the visible editor does not resemble the editor shown in `https://milkdown.dev/playground`.
- Official Milkdown documentation describes the playground editor path as Crepe-based. Cabinet currently uses Milkdown core, presets, listener, history, clipboard and utility packages directly, but does not use `@milkdown/crepe`.
- Therefore the initial reopened baseline was `Milkdown core/preset surface implemented`, not `Milkdown playground/Crepe UX implemented`. The current implementation has since advanced to a Crepe-backed default surface, with manual GUI verification and Cabinet syntax fidelity still remaining.

### 17.1 Updated Product Goal

The next development goal is to replace the current low-level Milkdown core surface with a Crepe-backed Milkdown authoring surface that behaves like the Milkdown playground while preserving Cabinet's product and architecture rules.

Required outcome:

- The default document surface must use Crepe as the user-facing Milkdown authoring experience.
- The surface must feel like a single WYSIWYG/Live Preview editor, not a separate preview plus source editor.
- CodeMirror must remain available only through the explicit `원문 편집` plain text modal.
- Raw Markdown editing must remain exact and visible in the CodeMirror modal.
- The Crepe surface and CodeMirror modal must synchronize through `DocumentMarkdownSession`.
- The canonical persisted document body must remain Markdown source string.
- Crepe, Milkdown and ProseMirror runtime types must remain inside the desktop editor presentation adapter boundary.
- Cabinet-specific wikilink, asset reference, fallback/source recovery and first-line-title behavior must remain intact.
- General UI must not expose document file names, internal document IDs, version IDs, asset IDs, storage paths or Git terminology.

### 17.2 Current Gap Assessment

Implemented:

- Milkdown core runtime can mount in the desktop document surface.
- `@milkdown/crepe@7.21.3` is declared only in the desktop app package.
- The default document surface now uses a Crepe-backed adapter through `createDefaultDocumentEditorSurfaceAdapter`.
- Rendered default authoring markup includes `data-editor-runtime="milkdown-crepe"`.
- Crepe classic theme CSS is bundled into desktop `dist/styles.css` before Cabinet CSS.
- Cabinet toolbar commands are mapped through the Crepe adapter command dispatch.
- Crepe lifecycle, import boundary and adapter contract are covered by tests.
- Markdown import/export and source modal synchronization have automated tests.
- Toolbar commands route through the editor surface contract before fallback.
- CodeMirror source modal keeps raw Markdown markers visible.
- Existing test suite verifies editor boundary and no Milkdown import leakage into `packages/editor` or UI contracts.

Not yet implemented:

- Crepe-specific Cabinet syntax fidelity still needs actual runtime verification for wikilinks, asset references and unsupported fallback behavior.
- Manual GUI verification still needs to prove Korean input, table/checklist editing, toolbar command behavior, source modal sync, save/reopen and visual fidelity against the Milkdown playground baseline.
- Long-running full Rust workspace verification remains pending before release claim.

### 17.3 Architecture Direction for Crepe

The Crepe integration must preserve the same dependency direction as the completed Milkdown core migration.

Allowed:

```text
apps/desktop/src/*milkdown* or apps/desktop/src/*crepe*
  -> @milkdown/crepe
  -> @milkdown/core
  -> @milkdown/prose
  -> DocumentEditorSurfaceAdapter contract
  -> DocumentMarkdownSession command boundary
```

Forbidden:

```text
packages/editor -> @milkdown/crepe
packages/ui -> @milkdown/crepe
Rust crates -> @milkdown/crepe
usecases/domain/ports -> ProseMirror or Crepe state
storage -> ProseMirror JSON
```

The integration must keep these explicit boundaries:

- `CrepeDocumentSurfaceAdapter` or equivalent desktop-only adapter owns Crepe runtime creation.
- React workbench receives only the `DocumentEditorSurfaceAdapter` contract.
- `DocumentMarkdownSession` remains the only UI sync authority for Milkdown/Crepe edits and CodeMirror source edits.
- Source modal stale-write protection remains unchanged.
- Save usecase receives Markdown body only.
- Unsupported Markdown recovery returns a safe command to open the raw source modal instead of saving lossy content.

### 17.4 Implementation Phases

#### Phase 8. Crepe Dependency and Boundary Contract

- Goal:
  - Introduce `@milkdown/crepe` as the intended playground-like Milkdown surface dependency without leaking it outside the desktop adapter boundary.
- Scope:
  - Add `@milkdown/crepe` with the same version as existing Milkdown packages.
  - Update dependency boundary tests to require Crepe only in the desktop app package.
  - Update license documentation for Crepe.
  - Do not change user-visible editor behavior in this phase.
- Required Changes:
  - Add `@milkdown/crepe: 7.21.3` to `apps/desktop/package.json`.
  - Update `package-lock.json`.
  - Extend `apps/desktop/tests/desktop_milkdown_skeleton_tests.ts` to assert Crepe dependency placement.
  - Update README third-party library table with `@milkdown/crepe`, MIT license and purpose.
  - Create the next task document for this phase and record verification.
- Architecture Notes:
  - Crepe is a desktop presentation dependency.
  - No domain, usecase, Rust crate, `packages/editor` or `packages/ui` import may be added.
- TDD Requirements:
  - First update or add a failing dependency boundary test.
  - Install dependency and update docs.
  - Run targeted Node tests.
- Configuration Rules:
  - Do not add environment variables, config files or runtime editor switches.
- Logging Rules:
  - No product log changes are required.
  - Dependency verification may use test output only.
- State Management:
  - No runtime lifecycle changes in this phase.
- Validation:
  - `node --experimental-strip-types --test apps/desktop/tests/desktop_milkdown_skeleton_tests.ts`
  - `node scripts/build_desktop_assets.mjs`
- Done Criteria:
  - Crepe dependency is declared only in the desktop app.
  - Boundary tests pass.
  - README license inventory includes Crepe.
- Risks:
  - Installing Crepe may change transitive dependencies and asset build behavior.

#### Phase 9. Crepe Adapter Skeleton

- Goal:
  - Implement a desktop-only Crepe adapter skeleton behind the existing editor surface contract.
- Scope:
  - Create or refactor an adapter that can mount, update, export and destroy Crepe.
  - Keep React workbench dependent on the existing adapter contract only.
  - Keep CodeMirror source modal unchanged.
- Required Changes:
  - Inspect installed `@milkdown/crepe` API from local package files before implementation.
  - Add tests proving Crepe adapter lifecycle states are explicit and idempotent.
  - Add tests proving Crepe imports stay in desktop adapter files only.
  - Add minimal adapter implementation with `mount`, `applyMarkdownBody`, `exportMarkdown`, `focus`, `destroy`.
  - Do not switch the production workbench default until adapter tests and build pass.
- Architecture Notes:
  - Runtime types stay inside `apps/desktop/src/*crepe*` or `apps/desktop/src/*milkdown*`.
  - `DocumentEditorSurfaceAdapter` remains the outer contract.
- TDD Requirements:
  - Write failing adapter lifecycle and import-boundary tests first.
  - Implement the smallest adapter that passes tests.
  - Refactor naming only after tests pass.
- Configuration Rules:
  - Do not introduce feature flags or env-based editor provider selection.
- Logging Rules:
  - Product Log: only adapter mount/export failure error code if user-visible failure can occur.
  - Development Log: local test diagnostics only.
- State Management:
  - Define explicit lifecycle states at least `Idle`, `Mounting`, `Ready`, `Updating`, `Exporting`, `Failed`, `Destroyed`.
  - Export failure must not be treated as successful save.
- Validation:
  - Targeted Crepe adapter tests pass.
  - Existing Milkdown/session tests pass.
  - Desktop asset build passes.
- Done Criteria:
  - Crepe adapter can be created and tested without UI switch.
  - No runtime type leakage exists.
- Risks:
  - Crepe API may require DOM/CSS assumptions that differ from current test harness.

#### Phase 10. Default Surface Switch to Crepe

- Goal:
  - Make Crepe the default document surface while preserving the CodeMirror source modal and Markdown canonical storage.
- Scope:
  - Replace the low-level Milkdown core adapter used by the workbench with the Crepe-backed adapter.
  - Preserve all user-facing workbench behavior.
  - Preserve source modal synchronization and stale revision guard.
- Required Changes:
  - Update adapter factory wiring in desktop authoring workbench.
  - Update tests that identify the surface to require `data-editor-runtime="milkdown-crepe"` or equivalent stable marker.
  - Verify save path still sends Markdown body only.
  - Verify first-line title derivation updates across Home, Document, Graph and sidebar shortcuts after save.
- Architecture Notes:
  - React component may render Crepe host markers but must not import Crepe directly.
  - Domain/usecase/storage remain unchanged.
- TDD Requirements:
  - Write failing workbench tests for Crepe runtime marker and source modal coexistence.
  - Write failing save/sync tests before switching default.
  - Implement default switch.
- Configuration Rules:
  - No user setting, config file or env switch chooses legacy Milkdown core surface.
- Logging Rules:
  - Product Log only for save failure or export failure, with stable error code and no Markdown body.
- State Management:
  - Source modal conflict state remains governed by `DocumentMarkdownSession`.
- Validation:
  - `node --experimental-strip-types --test apps/desktop/tests/*.ts`
  - `node scripts/build_desktop_assets.mjs`
  - Manual run via `scripts/run_desktop_app.sh`.
- Done Criteria:
  - User-visible default editor is Crepe-backed.
  - Source modal remains raw CodeMirror.
  - Save/reopen keeps Markdown stable.
- Risks:
  - Crepe export normalization may change snapshot diffs; round-trip fixtures must catch unacceptable loss.

#### Phase 11. Cabinet Syntax on Crepe

- Goal:
  - Ensure Cabinet-specific Markdown constructs remain visible, editable and round-trip safe in the Crepe surface.
- Scope:
  - Wikilink chips.
  - Asset reference chips.
  - Unsupported block fallback and source recovery.
- Required Changes:
  - Define Crepe plugin or presentation bridge contract for `[[Document Title]]`.
  - Define Crepe plugin or presentation bridge contract for `![[asset:...]]`.
  - Define unsupported Markdown recovery behavior that opens `원문 편집` without data loss.
  - Add tests for Korean titles, renamed first-line titles, links, assets and fallback blocks.
- Architecture Notes:
  - Cabinet syntax parsing contracts may remain in `packages/editor`.
  - Crepe rendering integration must stay in desktop adapter files.
- TDD Requirements:
  - Fixture tests must prove import/export preserves original source meaning.
  - UI tests must prove user labels do not show internal IDs or file names.
- Configuration Rules:
  - No per-user syntax config is required for this phase.
- Logging Rules:
  - Product Log: unsupported export failure emits an error code only.
  - Field Debug Log: optional masked syntax diagnostic only if explicitly enabled in future.
- State Management:
  - Unsupported save path uses explicit recovery state, not boolean flags.
- Validation:
  - Round-trip fixtures for wikilinks and asset references pass.
  - Workbench tests prove safe fallback opens raw source modal.
- Done Criteria:
  - Cabinet syntax is not lost by Crepe editing or export.
  - Internal IDs remain hidden in normal UI.
- Risks:
  - Crepe plugin APIs may require deeper ProseMirror schema integration.

#### Phase 12. Playground Fidelity and Manual GUI Gate

- Goal:
  - Verify the default editor visually and behaviorally matches the Milkdown playground expectation while retaining Cabinet's Penpot/Cabinet product identity.
- Scope:
  - Visual polish of editor surface, toolbar, placeholder, focus state, command affordances and raw source modal entry.
  - Manual macOS GUI verification.
  - Documentation update.
- Required Changes:
  - Apply Crepe CSS/theme in the desktop asset pipeline.
  - Map Cabinet toolbar actions to Crepe commands or explicitly documented source fallback.
  - Remove stale wording that claims the low-level core surface is equivalent to playground.
  - Update README, PROJECT, ROADMAP, MVP_RELEASE and MD-RESEARCH with the final Crepe status.
- Architecture Notes:
  - Styling changes stay in desktop presentation assets.
  - Product behavior remains Markdown canonical.
- TDD Requirements:
  - Add DOM/markup tests for runtime marker, toolbar labels, source modal button and no internal ID exposure.
  - Add smoke checklist for Korean input, table, checklist, wikilink, asset reference, source edit and save/reopen.
- Configuration Rules:
  - Crepe theme is bundled with the app; no manual setup is required after install.
- Logging Rules:
  - No Development Log in production default.
- State Management:
  - Manual test must include source conflict and export failure recovery if reproducible.
- Validation:
  - `node scripts/build_desktop_assets.mjs`
  - `node --experimental-strip-types --test apps/desktop/tests/*.ts`
  - selected Rust document tests
  - `scripts/run_desktop_app.sh`
  - manual GUI checklist
- Done Criteria:
  - The visible editor is Crepe-backed and materially matches the Milkdown playground authoring surface.
  - Cabinet-specific UI remains consistent and not duplicated.
  - User can edit WYSIWYG by default and open raw Markdown only on explicit command.
- Risks:
  - Exact visual parity with external playground may conflict with Cabinet/Penpot design. When conflict occurs, preserve Crepe interaction model and Cabinet design tokens; document the difference explicitly.

### 17.5 Updated Review Checklist

- [ ] `@milkdown/crepe` is declared only in the desktop app package.
- [ ] Crepe runtime imports are limited to desktop adapter files.
- [ ] The default document surface uses Crepe, not only low-level Milkdown core.
- [ ] The visible editor resembles the Milkdown playground interaction model.
- [ ] CodeMirror is still used only for explicit `원문 편집`.
- [ ] Markdown string remains canonical for save, diff, restore, search and Graph.
- [ ] Crepe import/export does not lose wikilinks, asset references, tables, checklists, code blocks, blockquotes or unsupported fallback text.
- [ ] User-facing UI does not show internal IDs, file names, storage paths or Git terms.
- [ ] No environment variable, external config file or runtime switch selects editor provider.
- [ ] Dependency and license documentation are updated.

### 17.6 Updated Completion Judgment

The previous Milkdown core migration remains complete. The current plan is reopened for the newly identified Crepe/playground UX requirement.

Implementation status updated on 2026-07-24:

- Phase 8 is implemented through `.tasks/task016.md`.
  - `@milkdown/crepe@7.21.3` is declared only in the desktop app package.
  - README license inventory includes Crepe with MIT license.
  - Dependency boundary tests pass.
- Phase 9 is implemented through `.tasks/task017.md`.
  - `CrepeDocumentSurfaceAdapter` exists behind the desktop editor surface contract.
  - Crepe lifecycle transition is explicit and tested.
  - Crepe imports stay inside desktop adapter files.
- Phase 10 is implemented through `.tasks/task018.md`.
  - The default React authoring workbench uses a Crepe-backed adapter via `createDefaultDocumentEditorSurfaceAdapter`.
  - Rendered default document surface includes `data-editor-runtime="milkdown-crepe"`.
  - CodeMirror remains the explicit `원문 편집` modal.
- Phase 12 is partially implemented through `.tasks/task019.md` and `.tasks/task020.md`.
  - Desktop asset build bundles Crepe classic theme CSS with Cabinet CSS.
  - Cabinet toolbar command names are mapped through Crepe adapter command dispatch.
  - `node scripts/build_desktop_assets.mjs` passes.
  - `node --experimental-strip-types --test apps/desktop/tests/*.ts` passes with 786 tests.
  - Related Rust current/link/Graph tests pass 14/14 and `cargo test --workspace` passes.

Remaining work before declaring the reopened Crepe/playground goal complete:

- Complete Phase 11 Cabinet syntax fidelity verification on the actual Crepe runtime.
- Perform manual macOS GUI verification for Korean input, toolbar commands, table/checklist editing, wikilinks, asset references, raw source modal sync, save/reopen and visual fidelity against the Milkdown playground expectation.
- Preserve the current selected and full Rust pass evidence when the source fingerprint changes by rerunning the affected gates.

## 18. Reopened Goal: `[[` Wikilink Document Suggestions

Status as of 2026-07-24:

- Task 021-030에서 pure query/ranking, bounded indexed provider, explicit lifecycle controller, Crepe popup plugin, composition-root injection, keyboard/pointer/IME commit, safe link activation, durable save/reopen/Graph projection, create/title mutation invalidation과 resize/scroll coalescing을 구현했다.
- 현재 자동 검증은 desktop Node 786/786, 관련 Rust current/link/Graph 14/14, `cargo test --workspace`, desktop asset build와 `git diff --check` 통과다.
- 실제 macOS 앱은 Home과 Document surface 표시까지 확인했다. 현재 자동화 환경이 Tauri WebView 내부 편집기를 노출하지 않으므로 한글 IME popup의 직접 선택은 릴리스 전 수동 승인 항목으로 남긴다.
- 현재 개인용 UI에는 문서 완전 삭제 command가 없다. provider invalidation 계약은 준비됐지만 delete mutation 호출 연결은 해당 command가 제품 범위에 추가되는 시점까지 완료로 주장하지 않는다.
- Cabinet already recognizes, preserves and presents `[[target]]` and `[[target|label]]` as Cabinet wikilink syntax.
- `milkdown_cabinet_wikilink_plugin.ts` currently declares chip actions only. It does not detect an unfinished `[[` query, query documents or render a candidate popup.
- The document workbench currently supplies label resolution and open callbacks to the Crepe/Milkdown adapter, but it does not supply a document-suggestion provider.
- The existing document navigator and workspace home models expose only their loaded or bounded result windows. They must not be mistaken for a complete workspace-wide suggestion catalog without an explicit completeness contract.
- This section is an additive plan. It must not replace the current Crepe surface, canonical Markdown storage, CodeMirror source modal, save controller, existing wikilink parser, attachment syntax, Graph projection or document-tree behavior.
- The previously recorded `693 tests pass` result is historical evidence from 2026-07-23. The current source state has been rerun and records `786 passed, 0 failed` for the complete desktop Node suite.

### 18.1 Goal and Scope

Implement an Obsidian-style document suggestion popup for Cabinet wikilinks.

Required user behavior:

- Typing an unmatched `[[` in the editable Crepe/Milkdown document surface opens a popup anchored to the current caret.
- Typing text after `[[` filters current workspace documents by their current first-line-derived title.
- An empty query after `[[` shows a bounded initial candidate set instead of rendering every document into the DOM.
- Matching is deterministic and Korean/Unicode safe: normalize candidate titles and query to NFC, apply locale-independent case folding, then rank exact title, prefix, token-prefix and substring matches in that order.
- Return at most eight visible candidates. Preserve stable ordering for equal ranks.
- Show only user-facing title and a safe group breadcrumb when disambiguation is required. Do not show document ID, file name, storage path, version ID or Git terminology.
- Support pointer selection and `ArrowUp`, `ArrowDown`, `Home`, `End`, `Enter`, `Tab` and `Escape`.
- `Enter` or `Tab` replaces only the active unfinished wikilink range with the selected candidate's tested insertion text.
- `Escape`, caret movement outside the active range, input of `]]`, editor blur or document switch closes the popup without changing Markdown.
- Do not activate the document popup for `![[asset:...]]`, escaped `\[[`, completed `[[...]]`, code blocks, inline code or read-only surfaces.
- While a Korean IME composition is active, do not query, move selection or commit a candidate. Re-evaluate the query after `compositionend`.
- A zero-result query remains ordinary editable Markdown. It must not delete or rewrite the user's text.
- A selected candidate must survive export, save, close, reopen, Graph projection and wikilink activation through the existing canonical Markdown and link-resolution paths.
- Semantic similarity, AI ranking, remote providers, network search and automatic document creation are excluded.

### 18.2 Current Plan Assessment

Preserved strengths:

- Markdown source string remains the only canonical document body.
- Cabinet syntax import/export and the existing `OpenLinkedDocument` bridge remain the authority for persisted wikilinks.
- Crepe/Milkdown remains the single default WYSIWYG surface.
- CodeMirror remains limited to explicit raw source editing.
- Document create, save, delete, search and Graph projection stay behind existing controllers and transports.

Resolved Major issues:

1. **Missing candidate boundary**
   - Existing content: the editor adapter receives body, revision and Cabinet syntax actions.
   - Problem: adding DB, filesystem or Tauri calls directly inside a Milkdown plugin would violate `AGENTS.md` and make keystroke behavior untestable.
   - Correction: introduce a presentation-facing `DocumentLinkSuggestionProvider` contract and inject it from the desktop composition root.
   - Impact: the plugin consumes bounded DTO results and never accesses external I/O.
2. **Incomplete document source**
   - Existing content: recent documents and current navigator results are already available in React state.
   - Problem: those arrays may be paginated, filtered or route-specific and therefore cannot silently represent all workspace documents.
   - Correction: require a provider completeness contract and reuse the existing indexed document query transport only when it can return a complete or explicitly bounded candidate search.
   - Impact: suggestions cannot omit documents merely because they are absent from recent items or the current route.
3. **Ambiguous and unsafe link targets**
   - Existing content: syntax supports target and optional label; ordinary UI must not expose internal IDs or file paths.
   - Problem: duplicate first-line titles can make title-only insertion ambiguous, while inserting raw IDs or paths violates product rules.
   - Correction: define and test insertion text through the current link resolver before popup implementation. A collision that has no user-safe canonical target must be returned as `Ambiguous` and remain non-selectable rather than linking the wrong document.
   - Impact: unique title links work immediately; duplicate-title behavior fails safely until a user-readable canonical alias contract exists.
4. **IME and stale completion races**
   - Existing content: no suggestion lifecycle exists.
   - Problem: asynchronous completion can apply after the query, caret or document has changed, and Korean composition events can be committed prematurely.
   - Correction: use an explicit suggestion state and monotonically increasing request generation.
   - Impact: stale candidates and composition keystrokes cannot mutate the Markdown body.

No conflict exists with the completed Milkdown/Crepe migration. The new work extends the desktop presentation adapter and reuses existing application queries; it does not introduce a second editor or storage model.

### 18.3 Architecture and Boundaries

Target flow:

```text
Crepe/ProseMirror transaction
  -> ActiveWikilinkQuery detector (pure)
  -> WikilinkSuggestionController
  -> DocumentLinkSuggestionProvider port
  -> existing indexed document query adapter
  -> bounded DocumentLinkSuggestion DTOs
  -> caret-anchored React/DOM popup
  -> tested insertion command
  -> DocumentMarkdownSession
  -> existing save usecase and projection synchronization
```

Contracts:

```text
DocumentLinkSuggestionQuery:
  workspaceHandle
  currentDocumentHandle
  normalizedQuery
  limit = 8
  requestGeneration

DocumentLinkSuggestion:
  documentHandle        // callback payload only; never visible
  title                 // first-line-derived user-facing title
  contextLabel?         // safe group breadcrumb, never a file path
  insertionText         // validated canonical wikilink text
  availability          // Selectable | Ambiguous

DocumentLinkSuggestionResult:
  requestGeneration
  completeness          // CompleteMatchSet | BoundedMatchSet
  candidates
```

Dependency rules:

- Keep pure active-query detection, normalization, ranking and state transitions free of React, DOM, Milkdown, ProseMirror, Tauri, DB and filesystem imports.
- Keep ProseMirror transaction inspection, caret coordinates, popup mounting and insertion commands inside `apps/desktop` editor presentation adapter files.
- Define the suggestion provider interface next to the consuming desktop controller. Implement external lookup in an adapter or reuse an existing typed transport behind that interface.
- Do not import Milkdown/ProseMirror types into `packages/editor`, `packages/ui`, client usecases, Rust domain/usecase/port crates or persistence code.
- Do not let the popup write Markdown or storage directly. Candidate commit must dispatch one editor transaction and flow through the existing `onMarkdownChange` and revision path.
- Do not remount the Crepe editor when candidates or highlighted index change.
- Do not change existing link extraction, Graph projection or save semantics to make the popup appear functional.

### 18.4 Cross-Cutting Rules

- **WA-TDD**: For each phase, first commit a failing pure behavior or adapter contract test, implement the minimum behavior, then run the focused tests before structural cleanup.
- **WA-TIDY**: Separate extraction/naming/import-boundary cleanup from popup behavior changes. Do not combine legacy code removal with autocomplete implementation.
- **WA-CONFIG**: Add no environment variable, external config file, runtime editor switch or manual setup. Construct the provider once in the desktop composition root and inject it explicitly.
- **WA-IO**: Milkdown/Crepe plugins and React popup components must not access DB, filesystem, network, environment variables or Tauri globals. Replace the provider with a fake in unit and DOM tests.
- **WA-LOG**: Do not log typed query text, document titles, candidate labels, Markdown body, selected text or IDs. Product Log is not required for successful suggestions. A provider failure may emit only a stable error code and duration bucket at the controller boundary. Field Debug Log remains disabled. Development diagnostics remain test-only.
- **WA-STATE**: Model suggestion state as `Closed`, `AwaitingQuery`, `Loading`, `Ready`, `Empty` or `Failed`. Events are `TriggerDetected`, `QueryChanged`, `CompositionStarted`, `CompositionEnded`, `CandidatesResolved`, `CandidatesFailed`, `SelectionMoved`, `CandidateCommitted`, `Dismissed`, `CaretLeftRange`, `DocumentChanged` and `EditorDestroyed`. Accept result events only when document handle, active source range and request generation still match.
- **WA-PERF**: Keystroke handling must not perform unbounded rendering or synchronous storage I/O. For a fixture of 10,000 document-title entries, query detection plus ranking must meet p95 100ms on the development benchmark, leaving budget under the project-wide p95 300ms query target.
- **WA-ACCESS**: Use a combobox/listbox accessibility contract with stable option labels, one active descendant, keyboard navigation, focus remaining in the editor, visible selected state and screen-reader result count updates.
- **WA-DATA**: Preserve canonical Markdown exactly when the popup is dismissed or returns no results. On commit, modify only the active unfinished `[[query` source range and create one revision increment.

### 18.5 Implementation Phases

#### Phase 13. Link Target and Active Query Contract

- Goal and scope:
  - Establish safe wikilink insertion and pure unfinished-query behavior before adding UI.
  - Preserve all existing editor, parser and save behavior.
- Concrete changes:
  - Add a runtime-independent `ActiveWikilinkQuery` value containing source range, raw query and normalized query.
  - Detect the nearest unmatched `[[` in the current text block and reject asset, escaped, completed, code and read-only contexts.
  - Add pure deterministic title ranking with an eight-candidate cap.
  - Add `DocumentLinkSuggestion` DTO validation that rejects blank titles, visible path-like context and insertion text containing raw internal IDs or file paths.
  - Add a contract test against the current link resolver proving that a committed unique-title candidate opens the intended current document after serialization.
  - Represent duplicate-title collisions without a user-safe canonical target as non-selectable `Ambiguous`.
- First failing tests:
  - `[[`, `[[캐`, Korean NFC/NFD-equivalent input, caret movement and completed link ranges.
  - Rejection of `![[`, `\[[`, inline code, fenced code and content after `]]`.
  - Exact, prefix, token-prefix and substring rank ordering with stable ties and limit eight.
  - Duplicate titles never produce a selectable candidate that resolves to the wrong document.
  - Existing Cabinet wikilink fixtures continue to serialize unchanged.
- Minimum implementation:
  - Implement only pure detector, ranking and DTO validation functions.
  - Do not mount popup DOM or call a real transport.
- Validation:
  - Run the new pure suggestion tests.
  - Run existing Cabinet syntax, round-trip and action bridge tests.
  - Run the editor runtime import-boundary tests.
- Observable done criteria:
  - Every supported cursor context has a deterministic `ActiveWikilinkQuery` or `None`.
  - Unique targets produce tested insertion text.
  - Ambiguous targets cannot be committed.
  - No production UI behavior has changed.
- Unique risks and stop conditions:
  - Stop before Phase 14 if the existing resolver cannot accept any user-readable stable target without exposing an internal ID or path. Record the required canonical alias decision instead of inventing a hidden format.
- Applies: `WA-TDD`, `WA-TIDY`, `WA-DATA`.

#### Phase 14. Bounded Document Suggestion Provider

- Goal and scope:
  - Supply current workspace document candidates through an explicit, fakeable boundary.
  - Ensure route-local recent/search arrays are not used as an incomplete global catalog.
- Concrete changes:
  - Define `DocumentLinkSuggestionProvider.search(query)` beside the desktop suggestion controller.
  - Implement a provider adapter by reusing the existing indexed document query transport when its result contract satisfies the title and boundedness requirements.
  - If the existing query cannot satisfy title-only completeness, add a dedicated application query and adapter rather than reading storage from the editor.
  - Map document identity, current first-line-derived title and safe document-tree group breadcrumb to candidate DTOs.
  - Reconcile the provider after successful document create, first-line title save, delete and workspace reopen events.
  - Exclude deleted documents immediately and prevent stale generations from restoring removed or renamed candidates.
- First failing tests:
  - Provider receives explicit workspace/current-document/query/limit input and returns at most eight validated candidates.
  - Candidate title reflects a successful first-line title change.
  - Create appears, delete disappears and rename replaces the old candidate without reopening the editor.
  - Route transition and current search filters do not change the workspace candidate universe.
  - Fake provider verifies no DB, filesystem, network or Tauri access from pure controller tests.
  - Stale completion from an older query or document is ignored.
- Minimum implementation:
  - Add provider, mapper and controller with fake-backed tests.
  - Do not add popup DOM or editor transaction insertion.
- Validation:
  - Run provider/controller tests and current document create/save/delete projection tests.
  - Benchmark 10,000 title entries and record p50/p95, candidate count and query length.
- Observable done criteria:
  - A provider result is bounded, generation-safe, current after document mutations and independent of route-local lists.
  - p95 query detection plus ranking is at most 100ms under the documented fixture.
  - No external settings or runtime environment reads are introduced.
- Unique risks and stop conditions:
  - Stop if the existing query result cannot distinguish current, deleted and stale document records. Add the missing application query contract before UI integration.
- Applies: `WA-TDD`, `WA-CONFIG`, `WA-IO`, `WA-LOG`, `WA-PERF`, `WA-DATA`.

#### Phase 15. Crepe/Milkdown Caret Popup and Commit Command

- Goal and scope:
  - Add the visible suggestion popup without replacing or remounting the existing Crepe surface.
  - Commit one selected candidate through the existing Markdown revision flow.
- Concrete changes:
  - Add a desktop-only ProseMirror plugin or Milkdown plugin wrapper that observes editor transactions and composition events.
  - Derive caret coordinates from the current editor view and anchor one popup portal within the document workbench overlay boundary.
  - Inject the provider/controller through `MilkdownDocumentSurfaceAdapterOptions`; do not import a concrete transport into the plugin.
  - Render a Cabinet-styled listbox with up to eight options, safe title/context labels, loading/empty/failure states and no internal identity.
  - Implement keyboard and pointer navigation while retaining editor focus.
  - On commit, validate the active source range and generation again, replace only that range with `insertionText`, place the caret after `]]`, close the popup and allow the existing listener to emit one Markdown revision.
  - Dispose the popup, provider subscription and plugin handlers when the editor is destroyed or the document changes.
- First failing tests:
  - Typing `[[` opens candidates at the active caret and `[[캐` filters them.
  - Arrow/Home/End navigation changes one active option; Enter/Tab commits; Escape dismisses.
  - Pointer hover and click select without moving editor focus to an unrelated control.
  - Korean IME composition triggers no search or commit until `compositionend`.
  - Selection is rejected when the caret, document, range or generation changed after candidates loaded.
  - Dismissal, empty result and provider failure leave Markdown and revision unchanged.
  - Commit produces one exact Markdown change and one revision increment without remounting Crepe.
  - Read-only, code, asset and completed-link contexts never open the popup.
- Minimum implementation:
  - Implement popup plugin, DOM adapter and insertion command behind the existing surface adapter.
  - Keep current toolbar `문서 링크` action working; it may open `[[` and the same suggestion lifecycle instead of inserting a hard-coded placeholder only after corresponding regression tests pass.
- Validation:
  - Run pure state, DOM adapter, Crepe lifecycle, formatting command and React workbench tests.
  - Build desktop assets.
  - Inspect rendered markup for listbox semantics and absence of IDs/paths.
- Observable done criteria:
  - The user can type, navigate and commit a suggestion without editor remount, focus loss or stale insertion.
  - Existing save, source modal, attachment, table/checklist and wikilink chip behavior remains unchanged.
  - Popup state is fully disposed on route/document changes.
- Unique risks and stop conditions:
  - Stop if Crepe owns a conflicting tooltip/slash layer that cannot share the overlay without clipping or keyboard conflicts. Resolve overlay ownership in the desktop adapter before styling work.
- Applies: `WA-TDD`, `WA-TIDY`, `WA-IO`, `WA-LOG`, `WA-STATE`, `WA-ACCESS`, `WA-DATA`.

#### Phase 16. Durable Link, Freshness and Regression Gate

- Goal and scope:
  - Prove that autocomplete creates a real Cabinet link and does not regress existing document workflows.
- Concrete changes:
  - Add an integration test from typed query through candidate commit, Markdown export, save command payload and durable reopen.
  - Verify the saved link updates outgoing links, backlink presentation and global/local Graph projections through existing synchronization.
  - Verify first-line title rename refreshes future suggestions while already persisted links follow the existing resolver contract.
  - Add packaged macOS smoke coverage for Korean input, popup placement, keyboard selection, pointer selection and window resize.
  - Update README/PROJECT only after the feature passes automated and manual gates; do not mark the feature complete from a rendered popup alone.
- First failing tests:
  - `[[캐` + candidate commit saves exact expected canonical Markdown and reopens with one working wikilink chip.
  - The target appears as outgoing link/backlink/Graph edge after save without a manual rebuild.
  - Create, rename and delete update an already open editor's candidates.
  - Rapid query changes and document switches never display or commit stale candidates.
  - Source modal still shows exact Markdown and applying source changes does not duplicate the popup transaction.
  - Window resize, document scroll and inspector interaction do not detach or leave a floating stale popup.
- Validation:
  - Run all focused wikilink, editor, save, projection, Graph and route tests.
  - Run `node scripts/build_desktop_assets.mjs`.
  - Run the complete desktop Node suite and record the exact pass/fail result; do not reuse historical counts.
  - Run relevant Rust current-document/search/link projection tests.
  - Manually run the macOS app and execute the popup checklist with Korean IME.
- Observable done criteria:
  - A selected suggestion remains a valid link after save, close and reopen.
  - Link/backlink/Graph UI reflects the change without manual repair.
  - Candidate freshness follows create, first-line title update and delete events.
  - No existing document feature is removed, replaced or routed through a second storage model.
  - No internal document identity, file name or path is visible in the popup or inserted user-readable Markdown.
  - Documentation and completion status cite current test and manual evidence.
- Unique risks and stop conditions:
  - A popup that inserts text but cannot reopen the intended document is a failed feature and must not be released.
  - Any Markdown round-trip loss, duplicate save revision or wrong-document link blocks completion.
- Applies: `WA-TDD`, `WA-CONFIG`, `WA-IO`, `WA-LOG`, `WA-STATE`, `WA-PERF`, `WA-ACCESS`, `WA-DATA`.

### 18.6 Risks and Decisions

- **Duplicate titles**: Current product rules prohibit exposing raw IDs and file paths. The safe default is a disabled ambiguous candidate until a user-readable canonical alias is proven by the current resolver. Do not silently choose the first match.
- **Candidate completeness**: Recent documents and a filtered navigator page are insufficient unless their contract explicitly states completeness for the query. Prefer the indexed query boundary.
- **Crepe overlay conflict**: Reuse one desktop overlay owner and z-index/token system. Do not create a second global menu layer.
- **Unicode and IME**: Korean composition and Unicode normalization are release gates, not optional polish.
- **Large workspaces**: Keep candidate results bounded and ranking indexed or in-memory. Do not render or synchronously scan document bodies on each keystroke.
- **Privacy**: Query text and candidate titles are document content. They must not enter logs or telemetry.
- **Decision still gated by Phase 13 evidence**: The exact persisted target format for duplicate titles is not invented in this plan. Implementation proceeds only with a target format accepted by the existing resolver and user-facing identity rules.

### 18.7 Definition of Done

- [x] `[[` and unfinished query detection is deterministic across normal text, code, asset, escaped and completed syntax.
- [x] Suggestions include current workspace documents beyond recent or current-route result windows.
- [x] Candidate ranking supports Korean/Unicode normalization and meets the recorded p95 budget: 10,000 titles, p50 32.981ms, p95 36.839ms.
- [x] Popup supports required keyboard, pointer, IME and accessibility behavior in pure DOM and actual Crepe runtime tests.
- [x] Candidate commit modifies only the active range and emits one Markdown revision.
- [x] Popup cancellation and zero results preserve Markdown byte-for-byte.
- [x] Save/reopen preserves the committed link and opens the intended document.
- [x] Link, backlink and Graph projections refresh through existing synchronization.
- [x] Create and first-line title update refresh suggestions in an already open editor.
- [ ] A future user-facing document delete command must call the existing catalog invalidation boundary after durable deletion and projection synchronization. No such command exists in the current personal desktop UI, so this is not claimed as verified.
- [x] Duplicate titles never link silently to the wrong document.
- [x] Popup and inserted user-readable Markdown expose no internal ID, file name or storage path.
- [x] Existing Crepe editor, save, history/diff/restore, attachment, Graph and document-tree automated workflows remain operational.
- [x] Focused tests, current complete desktop test suite, relevant Rust tests, desktop asset build and macOS launch verification results are recorded.
- [ ] Before release approval, manually verify `[[한글` popup placement and keyboard/pointer commit inside the actual macOS Tauri WebView. The current automation environment cannot inspect the inner WebView editor.

### 18.8 Next Actions

1. Run the two unchecked acceptance items only when their prerequisites exist: a user-facing document delete command or an actual macOS WebView manual session.
2. Do not add a hidden test mode, raw storage mutation or editor-only delete path to close an acceptance checkbox.
3. Archive this active plan only after the macOS popup manual result is recorded or the user explicitly accepts the automated evidence as the current release gate.
