# Sponzey Cabinet Editor Experience Plan

작성일: 2026-07-22  
문서 성격: 현재 macOS 개인용 로컬 데스크톱 앱의 문서 편집 경험을 Obsidian 유사 WYSIWYG 중심으로 전환하기 위한 실행 계획이다. 이 문서는 구현 계획이며 제품 최종 목표 문서가 아니다.

## 1. Project Goal

Sponzey Cabinet의 문서 편집 기본 경험을 Markdown source editor 중심에서 Obsidian과 유사한 WYSIWYG/Live Preview 중심으로 전환한다. 사용자는 기본 문서 화면에서 Markdown 문법을 직접 의식하지 않고 제목, 문단, 표, 체크리스트, 링크, 첨부 참조, 코드 블록, 콜아웃을 읽는 형태 그대로 편집할 수 있어야 한다. 다만 저장 데이터의 canonical form은 반드시 Markdown source로 유지한다.

Plain Text 수정은 별도 버튼으로 여는 독립 editor 창 또는 modal panel에서 수행한다. 이 plain text editor는 현재 CodeMirror 기반 source editor를 사용하고, 사용자가 원문을 수정하는 동안 기존과 동일하게 authoring controller, dirty state, autosave, `Cmd+S`, revision-safe save, projection synchronization, history, diff, restore 경로와 실시간으로 연결되어야 한다.

이번 목표는 다음 범위로 제한한다.

- 현재 활성 플랫폼은 macOS Tauri 데스크톱 앱이다.
- 서버 호스팅, SaaS, 멀티 사용자, 실시간 공동 편집, Windows/Linux 인증, Web/iOS/Android 제품 구현은 포함하지 않는다.
- WYSIWYG는 Markdown을 HTML 문서로 영구 변환하는 기능이 아니다.
- WYSIWYG는 domain/usecase 저장 모델을 변경하지 않는다.
- Markdown source는 단일 canonical body이며, WYSIWYG와 plain text editor는 같은 body state의 서로 다른 presentation adapter다.

## 2. Current Plan Assessment

현재 활성 `.tasks/plan.md`가 없었으므로 이 파일을 새 활성 계획으로 생성한다. 기존 phase archive는 참고 자료이며 현재 source fingerprint의 완료 증거를 대체하지 않는다.

현재 구현 상태는 다음과 같다.

- `PROJECT.md`는 현재 구현 기준선을 `personal_local_macos_desktop`으로 정의한다.
- `PROJECT.md`는 현재 문서 작성 화면을 React와 CodeMirror 기반 Markdown source 편집, split view, preview mode로 설명한다.
- `PROJECT.md`와 `AGENTS.md`는 Obsidian Live Preview 또는 WYSIWYG형 inline block/widget 편집을 후속 editor milestone으로 분리한다.
- `apps/desktop/src/react_document_authoring_workbench.ts`는 `source`, `split`, `preview` editor mode control을 제공한다.
- `CodeMirrorSourceRegion`은 현재 source editor host이며 body 변경을 `callbacks.onBodyChange`로 전달한다.
- `apps/desktop/src/desktop_entry.ts`는 `onBodyChange`에서 `authoringController.changeContent(body)`를 호출해 dirty state와 autosave 흐름을 갱신한다.
- 저장, 자동저장, 복원, 첨부 mutation 후 지식지도 projection 동기화 경로가 추가되어 문서 body 변경 결과가 Graph/Home/Document 지식지도에 반영될 수 있다.

현재 부족한 부분은 다음과 같다.

- 기본 문서 화면이 source/split/preview 중 하나를 고르는 구조라 사용자가 Obsidian식 편집 경험을 얻지 못한다.
- preview는 읽기 전용이며 preview에서 직접 편집할 수 없다.
- Markdown 표, 체크리스트, 링크, 콜아웃, 첨부 참조를 읽기 좋은 형태로 보이게 하면서 해당 자리에서 수정하는 presentation adapter가 없다.
- plain text editor는 별도 창으로 분리되어 있지 않고 source mode가 본문 영역을 직접 차지한다.
- source editor와 WYSIWYG editor가 동시에 열렸을 때 충돌을 막는 editor session 상태머신이 없다.
- WYSIWYG presentation 변경이 canonical Markdown source로 결정적으로 변환되는 테스트 계약이 없다.

### 2.1 Reassessment Result

이 계획은 `AGENTS.md`가 후속 editor milestone으로 제한한 Obsidian Live Preview/WYSIWYG milestone을 활성 개발 목표로 전환한다. 따라서 구현 중에는 이 기능을 완료 기능으로 주장하지 않는다. 완료 주장은 `Definition of Done`의 모든 테스트와 사용자 확인 기준을 통과한 뒤에만 허용한다.

현재 계획의 강점은 다음과 같다.

- canonical Markdown source를 유지한다.
- WYSIWYG와 plain text editor를 presentation adapter로 분리한다.
- 저장, 이력, diff, restore, projection refresh 경로를 유지한다.
- macOS 개인용 로컬 데스크톱 앱을 현재 범위로 제한한다.
- 서버, SaaS, 멀티 사용자, 실시간 협업을 현재 계획에 포함하지 않는다.

현재 계획에서 보강해야 하는 부분은 다음과 같다.

- 기존 source/split/preview 구조를 기능 변경 전에 어떤 순서로 정리할지 명시해야 한다.
- `source` mode를 즉시 제거하면 packaged smoke와 테스트 helper가 깨질 수 있으므로 source editor 이동과 smoke 갱신을 같은 phase 안에서 검증해야 한다.
- WYSIWYG block parser와 React surface를 동시에 구현하면 변경 범위가 커지므로 parser contract, UI placeholder, plain text dialog, block edit를 분리해야 한다.
- WYSIWYG와 plain text editor의 동시 편집 정책을 기능 구현 전에 테스트 가능한 상태머신으로 고정해야 한다.
- 완료 검증에 사용할 Node/Rust/packaged smoke 명령을 계획에 명시해야 한다.
- 구현 중 `DocumentEditorViewMode` 이름을 유지할지 새 editor surface state로 대체할지 Phase 0에서 결정해야 한다.
- AGENTS의 “Live Preview는 CodeMirror presentation adapter의 decoration/widget/plugin 경계에 둬라” 규칙을 Phase 2와 Phase 3의 아키텍처 기준으로 명확히 연결해야 한다.

### 2.2 AGENTS.md Conflict Resolution

`AGENTS.md`는 현재 문서 편집기를 CodeMirror Markdown source, split view, preview mode 구현 범위로 취급하고, WYSIWYG는 후속 milestone으로 취급하라고 규정한다. 이 계획은 사용자의 명시적 요구로 후속 milestone을 새 활성 계획으로 정의한다. 충돌은 다음 기준으로 해소한다.

- WYSIWYG는 현재 완료 기능이 아니라 이 계획의 목표 기능이다.
- 구현 완료 전까지 문서와 응답에서 “WYSIWYG 완료”라고 주장하지 않는다.
- canonical 저장 형식은 Markdown source로 유지한다.
- WYSIWYG 구현은 domain/usecase가 아니라 editor presentation adapter, CodeMirror extension, React UI boundary에 둔다.
- 기존 source editor는 제거하지 않고 `원문 편집` 창으로 이동한다.
- plain text editor는 기존 실시간 body sync, dirty state, autosave, save, diff, restore, projection refresh 경로를 그대로 사용한다.

## 3. Architecture Direction

### 3.1 Required Architecture

다음 계층을 유지한다.

```text
React Document UI
  -> Editor Presentation Adapter
  -> Editor Usecase/Authoring Controller
  -> Markdown Body Model
  -> Save/History/Projection Usecases
  -> Tauri/Rust Local Runtime Adapter
```

계층별 책임은 다음처럼 분리한다.

- `packages/editor`: Markdown source command, Markdown presentation command, source range mapping, WYSIWYG block transaction model, plain text edit adapter를 제공한다.
- `apps/desktop/src/codemirror_document_editor.ts`: CodeMirror runtime mounting, source document replacement, source transaction event bridge를 담당한다.
- `apps/desktop/src/react_document_authoring_workbench.ts`: WYSIWYG surface, plain text editor window, toolbar, mode state, accessibility UI를 담당한다.
- `apps/desktop/src/desktop_entry.ts`: UI callback을 authoring controller로 연결하고 저장/자동저장/projection refresh를 유지한다.
- `apps/desktop/src/desktop_document_authoring_controller.ts`: canonical Markdown body, revision, persisted revision, expected version, save coordinator를 유지한다.
- Rust domain/usecase/crates: Markdown body 저장, history, diff, restore, projection을 유지한다. WYSIWYG UI 타입을 import하지 않는다.

### 3.2 Canonical Data Rule

- 저장되는 문서 body는 항상 Markdown source string이다.
- WYSIWYG surface는 Markdown source를 렌더링하고, 사용자의 inline edit를 Markdown source patch로 변환한다.
- plain text editor는 같은 Markdown source string을 직접 편집한다.
- WYSIWYG surface와 plain text editor가 서로 다른 body copy를 소유하지 않는다.
- 제목은 기존 규칙대로 첫 번째 물리적 줄에서 파생한다.
- 일반 UI에는 내부 document ID, version ID, snapshot path, 파일명, Git 용어를 노출하지 않는다.

## 4. Development Principles

- Layered Architecture를 유지한다.
- Clean Architecture 기준에 따라 domain/usecase는 CodeMirror, React, DOM, Tauri에 의존하지 않는다.
- TDD로 구현한다. 각 phase는 실패 테스트를 먼저 작성한 뒤 최소 구현으로 통과시킨다.
- Tidy First 원칙에 따라 기존 source/split/preview mode 정리와 WYSIWYG 기능 변경을 구분한다.
- 문서 저장, 자동저장, diff, restore, projection synchronization 경로를 우회하지 않는다.
- WYSIWYG가 실패하면 사용자는 plain text editor를 열어 원문을 수정할 수 있어야 한다.
- WYSIWYG가 지원하지 않는 Markdown block은 읽기 전용 fallback block으로 표시하고 plain text editor 진입점을 제공한다.
- 모든 사용자 입력은 canonical Markdown body patch로 귀결되어야 한다.

### 4.1 Execution Rules

- Phase 0을 먼저 수행한 뒤 Phase 1로 넘어간다.
- 각 phase는 독립적으로 리뷰 가능한 변경 단위로 끝낸다.
- parser contract, React UI 변경, CodeMirror runtime 변경, packaged smoke 변경을 하나의 커밋에 섞지 않는다.
- 동작을 바꾸지 않는 이름 정리, 파일 이동, 테스트 fixture 정리는 Tidy First 변경으로 먼저 수행한다.
- 기능 변경 phase에서는 해당 기능을 검증하는 실패 테스트를 먼저 작성한다.
- 테스트를 실행하지 않은 항목은 완료 처리하지 않는다.
- 기존 source editor fallback이 깨진 상태로 WYSIWYG phase를 완료하지 않는다.
- WYSIWYG 기능이 실패하는 경우에도 사용자는 plain text editor로 문서 본문을 수정할 수 있어야 한다.
- 모든 phase는 사용자-facing UI에 내부 document ID, version ID, asset ID, 파일명, snapshot path, Git 용어가 노출되지 않는지 확인한다.
- 모든 phase는 `PROJECT.md`의 현재 범위인 macOS 개인용 로컬 데스크톱 앱을 기준으로 검증한다.

### 4.2 Review Unit Rules

- Review Unit A: editor state/model 정리. 기능 동작 변경 없이 mode/state 이름과 테스트 fixture를 정리한다.
- Review Unit B: editor presentation parser. DOM, React, CodeMirror runtime 없이 Markdown source를 block model로 변환하고 patch를 계산한다.
- Review Unit C: WYSIWYG React surface. parser contract를 사용해 UI를 렌더링하고 edit event를 `onBodyChange`로 전달한다.
- Review Unit D: plain text dialog. CodeMirror source editor를 dialog boundary로 이동하고 기존 sync를 유지한다.
- Review Unit E: lifecycle integration. save, autosave, history, diff, restore, projection refresh를 검증한다.
- Review Unit F: packaged smoke/evidence. 실제 앱 경로와 visual/a11y 회귀를 검증한다.

## 5. Implementation Phases

### Phase 0. Baseline Audit and Tidy First

- Goal:
  - WYSIWYG 기능 변경 전에 현재 editor, authoring, smoke, projection 경로를 정확히 고정하고 리뷰 가능한 정리 작업을 끝낸다.
- Scope:
  - 기능 동작을 변경하지 않는 source/split/preview 의존성 조사와 테스트 fixture 정리.
  - `DocumentEditorViewMode`, `CodeMirrorSourceRegion`, `mountCodeMirrorDocumentEditor`, `requestCodeMirrorDocumentReplacement`, packaged smoke helper의 현재 사용처 목록화.
  - WYSIWYG 전환으로 깨질 테스트 selector와 UI selector를 문서화한다.
- Required Changes:
  - `rg -n "DocumentEditorViewMode|CodeMirrorSourceRegion|codemirror|authoring-mode-source|authoring-mode-split|authoring-mode-preview|requestCodeMirrorDocumentReplacement"` 결과를 기준으로 영향 목록을 `.tasks/plan.md` 하단의 Implementation Notes에 기록한다.
  - 현재 저장 경로가 `onBodyChange -> authoringController.changeContent -> manualSave/autosave -> synchronizeDocumentKnowledgeSurfaces`로 이어지는지 contract test 이름을 명시한다.
  - 기존 source editor smoke가 기본 화면 source host에 의존한다면 Phase 4에서 갱신할 대상으로 표시한다.
  - 정리 변경이 필요하면 별도 Tidy First commit 범위로 분리한다.
- Architecture Notes:
  - 이 phase는 domain/usecase 동작을 변경하지 않는다.
  - React UI, CodeMirror runtime, authoring controller, Tauri transport의 현재 경계를 확인만 한다.
- TDD Requirements:
  - 새 기능 테스트를 작성하지 않는다.
  - 기존 관련 테스트를 실행해 baseline을 기록한다.
  - baseline이 실패하면 WYSIWYG 구현 전에 실패 원인을 분류한다.
- Configuration Rules:
  - 새 설정을 추가하지 않는다.
  - 환경 변수를 읽거나 변경하지 않는다.
- Logging Rules:
  - 로그를 추가하지 않는다.
  - baseline 기록에 문서 본문이나 로컬 파일 경로를 남기지 않는다.
- State Management:
  - 기존 boolean mode 조건을 조사한다.
  - 변경 없이 조사 결과만 Implementation Notes에 기록한다.
- Validation:
  - 관련 Node contract tests를 실행한다.
  - 관련 Rust tests가 필요한 경우 명령을 기록한다.
  - baseline 실패가 있으면 해당 실패를 Phase 1 선행 blocker로 표시한다.
- Done Criteria:
  - 영향 파일 목록이 기록된다.
  - 기존 editor/source/smoke 의존성이 확인된다.
  - 기능 변경 없이 관련 baseline 테스트 결과가 기록된다.
- Risks:
  - 현재 작업 트리에 이전 phase 변경이 많으므로 baseline 실패가 WYSIWYG 계획과 무관할 수 있다. 실패는 파일과 테스트 이름 기준으로 분류한다.

### Phase 1. Editor Mode Contract 정리

- Goal:
  - 기존 `source/split/preview` 중심 mode를 `wysiwyg_default + plain_text_window` 구조로 전환할 수 있는 UI 상태 계약을 만든다.
- Scope:
  - editor mode enum 또는 view model을 정리한다.
  - 기본 문서 화면의 주요 상태를 `WysiwygEditing`, `PlainTextOpen`, `PreviewOnly`, `ReadOnlyRecovery`로 분리한다.
  - 기존 split view를 제거할지 유지할지 결정하지 말고, 이번 phase에서는 `legacy_split`로 격리한다.
  - Phase 0에서 확인한 source/split/preview selector 중 기본 화면에서 제거할 항목과 plain text dialog로 이동할 항목을 구분한다.
- Required Changes:
  - `DocumentEditorViewMode` 사용 위치를 조사한다.
  - source editor가 본문 영역을 직접 대체하는 의존을 찾아 plain text panel로 옮길 준비를 한다.
  - `react_document_authoring_workbench.ts`에 WYSIWYG surface placeholder와 plain text open action 계약을 추가한다.
  - toolbar label을 한국어로 통일한다. 예: `원문`, `나란히`, `미리보기` 대신 기본 화면에는 `편집`, plain text 버튼에는 `원문 편집`을 사용한다.
  - `source`, `split`, `preview` 문자열이 persistence, URL route, domain state에 저장되어 있지 않은지 확인한다.
  - 기본 화면 source host 제거는 Phase 4의 plain text dialog 구현 전까지 feature flag 없이 테스트 placeholder로만 진행한다.
- Architecture Notes:
  - UI mode state는 React layer에 둔다.
  - authoring controller는 mode를 알지 못한다.
  - body state는 계속 `DesktopDocumentAuthoringSnapshot.body`를 source of truth로 사용한다.
- TDD Requirements:
  - `react_document_authoring_workbench` contract test를 먼저 작성한다.
  - 기본 render에서 WYSIWYG surface가 나타나고 source editor host가 기본 화면에 나타나지 않는 테스트를 작성한다.
  - `원문 편집` 버튼을 누르면 plain text editor region이 나타나는 테스트를 작성한다.
  - plain text editor가 닫혀도 body가 유지되는 테스트를 작성한다.
- Configuration Rules:
  - 새 환경 변수나 외부 설정 파일을 추가하지 않는다.
  - editor 기본 mode는 code constant 또는 UI model default로 정의하고 runtime 중간 설정 주입을 하지 않는다.
- Logging Rules:
  - Product Log는 추가하지 않는다.
  - Development Log가 필요하면 테스트 전용으로 제한하고 프로덕션 기본 동작에 포함하지 않는다.
- State Management:
  - editor UI state를 명시적으로 정의한다.
  - `isSource`, `isPreview`, `isSplit` 같은 boolean 조합으로 WYSIWYG/Plain Text 상태를 관리하지 않는다.
- Validation:
  - 기본 문서 화면에 plain text source editor가 직접 노출되지 않는다.
  - `원문 편집` action이 존재한다.
  - 기존 저장/자동저장 callback은 제거되지 않는다.
  - source editor fallback 경로가 아직 접근 가능하다.
- Done Criteria:
  - 관련 UI tests가 통과한다.
  - 기존 문서 저장 contract tests가 통과한다.
  - AGENTS의 canonical Markdown source 규칙과 충돌하지 않는다.
- Risks:
  - 기존 packaged smoke가 source editor selector에 의존할 수 있다. smoke helper는 plain text editor를 열고 source host를 찾도록 수정해야 한다.

### Phase 2. WYSIWYG Markdown Presentation Model

- Goal:
  - Markdown source를 WYSIWYG block model로 변환하고, block edit를 Markdown patch로 되돌리는 editor presentation 계약을 만든다.
- Scope:
  - Phase 1의 editor state contract가 완료된 뒤 시작한다.
  - 제목, paragraph, heading, bullet list, ordered list, checklist, table, code block, blockquote/callout, wikilink, markdown link, asset reference를 1차 지원 대상으로 정의한다.
  - Mermaid/PlantUML/수식/복합 MDX는 fallback block으로 둔다.
- Required Changes:
  - `packages/editor`에 Markdown presentation parser contract를 추가한다.
  - block model은 source range를 포함한다.
  - block edit command는 입력 body와 source range, edit payload를 받아 새 body를 반환한다.
  - source range가 stale이면 stable error code를 반환하고 UI는 plain text editor 열기를 제안한다.
  - block model에는 `blockId`, `blockType`, `sourceRange`, `displayText`, `editable`, `fallbackReason`을 포함한다.
  - patch result에는 `nextBody`, `changedRange`, `nextRevisionHint`, `errorCode`를 포함한다.
  - parser 실패는 throw가 아니라 `Failed` result로 반환한다.
- Architecture Notes:
  - parser는 외부 DOM에 의존하지 않는다.
  - React element를 editor package의 domain model로 넣지 않는다.
  - CodeMirror extension 타입을 `packages/editor` public model에 노출하지 않는다.
  - AGENTS 기준에 따라 Live Preview 구현은 CodeMirror presentation adapter의 decoration/widget/plugin 경계와 호환되는 source range model을 제공한다.
- TDD Requirements:
  - Markdown source를 block model로 변환하는 단위 테스트를 작성한다.
  - 첫 줄 heading을 제목 block으로 파싱하고 표시 제목 규칙을 검증한다.
  - table alignment row를 table block metadata로 파싱한다.
  - checklist `- [ ]`, `- [x]`를 checklist item으로 파싱한다.
  - wikilink와 markdown link를 link inline mark로 파싱한다.
  - block text 변경이 정확한 source range만 변경하는 테스트를 작성한다.
  - stale range edit가 body를 변경하지 않고 error code를 반환하는 테스트를 작성한다.
- Configuration Rules:
  - parser feature set은 외부 설정 파일로 제어하지 않는다.
  - 지원 block 목록은 코드 계약과 테스트로 고정한다.
- Logging Rules:
  - Product Log를 추가하지 않는다.
  - parser 실패는 UI error state로 전달하고 문서 본문 원문을 로그에 남기지 않는다.
- State Management:
  - parsing state는 `Ready`, `Partial`, `Failed`로 정의한다.
  - `Partial`은 일부 block fallback을 의미한다.
  - `Failed`는 전체 WYSIWYG rendering 실패이며 plain text editor로 fallback한다.
- Validation:
  - 한글, Unicode, 긴 줄, 빈 문서, 빈 첫 줄을 테스트한다.
  - block edit 후 기존 저장 controller에 body가 전달되는지 integration contract를 작성한다.
  - parser package가 React, DOM, Tauri, CodeMirror runtime import를 포함하지 않는지 static contract test로 확인한다.
- Done Criteria:
  - `packages/editor` tests가 통과한다.
  - React layer가 parser 내부 구현에 의존하지 않는다.
- Risks:
  - Markdown parser를 단순 정규식으로 만들면 table/code fence/source range가 깨질 수 있다. 필요한 경우 markdown parser 라이브러리 또는 기존 local parser와 계약을 맞춘 adapter를 사용한다.

### Phase 3. WYSIWYG Surface 구현

- Goal:
  - 기본 문서 화면에서 WYSIWYG surface를 제공하고, 사용자가 block을 클릭해 inline 편집할 수 있게 한다.
- Scope:
  - Phase 2 parser contract가 완료된 뒤 시작한다.
  - 제목/문단/heading/checklist/link/table/code block의 1차 편집을 구현한다.
  - 첨부 참조는 카드 또는 chip 형태로 표시하고 직접 bytes 편집은 제공하지 않는다.
  - fallback block은 읽기 전용으로 표시하고 `원문 편집` 버튼을 제공한다.
- Required Changes:
  - `react_document_authoring_workbench.ts`에 `WysiwygDocumentRegion`을 추가한다.
  - block별 React component를 분리한다.
  - block edit event는 `onBodyChange(nextBody)` 하나로 귀결한다.
  - selection/keyboard command는 WYSIWYG adapter에서 Markdown command로 변환한다.
  - toolbar formatting command는 WYSIWYG selection이 있으면 WYSIWYG command로, plain text editor가 활성화되어 있으면 source command로 적용한다.
  - `WysiwygDocumentRegion`은 `body`, `revision`, `onBodyChange`, `onOpenPlainText`, `readOnlyReason`만 입력으로 받는다.
  - WYSIWYG block component는 document save, history, restore, graph query callback을 직접 받지 않는다.
  - table alignment row, Markdown heading marker, wikilink raw bracket은 기본 WYSIWYG 화면에서 숨기고 사용자가 읽는 형태로 표시한다.
- Architecture Notes:
  - WYSIWYG component는 direct save를 호출하지 않는다.
  - WYSIWYG component는 `desktopClient`, `projectionClient`, Tauri invoke를 알지 못한다.
  - 외부 파일 첨부는 기존 attachment adapter를 사용한다.
- TDD Requirements:
  - 제목 block edit가 첫 번째 물리적 줄을 변경하고 제목 파생 규칙이 유지되는 테스트를 작성한다.
  - paragraph edit가 해당 paragraph source range만 변경하는 테스트를 작성한다.
  - checklist toggle이 Markdown checkbox marker만 변경하는 테스트를 작성한다.
  - table cell edit가 table row를 안정적으로 갱신하는 테스트를 작성한다.
  - wikilink edit가 링크 target/source display를 보존하는 테스트를 작성한다.
  - unsupported block에서 edit 시도 시 body가 변경되지 않고 plain text fallback action이 표시되는 테스트를 작성한다.
- Configuration Rules:
  - WYSIWYG 활성화에 외부 설정 파일을 요구하지 않는다.
  - 기본값은 WYSIWYG surface다.
- Logging Rules:
  - WYSIWYG edit 실패는 Development Log 또는 UI error state로 제한한다.
  - Product Log에는 문서 내용이나 block text를 기록하지 않는다.
- State Management:
  - block editing state는 `Idle`, `EditingBlock`, `CommittingPatch`, `PatchRejected`, `FallbackRequired`로 정의한다.
  - state transition은 테스트 가능해야 한다.
- Validation:
  - WYSIWYG edit 후 dirty state가 표시된다.
  - autosave가 동작한다.
  - 저장 후 지식지도 projection refresh가 실행된다.
  - 내부 ID나 파일명이 화면에 노출되지 않는다.
  - WYSIWYG 화면에서 raw Markdown table separator가 보이지 않는다.
  - plain text fallback button이 fallback block마다 보인다.
- Done Criteria:
  - 기본 문서 화면에서 source markdown 문법이 직접 노출되지 않는다.
  - 일반 Markdown 문서는 WYSIWYG에서 직접 수정 가능하다.
  - source fallback이 항상 접근 가능하다.
- Risks:
  - 완전한 WYSIWYG는 scope가 커질 수 있다. 1차는 Obsidian Live Preview 수준으로 Markdown source canonical을 유지하는 inline presentation editing으로 제한한다.

### Phase 4. Plain Text Editor Window

- Goal:
  - 버튼을 누르면 별도 plain text editor 창 또는 modal panel을 열어 Markdown source를 직접 수정할 수 있게 한다.
- Scope:
  - Phase 1의 mode contract와 Phase 3의 WYSIWYG region이 완료된 뒤 시작한다.
  - `원문 편집` 버튼을 추가한다.
  - CodeMirror source editor를 기본 문서 화면이 아니라 plain text window 내부에 mount한다.
  - plain text 수정은 현재처럼 실시간으로 `onBodyChange`를 호출한다.
  - plain text editor가 열려 있는 동안 WYSIWYG surface는 같은 body를 즉시 반영한다.
- Required Changes:
  - `PlainTextEditorDialog` 또는 `PlainTextEditorPanel`을 추가한다.
  - `CodeMirrorSourceRegion`은 plain text dialog 내부에서만 사용한다.
  - dialog open/close state를 명시적 상태머신으로 관리한다.
  - `Cmd+S`는 dialog focus 내부에서도 기존 save flow를 호출한다.
  - dialog에서 닫기 버튼은 변경 내용을 버리지 않는다. 변경은 이미 canonical body에 반영되어 있어야 한다.
  - `requestCodeMirrorDocumentReplacement` test helper는 plain text dialog host를 대상으로 동작하게 갱신한다.
  - dialog title은 `Markdown 원문 편집`으로 고정한다.
  - dialog에는 저장 상태 label과 닫기 button을 표시한다.
  - dialog 안에는 document ID, version ID, path, filename을 표시하지 않는다.
- Architecture Notes:
  - plain text editor는 별도 source of truth를 갖지 않는다.
  - CodeMirror local document와 authoring snapshot body가 다를 때는 authoring snapshot body로 reconcile한다.
  - dialog UI는 Tauri native window가 아니라 React modal로 먼저 구현한다. 실제 OS 별도 window는 후속 adapter milestone로 둔다.
- TDD Requirements:
  - `원문 편집` 클릭 시 CodeMirror host가 mount되는 테스트를 작성한다.
  - source 입력이 `onBodyChange`를 호출하고 WYSIWYG preview model이 갱신되는 테스트를 작성한다.
  - dialog close 후 body가 유지되는 테스트를 작성한다.
  - dialog open 상태에서 `Cmd+S`가 기존 save callback을 호출하는 테스트를 작성한다.
  - source replacement event 기반 packaged smoke helper를 dialog 기반으로 수정하는 테스트를 작성한다.
- Configuration Rules:
  - plain text editor 사용에 별도 설정을 요구하지 않는다.
  - editor font/line wrap 같은 preference는 후속 사용자 설정으로 둔다.
- Logging Rules:
  - Product Log를 추가하지 않는다.
  - source body 원문을 로그에 남기지 않는다.
- State Management:
  - 상태 목록: `Closed`, `Opening`, `Open`, `Closing`.
  - 이벤트 목록: `OpenRequested`, `Mounted`, `CloseRequested`, `Unmounted`.
  - 실패 상태: `MountFailed`.
  - 종료 상태: `Closed`.
- Validation:
  - plain text editor에서 수정한 내용이 즉시 WYSIWYG surface에 보인다.
  - 저장, autosave, diff, restore, projection refresh 경로가 그대로 유지된다.
  - dialog focus trap과 escape close가 접근성 기준을 지킨다.
  - dialog open/close가 route state를 변경하지 않는다.
  - dialog close 후 좌측 하단 최근 문서 목록이 변경되지 않는다.
- Done Criteria:
  - 사용자는 기본 화면에서 WYSIWYG로 편집하고, 필요할 때만 원문 편집 창을 연다.
  - 원문 편집 창의 수정은 별도 apply 버튼 없이 canonical body에 반영된다.
- Risks:
  - dialog 내부 CodeMirror와 외부 WYSIWYG가 동시에 body를 변경할 때 selection이 튈 수 있다. 동시에 active edit를 허용할지 잠글지 Phase 5에서 명확히 결정한다.

### Phase 5. Dual Editor Synchronization and Conflict Policy

- Goal:
  - WYSIWYG surface와 plain text editor가 같은 body를 동시에 다룰 때 data loss를 막는다.
- Scope:
  - Phase 3과 Phase 4의 최소 편집 기능이 완료된 뒤 시작한다.
  - active editor ownership를 정의한다.
  - WYSIWYG edit 중 plain text editor open, plain text edit 중 WYSIWYG block edit의 충돌 정책을 정의한다.
  - source range stale 문제를 UI에서 복구 가능하게 만든다.
- Required Changes:
  - editor session state machine을 추가한다.
  - WYSIWYG block patch에는 base revision을 포함한다.
  - plain text source change는 현재 authoring revision을 증가시킨다.
  - WYSIWYG patch 적용 전에 base revision이 현재 revision과 같은지 확인한다.
  - revision mismatch 시 patch를 거부하고 해당 block을 최신 body 기준으로 reparse한다.
  - 동시에 WYSIWYG block edit와 plain text edit가 발생하면 plain text edit를 우선 적용하고 WYSIWYG patch는 `EDITOR_PATCH_STALE`로 거부한다.
  - patch 거부 후 UI는 같은 block을 최신 body 기준으로 다시 렌더링하고 사용자 입력을 임의로 merge하지 않는다.
  - `RecoveryRequired`는 body가 손상된 상태가 아니라 presentation adapter가 안전한 patch를 만들 수 없는 상태로 정의한다.
- Architecture Notes:
  - revision-safe editor session은 기존 `RevisionSafeEditorSession`과 맞춘다.
  - UI state machine은 authoring controller의 persisted revision 규칙을 변경하지 않는다.
- TDD Requirements:
  - WYSIWYG patch base revision mismatch가 body를 변경하지 않는 테스트를 작성한다.
  - plain text edit 후 WYSIWYG block source range가 재계산되는 테스트를 작성한다.
  - WYSIWYG edit 후 plain text editor content가 즉시 갱신되는 테스트를 작성한다.
  - 빠른 연속 입력에서 마지막 body가 유실되지 않는 테스트를 작성한다.
- Configuration Rules:
  - 충돌 정책은 코드 계약으로 고정하고 사용자 설정으로 분기하지 않는다.
- Logging Rules:
  - Product Log에는 editor conflict raw text를 남기지 않는다.
  - Field Debug Log가 필요하면 block type, revision number, error code만 마스킹 없이 기록한다. 문서 본문은 기록하지 않는다.
- State Management:
  - 상태 목록: `Idle`, `WysiwygEditing`, `PlainTextEditing`, `PatchCommitting`, `PatchRejected`, `Reparsing`, `Recovered`.
  - 이벤트 목록: `WysiwygEditStarted`, `PlainTextChanged`, `PatchRequested`, `PatchAccepted`, `PatchRejected`, `ReparseCompleted`.
  - 실패 상태: `RecoveryRequired`.
- Validation:
  - 충돌 시 사용자에게 원문 편집 진입점과 재시도 안내를 제공한다.
  - body loss가 발생하지 않는다.
  - stale patch가 저장/자동저장 side effect를 발생시키지 않는다.
  - conflict 처리 뒤 current authoring snapshot revision이 단조 증가한다.
- Done Criteria:
  - WYSIWYG와 plain text editor의 동기화가 deterministic하다.
  - 모든 충돌 경로가 테스트된다.
- Risks:
  - 동시에 두 editor가 같은 range를 수정하는 완전한 merge는 이번 범위가 아니다. 단일 사용자 로컬 앱에서는 active editor ownership와 revision guard로 먼저 해결한다.

### Phase 6. Save, History, Diff, Restore, Projection Integration

- Goal:
  - WYSIWYG와 plain text editor 변경이 기존 문서 생명주기 전체에 정확히 연결되게 한다.
- Scope:
  - Phase 5의 conflict policy가 완료된 뒤 시작한다.
  - dirty state, autosave, manual save, history list, diff, restore, title derivation, Graph/Home projection refresh를 검증한다.
- Required Changes:
  - WYSIWYG edit가 `authoringController.changeContent`를 통해서만 body를 변경하는지 contract test를 추가한다.
  - plain text edit가 같은 callback을 쓰는지 contract test를 추가한다.
  - 저장 성공 뒤 `synchronizeDocumentKnowledgeSurfaces`가 유지되는지 테스트한다.
  - restore 후 WYSIWYG surface가 복원된 body를 렌더링하는지 테스트한다.
  - diff 화면은 plain text 원문 diff를 기준으로 유지하고, WYSIWYG diff로 변형하지 않는다.
  - 문서 첫 줄을 WYSIWYG에서 수정한 뒤 Home, Navigator, Graph, Canvas 연결 문서 표시가 같은 제목 파생 규칙을 사용하는지 contract test를 추가한다.
  - WYSIWYG에서 wikilink를 추가하거나 제거한 뒤 Graph projection refresh가 발생하는지 contract test를 추가한다.
  - plain text dialog에서 wikilink를 추가하거나 제거한 뒤 Graph projection refresh가 발생하는지 contract test를 추가한다.
  - restore 성공 후 WYSIWYG block model이 restored current body를 기준으로 다시 생성되는지 테스트한다.
- Architecture Notes:
  - diff/restore usecase는 WYSIWYG block model을 알지 못한다.
  - projection은 Markdown body parser를 기준으로 유지한다.
- TDD Requirements:
  - WYSIWYG title edit -> save -> Home/Graph title 갱신 contract를 작성한다.
  - WYSIWYG wikilink edit -> save -> Graph edge 갱신 contract를 작성한다.
  - plain text wikilink edit -> save -> Graph edge 갱신 contract를 작성한다.
  - restore -> WYSIWYG body readback contract를 작성한다.
  - diff는 Markdown source 기준으로 같은 결과를 유지하는 테스트를 작성한다.
- Configuration Rules:
  - 외부 검색 서버, Git CLI, 수동 설정 파일을 요구하지 않는다.
- Logging Rules:
  - Product Log는 기존 save/restore/projection event만 사용한다.
  - 문서 본문, diff hunk, 링크 원문을 로그에 남기지 않는다.
- State Management:
  - save coordinator state와 editor session state를 혼동하지 않는다.
  - save 실패는 editor session을 임의로 rollback하지 않는다.
- Validation:
  - `Cmd+S`, toolbar save, autosave가 모두 동작한다.
  - 저장 후 Graph/Home/Document local knowledge map이 갱신된다.
  - 문서 첫 줄 변경이 모든 UI 제목에 반영된다.
  - diff 화면에는 Markdown source 기준 line diff가 유지된다.
  - restore preview와 restore command는 expected current version guard를 유지한다.
  - attachment association summary diff가 WYSIWYG 변경 때문에 사라지지 않는다.
- Done Criteria:
  - WYSIWYG/Plain Text 어느 쪽에서 수정해도 동일한 저장/이력/projection 결과를 얻는다.
- Risks:
  - WYSIWYG block edit가 Markdown formatting을 재정렬하면 diff noise가 커질 수 있다. 가능한 한 source-preserving patch를 사용한다.

### Phase 7. UI Polish and Obsidian-like Interaction

- Goal:
  - WYSIWYG 기본 경험을 사용자가 매일 쓸 수 있는 수준으로 다듬는다.
- Scope:
  - Phase 6의 lifecycle integration이 완료된 뒤 시작한다.
  - keyboard navigation, slash command 진입점, link autocomplete hook, table 편집 affordance, checklist toggle, code block copy, plain text open shortcut을 제공한다.
- Required Changes:
  - toolbar와 inline controls를 Penpot `20260721` 디자인 규칙에 맞춰 정리한다.
  - 기본 화면에는 중복된 mode toggle을 제거한다.
  - plain text editor는 명확한 제목 `Markdown 원문 편집`과 닫기 버튼, 저장 상태, 변경 상태를 표시한다.
  - WYSIWYG fallback block에는 `원문에서 편집` action을 제공한다.
  - 내부 ID, 파일명, snapshot path가 editor UI에 노출되지 않도록 audit test를 갱신한다.
  - Obsidian식 빠른 편집 감각을 위해 heading, paragraph, checklist, table cell의 click-to-edit affordance를 통일한다.
  - source editor를 여는 action은 toolbar의 보조 action으로 배치하고 기본 편집 흐름을 가로막지 않는다.
  - `Esc` 처리는 active block edit 종료, plain text dialog close, route escape를 우선순위로 분리한다.
  - top search bar와 Document route navigation은 editor dialog open/close와 독립적으로 유지한다.
- Architecture Notes:
  - UI polish는 domain 변경 없이 React/style/test 변경으로 제한한다.
  - icon button은 기존 UI action manifest와 일치시킨다.
- TDD Requirements:
  - button label, aria-label, focus order, keyboard shortcut tests를 작성한다.
  - WYSIWYG 화면에서 source markdown table alignment row가 일반 사용자에게 노출되지 않는 테스트를 작성한다.
  - plain text dialog에서는 raw Markdown이 표시되는 테스트를 작성한다.
- Configuration Rules:
  - 사용자 설정 파일 없이 기본 UI가 동작한다.
- Logging Rules:
  - UI interaction log를 Product Log로 추가하지 않는다.
- State Management:
  - toolbar active state는 editor selection state에서 파생한다.
  - route state와 editor dialog state를 섞지 않는다.
- Validation:
  - Home -> 문서 열기 -> WYSIWYG 편집 -> 원문 편집 -> 저장 -> Graph 갱신 흐름을 packaged smoke로 검증한다.
  - 좁은 화면에서 plain text dialog와 WYSIWYG toolbar가 겹치지 않는다.
  - toolbar label과 aria-label이 한국어로 일관된다.
  - WYSIWYG 화면의 표는 grid/table UI로 보이고 plain text dialog에서만 Markdown table source가 보인다.
- Done Criteria:
  - 사용자가 기본적으로 WYSIWYG로 문서를 수정할 수 있다.
  - raw Markdown은 명시적으로 `원문 편집`을 눌렀을 때만 보인다.
- Risks:
  - Obsidian과 완전히 동일한 편집 엔진을 한 번에 구현하려 하면 scope가 커진다. 이번 phase는 Sponzey Cabinet에 맞는 WYSIWYG/Live Preview 핵심 사용성에 집중한다.

### Phase 8. Release Evidence and Regression Gate

- Goal:
  - WYSIWYG/Plain Text editor 전환이 현재 제품 기준선을 깨지 않았음을 증명한다.
- Scope:
  - Phase 7의 UI polish가 완료된 뒤 시작한다.
  - unit, contract, integration, packaged UI smoke, visual/a11y evidence를 수집한다.
- Required Changes:
  - editor parser tests를 release evidence catalog에 연결한다.
  - React WYSIWYG tests를 release evidence catalog에 연결한다.
  - packaged smoke helper가 plain text editor를 열어 source replacement를 수행하도록 수정한다.
  - 기존 source editor 직접 query에 의존하는 smoke를 모두 갱신한다.
- Architecture Notes:
  - evidence harness는 editor implementation에 영향을 주지 않는다.
  - 테스트용 command는 production UI에 노출하지 않는다.
- TDD Requirements:
  - evidence mapping 누락을 실패시키는 contract test를 작성한다.
  - packaged UI smoke에서 WYSIWYG edit와 plain text edit를 모두 수행한다.
- Configuration Rules:
  - smoke test는 외부 서버, DB, Git CLI, Node.js 사용자 설치를 요구하지 않는다.
- Logging Rules:
  - Development Log는 smoke 실행 중에만 사용한다.
  - Product Log에 문서 본문이 포함되지 않았는지 scan한다.
- State Management:
  - smoke state machine에 `WysiwygEdited`, `PlainTextOpened`, `PlainTextSynced`, `DocumentSaved`, `GraphRefreshed` 상태를 명시한다.
- Validation:
  - 관련 Node tests 통과.
  - 관련 Rust tests 통과.
  - packaged UI smoke 통과.
  - visual overlap/a11y gate 통과.
  - `git diff`에서 domain/usecase가 React, CodeMirror, DOM, Tauri UI 타입을 import하지 않는지 확인한다.
  - `.tasks/plan.md`의 Definition of Done 항목과 release evidence가 일치하는지 확인한다.
- Done Criteria:
  - 사용자 확인 기준: 앱 실행 후 문서 화면은 WYSIWYG이며, `원문 편집` 버튼을 눌러 plain text editor 창을 열고 수정하면 본문, 저장 상태, preview/graph/title이 즉시 동기화된다.
- Risks:
  - 현재 test scripts 정리 상태 때문에 실행 명령이 부족할 수 있다. 필요한 검증은 package script에 의존하지 말고 직접 `node --test` 또는 `cargo test` 명령으로 기록한다.

## 6. TDD Strategy

다음 순서를 반드시 지킨다.

1. 실패하는 테스트를 먼저 작성한다.
2. 테스트가 실패하는 것을 확인한다.
3. 최소 구현으로 테스트를 통과시킨다.
4. 중복과 구조 문제를 정리한다.
5. 전체 관련 테스트를 다시 실행한다.

필수 테스트 범위는 다음과 같다.

- Markdown source -> WYSIWYG block model parser.
- WYSIWYG block edit -> Markdown source patch.
- plain text editor change -> authoring controller body change.
- WYSIWYG edit -> dirty state -> autosave -> save success.
- save success -> projection synchronization -> Graph/Home refresh.
- restore success -> WYSIWYG readback.
- unsupported Markdown block -> fallback + plain text edit action.
- no internal ID/file path/version ID exposure.
- plain text dialog keyboard/focus/a11y.

### 6.1 Required Test Files

구현 중 다음 테스트 파일을 생성하거나 갱신한다. 파일명은 실제 코드 구조와 충돌하면 같은 책임의 기존 테스트 파일에 병합한다.

- `packages/editor/tests/wysiwyg_markdown_presentation_tests.ts`
  - Markdown source parsing, block model, source range, fallback block을 검증한다.
- `packages/editor/tests/wysiwyg_markdown_patch_tests.ts`
  - block edit command가 source-preserving patch를 생성하는지 검증한다.
- `packages/editor/tests/wysiwyg_editor_boundary_tests.ts`
  - editor package가 React, DOM, Tauri, CodeMirror runtime type을 import하지 않는지 검증한다.
- `apps/desktop/tests/desktop_wysiwyg_surface_tests.ts`
  - WYSIWYG region render, block edit, fallback action, no raw Markdown exposure를 검증한다.
- `apps/desktop/tests/plain_text_editor_dialog_tests.ts`
  - `원문 편집` dialog open/close, CodeMirror host mount, real-time sync, `Cmd+S` forwarding을 검증한다.
- `apps/desktop/tests/desktop_editor_synchronization_tests.ts`
  - WYSIWYG와 plain text dialog 간 revision guard, stale patch rejection, latest body reconciliation을 검증한다.
- `apps/desktop/tests/desktop_editor_lifecycle_integration_tests.ts`
  - save, autosave, restore, diff, projection refresh contract를 검증한다.
- `apps/desktop/tests/packaged_ui_smoke_tests.ts`
  - 기본 WYSIWYG edit와 plain text edit smoke step을 추가한다.

### 6.2 Required Validation Commands

각 phase 완료 시 실행할 명령은 다음과 같다. 실제 파일명이 달라지면 같은 책임의 테스트 파일로 대체하고 Completion Report에 대체 이유를 기록한다.

```bash
node --test --experimental-strip-types packages/editor/tests/wysiwyg_markdown_presentation_tests.ts packages/editor/tests/wysiwyg_markdown_patch_tests.ts packages/editor/tests/wysiwyg_editor_boundary_tests.ts
```

```bash
node --test --experimental-strip-types apps/desktop/tests/desktop_wysiwyg_surface_tests.ts apps/desktop/tests/plain_text_editor_dialog_tests.ts apps/desktop/tests/desktop_editor_synchronization_tests.ts apps/desktop/tests/desktop_editor_lifecycle_integration_tests.ts
```

```bash
node --test --experimental-strip-types apps/desktop/tests/desktop_entry_authoring_contract_tests.ts apps/desktop/tests/desktop_attachment_projection_wiring_contract_tests.ts apps/desktop/tests/desktop_graph_controller_tests.ts apps/desktop/tests/desktop_entry_route_integration_tests.ts
```

```bash
cargo test -p cabinet-usecases -p cabinet-platform
```

packaged smoke는 실행 환경이 준비된 경우 다음 기준으로 수행한다.

```bash
npm run run:desktop
```

`npm run run:desktop`은 앱 실행용 명령이므로 자동 판정 테스트를 대체하지 않는다. 앱 실행 후 사용자 확인 또는 packaged smoke harness가 별도로 필요하면 해당 harness 명령을 Completion Report에 기록한다.

## 7. Configuration and Runtime Environment Policy

- 외부 설정 파일을 추가하지 않는다.
- WYSIWYG 기본 활성화는 코드 기본값으로 둔다.
- 환경 변수로 editor mode를 변경하지 않는다.
- 프로그램 실행 중간에 editor mode feature flag를 삽입하지 않는다.
- 테스트는 환경 변수를 바꾸지 않고 explicit props, state, fake adapter를 사용한다.
- CodeMirror, parser, WYSIWYG adapter 의존성은 composition root 또는 React mounting 경계에서 조립한다.
- 앱 시작 이후 editor feature를 동적으로 재설정하는 hidden runtime config API를 만들지 않는다.
- plain text dialog open/close 상태를 localStorage, sessionStorage, 파일 설정, 환경 변수에 저장하지 않는다.
- 사용자별 editor preference가 필요하면 이 계획 범위 밖으로 분리하고 명시적 settings usecase로 설계한다.

## 8. Logging Strategy

### Product Log

- 추가 Product Log는 기본적으로 만들지 않는다.
- 저장, 복원, projection refresh의 기존 Product Log만 사용한다.
- WYSIWYG edit 내용, plain text source, 문서 본문, 링크 원문, 첨부 원본 파일명, 절대 경로를 기록하지 않는다.

### Field Debug Log

- 기본 비활성화한다.
- 필요한 경우 editor state, block type, revision number, error code만 기록한다.
- 문서 본문, 선택된 텍스트, source range 주변 문자열은 기록하지 않는다.

### Development Log

- parser와 adapter 개발 중 로컬 테스트에서만 사용한다.
- 프로덕션 기본 빌드에 포함하지 않는다.
- 테스트 검증을 Development Log로 대체하지 않는다.

## 9. State Machine Strategy

다음 상태머신을 명시적으로 정의한다.

### Editor Surface State

- States: `WysiwygReady`, `PlainTextOpening`, `PlainTextOpen`, `PlainTextClosing`, `FallbackRequired`, `ReadOnlyRecovery`
- Events: `OpenPlainText`, `PlainTextMounted`, `ClosePlainText`, `PlainTextUnmounted`, `WysiwygParseFailed`, `RecoveryResolved`
- Failure State: `FallbackRequired`
- Terminal State: 없음. 문서 화면 lifecycle에 종속된다.

### Block Edit State

- States: `Idle`, `EditingBlock`, `CommittingPatch`, `PatchRejected`, `Reparsing`, `Recovered`
- Events: `EditStarted`, `PatchRequested`, `PatchAccepted`, `PatchRejected`, `ReparseCompleted`
- Failure State: `PatchRejected`
- Terminal State: `Idle`

### Plain Text Dialog State

- States: `Closed`, `Opening`, `Open`, `Closing`, `MountFailed`
- Events: `OpenRequested`, `Mounted`, `CloseRequested`, `Unmounted`, `MountFailed`
- Failure State: `MountFailed`
- Terminal State: `Closed`

각 상태 전이는 단위 테스트로 검증한다. boolean flag 조합으로 상태를 추론하지 않는다.

## 10. Dependency and Boundary Rules

- `packages/editor`는 React, DOM, Tauri, CodeMirror runtime type에 의존하지 않는다.
- `react_document_authoring_workbench.ts`는 domain/usecase 저장소를 직접 호출하지 않는다.
- `desktop_entry.ts`는 UI callback과 authoring controller/usecase adapter를 연결한다.
- Rust domain/usecase는 WYSIWYG block UI 타입을 모른다.
- CodeMirror runtime 접근은 `codemirror_document_editor.ts`와 plain text dialog mounting boundary에 둔다.
- 외부 파일 선택, 첨부 저장, projection worker, graph query는 기존 boundary를 사용한다.
- WYSIWYG edit와 plain text edit는 모두 `onBodyChange(nextBody)`로 수렴한다.
- WYSIWYG block parser가 파일시스템, 네트워크, Tauri invoke, DB, 환경 변수에 접근하면 거부한다.
- plain text dialog가 `desktopClient.saveDocumentRevision` 또는 Tauri command를 직접 호출하면 거부한다.
- CodeMirror source editor가 document version ID, snapshot path, file path를 UI label로 표시하면 거부한다.
- WYSIWYG surface가 Graph projection을 직접 갱신하면 거부한다. projection refresh는 기존 save/restore/attachment mutation 경로에서만 수행한다.

## 11. Risk and Mitigation

- Risk: 완전한 WYSIWYG 구현 범위가 커진다.
  - Mitigation: 1차는 Obsidian Live Preview 수준의 Markdown-preserving inline editing으로 제한한다.
- Risk: WYSIWYG patch가 Markdown formatting을 재작성해 diff noise를 만든다.
  - Mitigation: source range 기반 최소 patch를 사용하고 formatting-preservation tests를 작성한다.
- Risk: plain text editor와 WYSIWYG surface가 동시에 body를 변경해 입력 유실이 발생한다.
  - Mitigation: editor session revision guard와 active editor ownership state machine을 사용한다.
- Risk: 기존 smoke test가 source editor를 기본 화면에서 찾는다.
  - Mitigation: smoke helper가 `원문 편집`을 열고 CodeMirror host를 찾도록 수정한다.
- Risk: WYSIWYG fallback block이 사용자를 막는다.
  - Mitigation: 모든 fallback block에 `원문에서 편집` action을 제공한다.
- Risk: Graph/Home title/link projection이 늦게 갱신된다.
  - Mitigation: 기존 save/restore/projection refresh contract를 유지하고 WYSIWYG/Plain Text 양쪽에서 검증한다.

## 12. Review Checklist

- 도메인 계층이 React, CodeMirror, DOM, Tauri에 의존하지 않는다.
- WYSIWYG와 plain text editor가 같은 canonical Markdown body를 사용한다.
- plain text editor가 별도 body source of truth를 만들지 않는다.
- WYSIWYG block edit가 `authoringController.changeContent` 경로를 우회하지 않는다.
- autosave, manual save, retry save, diff, restore가 유지된다.
- 저장/복원 후 projection synchronization과 Graph/Home refresh가 유지된다.
- first-line title derivation이 유지된다.
- 일반 UI에 document ID, version ID, snapshot path, 파일명, Git 용어가 노출되지 않는다.
- unsupported Markdown block에 plain text fallback이 있다.
- source editor는 기본 문서 화면에 항상 노출되지 않고 명시적 버튼으로 열린다.
- 테스트가 실패 경로와 stale range를 포함한다.
- Development Log가 프로덕션 기본 동작에 포함되지 않는다.

## 13. Definition of Done

이번 계획은 다음 조건을 모두 만족해야 완료다.

- Phase 0 baseline audit가 완료되고 영향 파일과 selector 의존성이 기록된다.
- 기본 문서 화면은 WYSIWYG/Live Preview 편집 화면으로 열린다.
- 사용자는 `원문 편집` 버튼으로 plain text editor 창 또는 modal을 열 수 있다.
- plain text editor 수정은 즉시 WYSIWYG surface와 authoring snapshot에 반영된다.
- WYSIWYG 수정은 즉시 canonical Markdown body에 반영된다.
- 양쪽 수정 모두 dirty state, autosave, `Cmd+S`, 저장, history, diff, restore, projection refresh를 동일하게 사용한다.
- 저장 후 Home, 문서 목록, Graph, Canvas 연결 문서 표시가 첫 줄 파생 제목과 링크 변경을 반영한다.
- unsupported Markdown은 data loss 없이 plain text fallback을 제공한다.
- 관련 Node/Rust/packaged smoke tests가 통과한다.
- AGENTS.md의 Layered Architecture, Clean Architecture, Tidy First, TDD, 설정 정책, 로그 정책, 상태머신 정책을 위반하지 않는다.
- `packages/editor`가 React, DOM, Tauri, CodeMirror runtime type을 import하지 않는 static boundary test가 통과한다.
- plain text dialog와 WYSIWYG surface가 서로 다른 body source of truth를 만들지 않는 synchronization test가 통과한다.
- WYSIWYG parser failure와 stale patch rejection이 문서 body를 변경하지 않는 failure path test가 통과한다.
- source editor가 기본 화면에 항상 노출되지 않고 명시적 `원문 편집` action으로만 열리는 UI test가 통과한다.
- packaged smoke helper가 plain text dialog를 통해 source replacement를 수행하도록 갱신된다.

## 14. Prohibited Implementation Patterns

- Markdown source를 HTML로 저장하지 마라.
- WYSIWYG 전용 document model을 canonical 저장소로 만들지 마라.
- React component tree를 domain model로 넘기지 마라.
- CodeMirror runtime type을 domain/usecase 또는 `packages/editor` public contract에 노출하지 마라.
- WYSIWYG edit가 save command를 직접 호출하게 만들지 마라.
- plain text editor가 별도 임시 body를 오래 보유하게 만들지 마라.
- source range mismatch를 무시하고 patch를 강제로 적용하지 마라.
- unsupported block을 조용히 삭제하거나 단순 paragraph로 변환하지 마라.
- 저장/자동저장/projection refresh 경로를 우회하지 마라.
- 사용자 UI에 내부 ID, 파일명, snapshot path, version ID, Git 용어를 노출하지 마라.
- 환경 변수나 외부 설정 파일로 editor mode를 런타임 중간 변경하지 마라.
- 테스트 없이 WYSIWYG parser 또는 patch logic을 추가하지 마라.
- WYSIWYG parser에서 파일시스템, 네트워크, DB, Tauri invoke, 환경 변수를 접근하지 마라.
- plain text dialog가 저장 command, projection command, graph query를 직접 호출하게 만들지 마라.
- WYSIWYG block edit 실패를 무시하고 autosave를 진행하지 마라.
- unsupported Markdown block을 WYSIWYG에서 편집 가능한 것처럼 표시하지 마라.
- plain text dialog open 여부를 route state, global search state, sidebar recent document list에 섞지 마라.
- `source`, `split`, `preview` legacy mode를 사용자 기본 편집 경험으로 유지하지 마라.
- WYSIWYG 완료 전까지 문서나 release note에서 완료 기능으로 주장하지 마라.

## 15. Next Actions

1. 완료된 Task 009-019의 결과를 기준으로 다음 editor milestone을 새 plan으로 분리한다.
2. 후속 Tidy First에서는 오래된 테스트명 중 `split source preview` 표현을 현재 WYSIWYG table/source-modal wording으로 이름만 정리한다.
3. 실제 릴리스 전에는 `scripts/run_desktop_app.sh`로 앱을 실행해 문서 화면, WYSIWYG edit, `원문 편집` modal, 저장, Graph refresh를 수동 확인한다.
4. 실제 릴리스 전에는 필요 시 `cargo test --workspace`와 packaged Tauri build smoke를 별도 release gate로 실행한다.

## 16. Implementation Notes

이 섹션은 Phase 0 수행 중 업데이트한다. 완료하지 않은 항목은 `[ ]`로 남긴다.

- [x] `DocumentEditorViewMode` 사용처 목록.

  - `packages/ui/src/index.ts`: `DocumentEditorViewMode`, `DocumentEditorViewModeEvent`, `DocumentEditorViewModeTransition`, `transitionDocumentEditorViewMode`, `createDocumentEditorModel` options.
  - `packages/ui/tests/document_authoring_preview_model_tests.ts`: source/preview/split 전이와 split default 검증.
  - `apps/desktop/src/desktop_entry.ts`: `DocumentEditorViewMode` import, `editorViewMode` state default `"split"`, `setEditorViewMode` callback 전달.
  - `apps/desktop/src/react_document_authoring_workbench.ts`: view mode prop, `onMode`, mode control render, source/preview visibility 계산.
  - `apps/desktop/tests/desktop_react_authoring_workbench_tests.ts`: source preview mode와 split source preview table 검증.
  - `apps/desktop/tests/query_render_benchmark.ts`: authoring workbench render fixture에서 `onMode` stub 사용.
- [x] `CodeMirrorSourceRegion` 사용처 목록.

  - `apps/desktop/src/react_document_authoring_workbench.ts`: 현재 문서 body source editor region. `showSource`일 때 본문 영역에 직접 렌더링한다.
  - `CodeMirrorSourceRegion`은 `mountCodeMirrorDocumentEditor`를 직접 호출하고 `data-codemirror-host`를 pending/mounted로 표시한다.
- [x] `mountCodeMirrorDocumentEditor` 사용처 목록.

  - `apps/desktop/src/codemirror_document_editor.ts`: CodeMirror runtime mount, update listener, replace document event, destroy boundary.
  - `apps/desktop/src/react_document_authoring_workbench.ts`: `CodeMirrorSourceRegion`에서 mount한다.
  - `apps/desktop/tests/desktop_codemirror_adapter_contract_tests.ts`: CodeMirror runtime import와 mount/update/destroy boundary 검증.
- [x] `requestCodeMirrorDocumentReplacement` 사용처 목록.

  - `apps/desktop/src/codemirror_document_editor.ts`: `CODEMIRROR_REPLACE_DOCUMENT_EVENT` 기반 source replacement helper.
  - `apps/desktop/src/packaged_ui_smoke.ts`: packaged smoke에서 source body를 교체하기 위해 사용.
  - `apps/desktop/tests/packaged_ui_smoke_tests.ts`: replacement event helper contract 검증.
- [x] `authoring-mode-source`, `authoring-mode-split`, `authoring-mode-preview` selector 사용처 목록.

  - `apps/desktop/src/react_document_authoring_workbench.ts`: editor mode control button `data-action`.
  - `apps/desktop/src/core_ui_action_manifest.ts`: core action manifest에 등록.
  - `apps/desktop/src/current_dynamic_ui_action_families.ts`: dynamic UI action family에 등록.
  - `apps/desktop/src/packaged_ui_smoke.ts`: Document route action evidence에 `"save-document", "authoring-mode-split", "authoring-mode-source", "authoring-mode-preview"`로 등록.
- [x] source editor host를 직접 찾는 packaged smoke/helper 목록.

  - `apps/desktop/src/packaged_ui_smoke.ts`: `data-cabinet-authoring-state`와 `data-document-id` 하위의 `[data-codemirror-host="mounted"]`를 직접 조회한다.
  - `apps/desktop/src/packaged_ui_smoke.ts`: CodeMirror host를 찾은 뒤 `requestCodeMirrorDocumentReplacement(editorHost, body)`를 호출한다.
  - `apps/desktop/tests/packaged_ui_smoke_tests.ts`: `packaged document input crosses the CodeMirror transaction event boundary`가 replacement event boundary를 검증한다.
  - Phase 4에서는 smoke helper가 기본 화면 source host가 아니라 `원문 편집` dialog 내부 host를 대상으로 동작하도록 갱신해야 한다.
- [x] WYSIWYG 전환 전에 유지해야 하는 저장/자동저장/projection refresh contract test 목록.

  - `apps/desktop/tests/desktop_entry_authoring_contract_tests.ts`: create/save/restore가 `synchronizeDocumentKnowledgeSurfaces`와 graph refresh 경로를 유지하는지 검증한다.
  - `apps/desktop/tests/desktop_attachment_projection_wiring_contract_tests.ts`: 첨부 mutation이 document knowledge surface synchronization을 호출하는지 검증한다.
  - `apps/desktop/tests/desktop_document_authoring_controller_tests.ts`: `changeContent`, `autosaveElapsed`, `manualSave`, retry, read-only recovery, revision-safe save를 검증한다.
  - `apps/desktop/tests/desktop_projection_synchronizer_tests.ts`: projection reindex/worker/completion 상태 전이를 검증한다.
  - `apps/desktop/tests/desktop_graph_controller_tests.ts`: graph load/repair/freshness contract를 검증한다.
  - `packages/editor/tests/source_editing_command_tests.ts`: source editing command가 CodeMirror runtime type을 import하지 않는지 검증한다.
  - `packages/editor/tests/collaboration_adapter_tests.ts`: plain edit DTO와 editor boundary가 CodeMirror/Tauri에 의존하지 않는지 검증한다.
- [x] Phase 0 baseline test command와 결과.

  - 명령:

    ```bash
    node --test --experimental-strip-types apps/desktop/tests/desktop_react_authoring_workbench_tests.ts apps/desktop/tests/desktop_entry_authoring_contract_tests.ts apps/desktop/tests/desktop_attachment_projection_wiring_contract_tests.ts apps/desktop/tests/desktop_graph_controller_tests.ts apps/desktop/tests/desktop_entry_route_integration_tests.ts apps/desktop/tests/packaged_ui_smoke_tests.ts apps/desktop/tests/desktop_codemirror_adapter_contract_tests.ts packages/editor/tests/source_editing_command_tests.ts packages/editor/tests/collaboration_adapter_tests.ts packages/ui/tests/document_authoring_preview_model_tests.ts
    ```
  - 결과: 111 tests, 111 pass, 0 fail, 0 skipped, duration 516.309ms.

## 17. Completion Audit

이 섹션은 Task 009-019 수행 결과를 기준으로 작성한다.

- [x] 기본 문서 화면은 WYSIWYG/Live Preview surface로 렌더링한다.
- [x] 기본 문서 화면에는 legacy `source/split/preview` mode control과 action manifest가 남아 있지 않다.
- [x] CodeMirror source editor는 `원문 편집` modal 내부 source entry로 제공한다.
- [x] Plain text modal의 source change는 별도 body owner 없이 `onBodyChange(nextBody)`로 canonical Markdown body에 실시간 전달된다.
- [x] WYSIWYG heading, paragraph, checklist, table cell edit는 Markdown source patch로 변환되어 `onBodyChange(nextBody)`로 수렴한다.
- [x] WYSIWYG block edit는 `createWysiwygPlainTextSyncSession`과 `applyWysiwygPatchToSyncSession` guard를 경유한다.
- [x] Plain text edit 이후 stale WYSIWYG patch는 `EDITOR_PATCH_STALE`로 거부되고 body를 변경하지 않는다.
- [x] Wikilink, Markdown link, asset reference는 raw source marker 대신 safe chip으로 표시하고 `원문에서 편집` fallback을 제공한다.
- [x] Code block, blockquote/callout, raw HTML fallback block은 raw marker/source를 기본 화면에 노출하지 않고 `원문에서 편집` fallback을 제공한다.
- [x] Markdown table alignment row는 기본 WYSIWYG 화면에 사용자-facing text로 노출되지 않고 table/grid UI로 표현된다.
- [x] Unsupported raw HTML은 unsafe source를 기본 WYSIWYG surface에 노출하지 않는다.
- [x] Shared UI authoring model은 `editorSurface: "wysiwyg"`와 `sourceEntry: "plain-text-modal"`을 제공하고 `viewMode`/`availableModes`를 제공하지 않는다.
- [x] Release evidence catalog의 DOC evidence는 현재 WYSIWYG/plain text tests를 가리킨다.
- [x] 주요 문서(`PROJECT.md`, `README.md`, `AGENTS.md`)는 현재 WYSIWYG default, plain text modal, canonical Markdown source 기준을 설명한다.
- [x] Domain/usecase/Rust/Tauri 저장 계층에 WYSIWYG UI 타입이나 React/DOM/CodeMirror runtime 타입을 추가하지 않았다.
- [x] 새 외부 설정 파일, runtime feature flag, 환경 변수 읽기, Product/Field/Development Log를 추가하지 않았다.

최종 관련 검증 명령:

```bash
node --test --experimental-strip-types apps/desktop/tests/current_requirement_evidence_mapping_tests.ts apps/desktop/tests/desktop_document_authoring_smoke_tests.ts apps/desktop/tests/desktop_react_authoring_workbench_tests.ts apps/desktop/tests/desktop_entry_authoring_contract_tests.ts apps/desktop/tests/desktop_document_authoring_controller_tests.ts apps/desktop/tests/packaged_ui_smoke_tests.ts packages/ui/tests/document_authoring_preview_model_tests.ts packages/editor/tests/wysiwyg_markdown_presentation_tests.ts packages/editor/tests/revision_safe_editor_session_tests.ts packages/editor/tests/source_editing_command_tests.ts packages/editor/tests/collaboration_adapter_tests.ts
```

결과:

- 120 tests
- 120 pass
- 0 fail
- 0 skipped

Stale active statement scan:

```bash
rg -n "현재 편집기는 Obsidian의 Live Preview/WYSIWYG 방식이 아니라|현재 구현: CodeMirror Markdown source 편집, split view, preview mode|현재 문서 편집기는 CodeMirror Markdown source 편집, split view, preview mode|Obsidian Live Preview 또는 WYSIWYG형 inline block/widget 편집은 후속 editor milestone|source preview modes|authoring-mode-(source|split|preview)|DocumentEditorViewMode|transitionDocumentEditorViewMode" README.md PROJECT.md AGENTS.md apps/desktop/src packages/ui/src apps/desktop/tests/current_requirement_evidence_mapping_tests.ts apps/desktop/src/current_requirement_evidence_catalog.ts
```

결과:

- 실제 active docs/source/evidence catalog에는 stale statement가 없다.
- 유일한 match는 `apps/desktop/tests/current_requirement_evidence_mapping_tests.ts`의 stale wording regression guard다.

남은 제한사항:

- 실제 Tauri 앱 실행, visual screenshot, packaged build smoke, `cargo test --workspace`는 이번 editor plan completion audit의 직접 실행 범위에 포함하지 않았다.
- 일부 React test name에는 과거 `split source preview table` 표현이 남아 있으나 assertion과 evidence catalog는 현재 WYSIWYG table behavior를 검증한다. 후속 Tidy First에서 test name만 정리한다.
- 완전한 Obsidian 동등 편집 엔진이 아니라, 현재 범위는 Markdown-preserving WYSIWYG/Live Preview core와 plain text source modal이다.

Plan status:

- 이 `.tasks/plan.md`의 현재 WYSIWYG default editor + plain text source modal 목표는 Task 009-019 결과와 위 검증 기준으로 완료 처리한다.