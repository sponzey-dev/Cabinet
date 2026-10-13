# Phase 015 Development Plan: Document Attachments and Knowledge Topology Normalization

## 0. Document Status

- Status: `planned`
- Product scope: macOS single-user local desktop application
- Primary goal: normalize document attachment and knowledge topology workflows that are visible in the UI but do not complete reliably as real user journeys
- Source of truth priority: `AGENTS.md` -> `PROJECT.md` -> this plan -> current source code -> historical task evidence
- Historical reference: `.tasks/phase001/plan.md` and its completed task records
- Historical evidence rule: previous completion markers do not prove the current runtime behavior. A user-reported failure reopens the affected acceptance criterion until a packaged macOS journey reproduces and verifies it.
- Deferred scope: Windows, Linux, Web, iOS, Android, multi-user hosting, SaaS, real-time collaboration, RBAC, SSO, and server administration

This plan replaces no product contract. It narrows the next execution phase to two connected capabilities: files attached to documents and the topology derived from document links, backlinks, attachments, external references, and canvas relations. It preserves the existing version store, asset object store, graph projection, and Clean Architecture boundaries unless a failing contract test proves that a boundary is incorrect.

### 0.1 Conflict-resolution rules

- Apply `AGENTS.md` when this plan and another project document disagree about architecture, configuration, logging, testing, or current product scope.
- Treat macOS as the current implementation and release-verification target, while keeping domain, usecase, and port contracts platform-neutral.
- Treat references to the current UI and native adapter as present implementation locations, not as permission to import framework or platform types into inner layers.
- Treat a user-observed runtime failure as stronger evidence than an old completion checkbox or source-string audit.
- Do not expand this phase into deferred platforms or server products to satisfy portability. Preserve portability through ports and adapters instead.
- Record an architecture decision before changing a durable schema, adding a runtime dependency, or changing attachment/version semantics.

## 1. Project Goal

Sponzey Cabinet shall provide a dependable personal knowledge workspace in which a user can attach files to the currently open document and explore the resulting knowledge topology without understanding internal identifiers, storage paths, projection records, or version-store implementation details.

The completed experience shall satisfy all of the following:

1. A user opens a document, chooses one or more local files, observes clear progress, and sees each successfully attached file in that document without leaving the document workspace.
2. The same attachment remains visible after document navigation and application restart.
3. Preview, open with the default macOS application, retry, cancel, unlink, and add-existing-asset actions have explicit success, empty, failure, and recovery states.
4. Attachment changes create document revisions and participate in history, diff, restore, backup, and projection reconciliation according to `PROJECT.md`.
5. Unlinking removes only the document association. It never deletes a shared asset object implicitly.
6. The Graph route displays actual durable topology derived from the authoritative current document versions. It never displays decorative fixtures or guessed links.
7. The document workspace displays a functional local graph centered on the current document. The existing decorative knowledge-map placeholder is removed.
8. The global graph displays a bounded workspace topology and supports progressive expansion rather than rendering the entire vault without limits.
9. Both graph modes support pan, zoom, fit, selection, search, filtering, neighbor emphasis, recentering, and opening the selected document.
10. Graph labels use the first physical Markdown line as the document title and never fall back to internal IDs, filenames, object hashes, or storage paths.
11. The visual language remains recognizable to Obsidian users through a calm spatial graph, local/global modes, neighbor emphasis, and direct document navigation, while using Cabinet's denser, neutral, document-first design.
12. User-facing attachment metadata and graph queries meet p95 300ms under the profiles defined in this plan.

## 2. Current Plan Assessment

### 2.1 Existing strengths to preserve

- The native application already registers the macOS file dialog plugin and the attachment-related Tauri commands.
- Asset selection returns opaque handles rather than exposing raw filesystem paths to the UI.
- Asset import, status polling, cancellation, metadata query, preview, external open, link, and unlink ports already exist.
- The asset controller performs a current-version read before each selected file and requires durable list readback before reporting completion.
- Native attachment and graph runtimes use the local application-data directory and do not require an external database, Git CLI, Node.js, or a search server at product runtime.
- The graph domain already distinguishes document, unresolved-link, attachment, and external-link nodes, and distinguishes document-link, attachment-reference, external-reference, and canvas-relation edges.
- Local and global graph query controllers already represent loading, ready, empty, stale, repairing, and failed states.
- Projection freshness and repair commands already exist.
- Current focused unit and render tests pass when executed with Node's type stripping:

```text
node --experimental-strip-types --test \
  apps/desktop/tests/desktop_asset_controller_tests.ts \
  apps/desktop/tests/tauri_asset_import_transport_tests.ts \
  apps/desktop/tests/desktop_graph_controller_tests.ts \
  apps/desktop/tests/desktop_react_exploration_surfaces_tests.ts \
  apps/desktop/tests/graph_display_presenter_tests.ts

result: 54 passed, 0 failed
```

### 2.2 Confirmed gaps

- Passing controller and static-render tests do not prove that the packaged application opens the real file picker, imports bytes, commits the document attachment revision, refreshes the visible panel, and survives restart.
- Existing package evidence can be satisfied through fixture mode and report flags. It does not constitute a manual-file-picker or native-automation journey for the reported failure.
- The attachment panel collapses multiple native operation states into a generic `Importing` label. It cannot explain validation, storage, linking, conflict, cancellation, cleanup, or recovery states to the user.
- Retry currently risks starting a new selection flow without preserving a clear retry contract for the failed operation.
- File picker cancellation and import cancellation are not presented as distinct user outcomes.
- Multi-file import is executed sequentially, but the UI does not expose per-file progress or partial success.
- The UI lacks drag-and-drop attachment and add-existing-asset flows in the document workspace, even though workspace asset listing and linking contracts exist.
- Attachment-only revision, diff, restore, and graph-reindex outcomes are not proven by one packaged end-to-end test.
- The global topology currently uses a hand-written circular coordinate function. It is not a topology-aware layout and does not adapt to clusters, degree, or graph size.
- Graph zoom changes calculated coordinates but does not provide a proper camera with pointer pan, wheel/pinch zoom, stable fit-to-bounds, drag, or keyboard-accessible navigation.
- Edges and interactive node controls are rendered by separate coordinate mechanisms, creating a risk of visual desynchronization and clipping.
- The document knowledge map is decorative and inaccessible rather than a real local graph.
- Graph presentation can resolve labels from recent documents rather than from a complete safe display projection. Nodes outside the recent-document list can therefore lose their correct title.
- Existing graph tests verify strings, actions, and supplied view models. They do not verify a durable source-document edit producing an edge, a node title update propagating, or an attachment producing and removing an attachment edge.
- Existing topology controls contain text glyphs where familiar icons and tooltips are required.
- Current graph labels are too small for reliable desktop reading and do not provide a DOM-based accessible alternative to the visual canvas.

### 2.3 Planning conclusion

The next phase shall not mark attachment or topology complete based on source presence, controller tests, or static markup. Completion requires authoritative data, stateful UI, packaged macOS interaction, restart readback, and visual inspection. Attachment normalization must precede attachment-node topology acceptance because the graph can only be correct after the document-to-asset association is durable.

### 2.4 Review findings resolved by this revision

- The original plan named a preferred graph implementation too early. This revision replaces that prescription with a renderer-neutral port and a measurable dependency selection gate.
- The original plan listed phases in order but did not define formal entry gates. This revision adds a phase dependency and exit-gate matrix.
- The original plan described three log classes but did not define purpose, allowed data, forbidden data, location, example, and review rule for each class. Section 12 now defines all six items.
- The original plan described state sequences but did not enumerate events, guards, side effects, and failure results. Section 10 now defines transition tables.
- The original plan did not map every product requirement to phases and evidence. Section 18 now includes requirement traceability.
- The original plan contained detailed UI technology observations. These remain current-state evidence only; all new inner-layer contracts and task acceptance criteria are technology-neutral.

## 3. Scope and Terminology

### 3.1 In scope

- File picker attachment from the current document
- Drag-and-drop files onto the current document attachment surface
- Linking an existing workspace asset to the current document
- Per-file validation, progress, cancellation, retry, partial-success reporting, preview, external open, and unlink
- Attachment-only revision, history, diff, restore, backup, and restart readback
- Local graph centered on the current document
- Global graph for the active workspace
- Durable link, backlink, unresolved-link, attachment, external-reference, and canvas-relation topology
- Safe display labels and breadcrumbs
- Topology renderer, layout worker, camera, selection, filtering, search, and navigation
- Cabinet-specific visual design and accessibility
- Performance, recovery, security, and packaged macOS release evidence

### 3.2 Explicitly excluded

- Asset binary editing inside Cabinet
- Implicit deletion of unlinked asset objects
- Cloud upload, remote object storage, or server synchronization
- Real-time multi-user graph updates
- SaaS graph analytics or organization-wide topology
- Windows/Linux packaging certification
- Web/mobile graph implementation
- A Canvas redesign; Canvas relations must remain compatible and visible in topology, but Canvas editing is not expanded in this phase
- Three-dimensional topology
- Hand-written graph physics or layout algorithms

### 3.3 Terminology

- `Attachment`: a versioned association between a document revision and an asset object.
- `Asset`: immutable or versioned file content and safe metadata stored separately from Markdown.
- `Unlink`: remove one document-to-asset association by creating a new document revision.
- `Delete`: remove an asset object only through a separate, reference-count-aware asset-library operation. Delete is not part of document unlink.
- `Topology`: the durable knowledge graph projection, not a decorative UI pattern.
- `Local Graph`: a bounded graph centered on the current document with configurable depth and direction.
- `Global Graph`: a bounded, progressively loadable workspace graph without a required center document.
- `Display Projection`: safe user-facing node title, kind, breadcrumb, availability, and navigation capability resolved independently of internal identity.
- `Camera State`: viewport center, zoom, and fit mode. It is UI state and never changes graph truth.
- `Layout State`: graph positions generated from nodes and edges. It is replaceable presentation state and never becomes the authoritative graph.
- `Primary Commit`: the single durable compare-and-set transition after which cancellation cannot truthfully claim that no document change occurred.
- `Operation Journal`: a durable, idempotent record of attachment or repair progress that contains no file bytes or user-visible path.
- `Evidence`: an executed test result, durable readback, measured benchmark, screenshot, or manual release record tied to a command and build identity.

## 4. Architecture Direction

### 4.1 Dependency direction

```text
Presentation Surface -> UI Controller -> UseCase Input/Output -> Domain + Ports
Platform Command Adapter -> UseCase -> Asset/Document/Graph Ports
Filesystem/Object/Projection Adapters -> Ports
Graph Renderer Adapter -> Graph Presentation Model
Layout Worker Adapter -> Layout Port
```

The names in this diagram describe current outer adapters. The enforceable rule is:

```text
Presentation -> Application -> Domain
Infrastructure -> Application Port
Composition Root -> Concrete Adapters + Application
```

The following directions are forbidden:

```text
Domain -> UI framework/platform bridge/renderer library/filesystem
UseCase -> file picker or renderer
Graph renderer -> document repository
Attachment component -> raw invoke or raw filesystem path
Layout result -> durable graph store
```

### 4.2 Attachment boundaries

- Keep file selection in the active platform adapter.
- Convert selected paths to opaque handles before crossing into presentation code.
- Keep validation policy in domain/usecase code, not in a UI component.
- Keep byte staging, hashing, object publication, metadata persistence, and association writes behind ports.
- Treat document revision commit as the linearization point for attachment association changes.
- Make operation status queryable after UI remount and app restart.
- Return stable error codes and repair requirements; map them to Korean user messages only in the presenter.
- Never place raw file bytes, absolute paths, object-store paths, version tokens, or hashes in visible UI state.

### 4.3 Graph boundaries

- Keep durable node and edge identity in the domain graph.
- Add or complete a graph display-query output that includes safe labels for every returned node. Do not resolve graph labels from `recentDocuments`.
- Keep graph filtering by domain kind in query/usecase input; keep purely visual emphasis in the presentation layer.
- Introduce a renderer-neutral topology presentation model containing node key, safe title, kind, degree, selected/center state, navigation capability, and edge endpoints/kind.
- Define a `GraphLayoutPort` consumed by the graph presentation controller. Implement it with a proven graph engine adapter.
- Select a proven graph model, renderer, and topology-aware layout engine through the dependency gate in Section 4.5. Do not bind this plan's application contracts to a named vendor or framework.
- Reject any candidate that cannot run layout away from the primary interaction thread, dispose all resources, render the standard profile, or support a nonvisual companion representation.
- Keep a semantic companion list for keyboard and screen-reader access because a visual graph surface alone is not an accessible document-navigation interface.

### 4.4 Authoritative consistency

For every document revision `R`, the following projections shall report either `R` or an explicit stale/recovery state:

- current document
- title and breadcrumb
- history head
- attachment associations
- search index
- outgoing links and backlinks
- local/global graph projection
- canvas relation projection where applicable

The UI shall never combine attachment results from revision `R` with topology results from an older revision without displaying the stale state and offering repair.

### 4.5 Renderer and layout dependency selection gate

Evaluate at least two maintained candidates against the same adapter prototype. Record the decision and evidence before production integration.

Mandatory criteria:

1. License permits local desktop distribution.
2. Package or binary provenance is auditable and version-pinnable.
3. Node and edge data enter through plain renderer-neutral DTOs.
4. Layout can execute outside the primary UI interaction thread or in bounded cooperative slices.
5. Camera supports pan, zoom, fit, and deterministic test control.
6. Renderer exposes complete cleanup for workers, observers, event listeners, and graphics resources.
7. The standard 1,000-node first-paint target and the 10,000-node stress stability target pass.
8. Reduced-motion mode can bypass animated settling.
9. Selection and navigation events can synchronize with a semantic companion list.
10. Unsupported graphics acceleration produces a detectable failure and allows a list fallback.

Decision outcomes:

- `Accepted`: all mandatory criteria pass and the architecture review confirms no dependency leakage.
- `Rejected`: one mandatory criterion fails; retain the evidence and evaluate the next candidate.
- `Blocked`: no candidate passes; stop implementation and report the failed criteria instead of hand-writing graph physics.

### 4.6 Required application ports

The exact language syntax is implementation-defined, but each contract shall provide explicit inputs and outputs equivalent to the following:

```text
SelectAttachmentSources:
  input: selection policy
  output: cancelled | opaque source descriptors

ExecuteAttachmentOperation:
  input: workspace, document, opaque source, operation identity, expected current revision
  output: operation identity, current state, retryability, recovery requirement

QueryAttachmentOperation:
  input: workspace, operation identity
  output: immutable operation snapshot

ListDocumentAttachments:
  input: workspace, document, cursor, limit
  output: revision-tagged safe metadata page

MutateAttachmentAssociation:
  input: attach/link/unlink command, asset identity, expected current revision, operation identity
  output: new revision identity, mutation delta, projection status

QueryKnowledgeTopology:
  input: workspace, local/global scope, center, depth, direction, node-kind filter, cursor, limits
  output: revision-tagged nodes, edges, safe display data, freshness, next cursor

LayoutTopology:
  input: renderer-neutral nodes, edges, pinned positions, layout policy, cancellation token
  output: positions, completion status, measurement

RenderTopology:
  input: presentation model, camera state, interaction callbacks
  output: lifecycle handle with update, focus, fit, and dispose
```

All external dependencies must be replaceable with fakes through these ports. Usecases shall never receive platform events, file objects, framework contexts, renderer instances, or database rows.

## 5. User Experience Contract

### 5.1 Document attachment surface

- Place attachment controls in the document inspector's `첨부 파일` tab and provide a compact paperclip action in the document toolbar.
- Keep the editor as the primary surface. Do not stack a large attachment card below the editor.
- The primary action is `파일 첨부`; use a Paperclip or Plus icon with a tooltip, not an unexplained text glyph.
- Support a drop target only while files are dragged over the document workspace. Do not show a permanent oversized upload zone.
- After selection, show a compact operation queue with one row per file: filename, safe type, size, stage, progress when measurable, and cancel/retry action.
- Present partial success precisely: completed files remain attached while failed files expose their own reason and retry action.
- Present unsupported type as preview unsupported, not import unsupported, unless security policy rejects the file.
- Reject zero-byte, over-limit, unreadable, unsafe-source, or changed-source files with distinct messages.
- Preserve filename for display but never show its original directory.
- After completion, select the newly attached item and announce completion through an `aria-live` status.
- Preview supported images, bounded text, and PDF metadata inside a modal or inspector overlay with focus restoration. Open unsupported content in the default macOS application.
- Confirm unlink with the document title and attachment label, while clearly stating that the stored file is not deleted.
- Provide `기존 파일 연결` from the workspace asset library, with search and pagination, without forcing a second binary import.
- History and diff shall show attachment added, removed, relabeled, and unavailable states.

### 5.2 Topology surface

- Keep `그래프` as a full route for global and focused exploration.
- Add `로컬 그래프` to the document inspector or a resizable secondary pane. Replace the current decorative map completely.
- Default local graph depth is 1, direction is both, unresolved links are visible, attachment nodes are visible, and external links are hidden until enabled.
- Default global graph loads a bounded initial page and progressively expands by explicit user action or viewport policy.
- Clicking a document node selects it; double click or Enter opens it; `로컬 그래프로 보기` recenters around it.
- Clicking an attachment node opens its detail/preview action surface, not a document route.
- Hover or keyboard focus emphasizes immediate neighbors and de-emphasizes unrelated nodes.
- Search locates nodes by safe title and breadcrumb only. Internal IDs never participate in visible matching or display.
- Controls include mode, depth, direction, node-kind filters, search, zoom in/out, fit, reset layout, pause/resume layout, and projection repair when stale.
- Pan uses pointer drag on empty space. Zoom uses wheel/pinch and accessible buttons. Node drag pins a node for the current session and does not mutate durable graph data.
- Provide an adjacent accessible result list synchronized with selection and filters.
- Preserve camera/filter preferences per workspace in local UI settings, but do not preserve stale node positions as authoritative data.
- Empty topology distinguishes `문서가 없음`, `연결이 없음`, and `필터 결과 없음`.
- Stale, failed, and repairing states remain visible over the last valid graph when safe; they never appear as a blank successful canvas.

### 5.3 Cabinet visual language

- Use a quiet neutral work surface with high-contrast ink text, restrained teal for selection/active state, amber for unresolved/stale state, and red only for destructive/error state.
- Use node shape and line style in addition to color: document circle, attachment rounded square, unresolved dashed ring, external diamond, canvas relation outlined hexagon or equivalent supported renderer glyph.
- Keep cards at 8px radius or less and avoid cards inside cards.
- Use dense desktop spacing, 12px minimum supporting text, and 14px minimum actionable labels.
- Use the existing application typography and Korean locale. Do not introduce editorial serif fonts into operational controls.
- Use the project's established icon system in semantic controls and provide tooltips for unfamiliar actions.
- Use motion only for layout settlement, neighbor emphasis, and panel transitions. Respect `prefers-reduced-motion`; reduced mode skips animated layout and uses deterministic initial positions.
- Keep graph labels legible at normal zoom and hide lower-priority labels by semantic zoom instead of reducing text below readable size.
- Maintain stable toolbar dimensions so selection, layout, loading, or status text cannot shift controls off-screen.

## 6. Development Principles

### 6.1 TDD

For every behavior slice:

1. Write a failing domain, usecase, controller, adapter, or packaged journey test.
2. Confirm the failure is caused by the missing behavior, not by test setup.
3. Implement the minimum code that passes the test.
4. Run the focused suite.
5. Perform structural cleanup separately.
6. Run the full affected suite and architecture audits.

### 6.2 Tidy First

- Separate renderer extraction, type renaming, test-fixture cleanup, and dead decorative-map removal from behavior changes.
- Do not combine dependency introduction, graph DTO changes, and final visual styling in one review slice.
- Preserve behavior during each cleanup commit and prove it with the existing tests.
- Record every intentional behavior change in the task completion report.

### 6.3 Configuration

- Read environment and platform paths once in the composition root.
- Keep attachment limits, preview limits, graph query bounds, layout budgets, and debug-log policy in immutable config/policy objects.
- Supply defaults that require no manual configuration after installation.
- Do not add user-edited config files, runtime environment mutation, global config singletons, or hidden `process.env` access.

### 6.4 Logging

- Classify every new event as Product, Field Debug, or Development.
- Log identifiers only in masked or stable non-sensitive form.
- Never log document body, file bytes, absolute path, filename in Product Log, raw search text, or graph node titles.
- Development renderer metrics must not be enabled by default in production.

### 6.5 Phase dependency and exit gates

Do not begin a dependent phase until every mandatory exit gate of its predecessor is evidenced. A failing gate reopens the predecessor and blocks downstream completion.

| Phase | Entry condition                                 | Mandatory exit gate                                                                                      | Blocks                              |
| ----- | ----------------------------------------------- | -------------------------------------------------------------------------------------------------------- | ----------------------------------- |
| 0     | plan approved for execution                     | reproducible attachment and topology failures; honest packaged evidence validator; clean-profile fixture | 1-7                                 |
| 1     | Phase 0 evidence harness passes                 | exhaustive attachment transition tests; idempotent retry; cancel and recovery semantics                  | 2-3                                 |
| 2     | Phase 1 state contract frozen                   | picker/drop/existing-link UI journeys; per-file outcome; route-remount readback                          | 3 and attachment portions of 6-7    |
| 3     | Phases 1-2 pass                                 | attachment revision/diff/restore/recovery convergence and restart tests                                  | attachment topology acceptance in 4 |
| 4     | Phase 3 authoritative attachment semantics pass | relation writers and complete safe display projection; bounded local/global queries                      | 5-6                                 |
| 5     | Phase 4 renderer-neutral DTO frozen             | dependency decision accepted; adapter lifecycle, fallback, and performance tests pass                    | 6                                   |
| 6     | Phase 5 adapter gate passes                     | real local/global topology UX, accessibility, visual, and interaction evidence                           | 7                                   |
| 7     | Phases 0-6 pass                                 | clean-profile packaged release journey, security, recovery, and performance gates                        | plan completion                     |

### 6.6 Review-slice rules

- Limit each implementation task to two or three functional units plus tests and validation.
- Identify the affected layer and owning port before editing.
- Keep schema migration, domain behavior, adapter wiring, and UI polish in separate review slices.
- Require a rollback statement for dependency, durable schema, migration, and projection changes.
- Require a compatibility statement for every DTO or serialized format change.
- Mark a task complete only when its checked evidence was executed against the changed build.
- Do not carry a known failing test into the next task.

## 7. Implementation Phases

## Phase 0. Reproducible Runtime Baseline and Honest Evidence

- Goal: turn the reported failures into deterministic failing tests and prevent static markup or fixture flags from being accepted as product evidence.
- Scope:
  - Capture the current attachment picker/import failure on a clean local profile.
  - Capture current graph defects: decorative local map, circular layout, unavailable controls, label fallback, and missing interactions.
  - Define real packaged macOS journey evidence and screenshot baselines.
- Required Changes:
  - Add a test profile factory that creates an isolated application-data root without changing runtime environment variables mid-process.
  - Add a native test-file fixture through an explicit test adapter. Keep production picker behavior unchanged.
  - Split smoke evidence into `controller_contract`, `native_runtime`, `packaged_ui_interaction`, `restart_readback`, and `visual_inspection`; no single boolean can substitute for these layers.
  - Make the packaged smoke fail unless it observes the imported asset in a document query after completion and again after restart.
  - Add graph fixture creation through real document saves containing Wikilinks, Markdown links, attachment associations, unresolved targets, and canvas relations.
  - Record desktop screenshots at 1440x900 and 1024x768 for attachment and graph routes. Record cropped evidence for modal and error states.
- Architecture Notes:
  - Test fixtures enter through adapter or bootstrap test seams only.
  - Product code shall not branch on test filenames, paths, or UI selectors.
  - Smoke report validation remains outside domain logic.
- TDD Requirements:
  - First failing test: selecting a fixture file, importing it, querying document assets, restarting runtime, and querying the same association.
  - First failing graph test: edit a source document to add `[[Target]]`, run projection, and assert a display-labeled edge appears in local and global queries.
  - Add a negative test proving a literal report flag without durable readback is rejected.
- Configuration Rules:
  - Test profile root is a constructor argument.
  - No test mutates `HOME`, app-data environment variables, or feature flags after startup.
- Logging Rules:
  - Product Log: no new logs in this phase except stable packaged journey failure stage.
  - Field Debug Log: disabled.
  - Development Log: permit test stage and duration; exclude fixture path and filename.
- State Management:
  - Package journey state: `Preparing -> Launching -> Acting -> Verifying -> Restarting -> VerifyingRestart -> Completed | Failed`.
- Validation:
  - Run the repository's focused presentation/controller suite and record the exact command and result.
  - Run native attachment and graph runtime tests.
  - Confirm the new packaged journey fails against at least one reproduced defect before implementation.
- Done Criteria:
  - Every reported defect has a reproducible test or a documented visual assertion.
  - Smoke evidence cannot pass from source-string checks or self-reported booleans alone.
  - Clean-profile and restart evidence paths are executable on macOS.
- Risks:
  - Native file dialogs are difficult to automate. Use an explicit test picker adapter for deterministic CI and retain one manual release checklist item for the real macOS dialog.

## Phase 1. Attachment Operation Contract and State Machine

- Goal: represent each attachment operation accurately from selection through durable association and recovery.
- Scope:
  - File selection and validation contract
  - Per-file import operation state
  - Retry, cancellation, idempotency, conflict, and recovery
- Required Changes:
  - Align UI/controller states with native states: `Selected`, `Validating`, `Staging`, `Hashing`, `PublishingObject`, `PersistingMetadata`, `PreparingRevision`, `Associating`, `Projecting`, `Verifying`, and terminal states.
  - Introduce a per-file operation view model. Do not use one aggregate `Importing` flag for multiple files.
  - Preserve `operationId`, safe filename, stage, retryability, and recovery requirement across component remount.
  - Distinguish picker cancellation from operation cancellation and failure.
  - Define retry semantics: retry the same operation when native state permits; create a new operation only after a terminal non-resumable failure and an explicit new attempt.
  - Refresh the expected current version before each association commit and report version conflict without discarding already completed files.
  - Add cancel guards so cancellation before primary commit cleans staging, while cancellation after primary commit proceeds to verification/recovery instead of lying about rollback.
- Architecture Notes:
  - State transition rules belong in domain/usecase code.
  - Presentation code receives immutable operation snapshots and emits events.
  - Native status polling or event subscription remains an adapter concern.
  - Operation journal persistence remains behind a port.
- TDD Requirements:
  - Test all allowed transitions and reject invalid transitions with stable error codes.
  - Test duplicate operation replay, conflict, cancel-before-commit, cancel-after-commit, and startup recovery.
  - Test two selected files where one completes and one fails.
  - Test unreadable, zero-byte, over-limit, source-changed, and unsafe-source inputs.
- Configuration Rules:
  - Inject immutable file-size, chunk-size, polling, timeout, and allowed-source policies.
  - Poll timing uses an injected scheduler/clock in tests.
- Logging Rules:
  - Product Log: `document.attachment.started`, `completed`, `failed`, `cancelled`, `recovery_required`; include masked operation/document identity, stage, error code, duration bucket, and file count only.
  - Field Debug Log: optional bounded stage transitions, chunk count, and retry count; no path or filename.
  - Development Log: fake port calls and transition detail; production-disabled.
- State Management:
  - Use the explicit state machine defined in Section 10.1.
- Validation:
  - Property-test terminal-state idempotency.
  - Inject failure before and after object publication, metadata persistence, revision commit, association projection, and graph projection.
- Done Criteria:
  - The UI can explain every native operation state without boolean combinations.
  - Retrying the same operation cannot duplicate an asset association or revision.
  - Partial multi-file outcomes are deterministic and test-covered.
- Risks:
  - Existing native and UI state vocabularies differ. Add a mapper with exhaustive matching and fail compilation/test when a native state is added without presentation handling.

## Phase 2. Document Attachment UI End-to-End

- Goal: make every basic attachment action complete from the document UI and remain correct after navigation and restart.
- Scope:
  - File picker and drag-and-drop import
  - Existing asset linking
  - List, preview, open, unlink, retry, and cancellation
- Required Changes:
  - Connect the document toolbar and inspector actions to the same attachment controller.
  - Add drag-enter/leave/drop handling that passes selected files through the platform picker/import adapter contract; do not read bytes in presentation code.
  - Add an existing-asset chooser using workspace asset pagination and safe metadata search.
  - Render per-file operation rows with stage-specific Korean labels and actionable errors.
  - Refresh document asset list, current document version, history head, diff availability, and graph freshness after a terminal mutation.
  - Keep the latest completed items visible when another file fails.
  - Ensure preview capability controls are enabled only after detail readback.
  - Restore focus after preview and unlink confirmation.
  - Keep user-visible text free of asset IDs, document IDs, hashes, version tokens, and paths.
- Architecture Notes:
  - Drop events are adapter input and produce opaque import descriptors.
  - Existing-asset search calls a bounded query usecase.
  - UI presenters map stable error codes to messages and actions.
  - The presentation surface does not call a platform command bridge directly.
- TDD Requirements:
  - Render and interaction tests for selecting, importing, partial success, retry, cancel, preview, external open, and unlink.
  - Controller test for navigation away and back while an operation is active.
  - Integration test for attachment-only revision and immediate history refresh.
  - Packaged test for add, visible readback, restart readback, preview/open, unlink, and second restart.
- Configuration Rules:
  - No new external configuration.
  - UI receives immutable capability and policy summaries from composition root.
- Logging Rules:
  - Product Log only at usecase terminal boundaries, not button clicks.
  - Field Debug Log may record masked surface generation and operation state when explicitly enabled.
  - Development Log may record dropped file count, never names or paths.
- State Management:
  - Attachment surface: `Idle -> Selecting -> Operating -> Partial | Completed | Failed | RecoveryRequired`.
  - Preview: `Closed -> Loading -> Ready | Unsupported | Failed -> Closed`.
  - Unlink dialog: `Closed -> Confirming -> Unlinking -> Completed | Failed`.
- Validation:
  - Keyboard-only flow from toolbar to picker trigger, item selection, preview close, and unlink confirmation.
  - VoiceOver labels for action controls and live status.
  - Visual screenshots at both target desktop viewports.
- Done Criteria:
  - A user can complete all scoped actions without visiting the Assets route.
  - Attachment state survives route changes and restart.
  - No completed operation disappears because another file failed.
  - Unlink never deletes a shared object.
- Risks:
  - Drag-and-drop platform behavior can differ from picker behavior. Normalize both to one opaque selection contract and run separate adapter tests.

## Phase 3. Attachment Version, Diff, Restore, and Projection Consistency

- Goal: guarantee that attachment UI actions are document-version operations and topology reflects the same authoritative revision.
- Scope:
  - Attachment-only revision semantics
  - Diff and restore semantics
  - Projection reconciliation and startup recovery
- Required Changes:
  - Verify or complete attachment snapshots in immutable document versions, including `Known` and `LegacyUnknown` states.
  - Ensure attach, link-existing, relabel, and unlink append revisions with compare-and-set current guards.
  - Expose attachment added/removed/relabeled/unavailable deltas in diff results.
  - Restore known attachment snapshots exactly; preserve current associations for legacy-unknown snapshots.
  - Trigger and verify attachment, search, link, backlink, local graph, and global graph projection updates after primary commit.
  - Persist recovery checkpoints for projection failure after primary commit.
  - Reconcile unreferenced staged objects without deleting referenced objects.
- Architecture Notes:
  - Version store is authoritative; association catalog and graph are revision-tagged projections.
  - Restore preview remains read-only.
  - Asset availability policy belongs in usecase/domain code.
- TDD Requirements:
  - Attachment-only history append and diff tests.
  - Restore known, legacy unknown, and missing-object tests.
  - Failure injection at every commit and projection boundary.
  - Restart recovery and idempotent replay tests.
  - Cross-surface test asserting current/title/history/attachment/graph revisions converge.
- Configuration Rules:
  - Inject immutable recovery-attempt and reconciliation-batch policies.
- Logging Rules:
  - Product Log: primary commit, projection recovery required, recovery completed, and permanent failure.
  - Field Debug Log: masked expected/actual revision and pending projection names.
  - Development Log: failure injection stage only.
- State Management:
  - Reuse revision mutation and projection repair state machines; do not create UI-only recovery flags.
- Validation:
  - Attach a file, inspect attachment-only diff, restore the previous revision, and verify the association and graph edge disappear while the asset object remains.
  - Restore the attachment revision and verify both association and graph edge return.
- Done Criteria:
  - Every attachment action has predictable history, diff, and restore behavior.
  - All current projections converge to one revision or show explicit recovery state.
- Risks:
  - Legacy versions without attachment snapshots can cause data loss. Preserve `LegacyUnknown` as a distinct type through every serializer and presenter.

## Phase 4. Authoritative Graph Query and Display Projection

- Goal: make every topology node and edge originate from durable current data and carry a complete safe display representation.
- Scope:
  - Local/global graph query contracts
  - Complete node display labels
  - Freshness, pagination, and filtering
- Required Changes:
  - Audit graph writer inputs for Wikilinks, Markdown links, unresolved links, attachments, external references, and canvas relations.
  - Add contract tests that create each relation through its owning usecase rather than writing graph fixtures directly.
  - Return safe display data for every graph node: title/label, kind, optional breadcrumb, availability, and navigation target capability.
  - Resolve document titles from the first physical Markdown line at the queried revision.
  - Resolve attachment labels from safe metadata and unresolved links from sanitized link text.
  - Remove `recentDocuments` as a graph-label dependency.
  - Keep internal identity only as an opaque key in callbacks and renderer data.
  - Define bounded cursor semantics for global graph and depth/direction semantics for local graph.
  - Reject dangling edges or surface them as projection corruption requiring repair; never silently draw an edge to an absent node.
- Architecture Notes:
  - Display projection is assembled by a query usecase/presenter, not embedded as mutable title data in the core graph identity.
  - The graph query port returns data; it does not return renderer objects.
  - Pagination and node-kind filtering occur before shipping unbounded data to UI.
- TDD Requirements:
  - Save document link -> projection -> local/global display query.
  - Rename via first line -> projection -> all node labels update.
  - Attach/unlink -> attachment node/edge appears/disappears according to reference count and query policy.
  - Non-recent documents retain correct labels.
  - No response exposes path, hash, token, or raw internal ID as display text.
  - Cursor stability and stale projection tests.
- Configuration Rules:
  - Query bounds are immutable policy objects with defaults: local depth 1, local node cap 500, global initial cap 1,000, hard cap 10,000 per loaded session.
- Logging Rules:
  - Product Log: graph query failure and projection stale/repair outcomes only.
  - Field Debug Log: query scope, kind counts, returned count, cache hit, revision match; no titles.
  - Development Log: sanitized fixture relation counts.
- State Management:
  - Query: `Idle -> Loading -> Ready | Empty | Stale | Failed`; repair is a separate operation state.
- Validation:
  - Validate every edge endpoint exists in the returned page/subgraph.
  - Compare query revision to current document revision.
  - Benchmark local and global display projection separately from rendering.
- Done Criteria:
  - Every visible node has a correct safe label independent of recent-document state.
  - The graph contains only relations created from authoritative current versions.
  - Local/global boundaries and pagination are deterministic.
- Risks:
  - Joining display labels can breach 300ms. Use a revision-tagged title/asset-label projection and batch lookup rather than per-node document reads.

## Phase 5. Proven Topology Engine and Interaction Adapter

- Goal: replace the hand-written circular layout with a stable, performant, renderer-isolated graph experience.
- Scope:
  - Dependency spike and renderer adapter
  - Layout worker and camera
  - Selection and accessible companion view
- Required Changes:
  - Evaluate at least two maintained graph model, renderer, and topology-aware layout candidates through Section 4.5. Add only the accepted dependency set.
  - Implement a renderer adapter with mount, update, resize, focus, fit, camera, event subscription, and dispose contracts.
  - Execute topology-aware layout in a worker, background execution boundary, or bounded cooperative adapter so layout cannot block editor input.
  - Keep deterministic seeded initial positions for tests and reduced-motion mode.
  - Implement pointer pan, wheel/pinch zoom, zoom buttons, fit-to-bounds, reset layout, pause/resume, node drag/pin, and selection.
  - Synchronize visual selection with a semantic list and detail panel.
  - Dispose renderer, workers, observers, and event handlers on route change.
  - Remove the old circular `graphPosition` implementation after parity tests pass.
- Architecture Notes:
  - Candidate-specific types remain inside the infrastructure/presentation adapter.
  - Controller tests use a fake renderer and fake layout port.
  - Camera and layout state never enter domain or durable graph storage.
- TDD Requirements:
  - Fake-adapter tests for mount/update/dispose and event mapping.
  - Deterministic layout-input tests and invalid-edge rejection.
  - Selection, hover, camera, fit, pin, and route-disposal tests.
  - Packaged-application screenshot and rendered-pixel checks proving the graph is nonblank.
  - Performance test with 1k, 5k, and 10k node profiles.
- Configuration Rules:
  - Inject immutable layout iteration, worker timeout, label-density, and render-cap policies.
  - Do not expose renderer tuning as required external config.
- Logging Rules:
  - Product Log: renderer initialization failure only when it blocks topology.
  - Field Debug Log: renderer kind, node/edge counts, worker timeout, frame-time bucket when explicitly enabled.
  - Development Log: layout iterations, frame duration, camera updates; production-disabled.
- State Management:
  - Renderer: `Unmounted -> Initializing -> Ready -> LayingOut -> Stable | Paused -> Disposing -> Unmounted`, with `Failed` terminal for initialization.
- Validation:
  - Verify no event listener or worker leak after 50 Graph/Document route transitions.
  - Verify editor typing remains responsive while global layout runs.
  - Verify reduced-motion mode reaches a usable deterministic graph without animation.
- Done Criteria:
  - The graph responds to topology rather than index order.
  - Camera and selection interactions work with pointer and keyboard companion controls.
  - Renderer implementation can be replaced without changing usecases or domain.
  - The dependency decision record contains candidates, versions, licenses, measurements, rejection reasons, and rollback procedure.
- Risks:
  - Accelerated graphics may be unavailable. Provide an explicit degraded semantic-list topology mode and user-facing renderer error; do not render a blank surface.

## Phase 6. Obsidian-Like Local and Global Graph UX with Cabinet Design

- Goal: deliver coherent local/global topology workflows and remove all fake topology UI.
- Scope:
  - Document local graph
  - Full Graph route
  - Visual system, filters, navigation, and accessibility
- Required Changes:
  - Replace `renderAuthoringKnowledgeMap` decorative dots with the real local graph surface.
  - Share one topology controller and renderer adapter across document and Graph routes while using different query policies and shell layouts.
  - Implement mode switch, depth, direction, kind filters, search, fit, reset, pause, and repair controls with the established icon system and tooltips.
  - Add neighbor emphasis, center marker, selected-node detail, and local recenter action.
  - Open document nodes through the established document route and retain last-document behavior.
  - Open attachment nodes through the asset detail/preview surface.
  - Add empty, stale, repairing, failed, and degraded-renderer overlays without discarding the last valid topology.
  - Apply Cabinet visual tokens and semantic node shapes/colors.
  - Add semantic zoom and label collision policy; never shrink labels below the minimum.
  - Add a synchronized semantic list, keyboard roving focus, and screen-reader summaries.
- Architecture Notes:
  - Route navigation remains an adapter callback.
  - Shared presentation model avoids duplicating domain rules in local/global components.
  - Visual filter state is separate from query filter state and named explicitly.
- TDD Requirements:
  - Document local graph centers on the active document and updates after save/rename/attach/unlink.
  - Global graph retains valid camera/filter preference across route changes.
  - Node action tests for document, attachment, unresolved, external, and canvas relation kinds.
  - Keyboard navigation, focus restoration, reduced-motion, and high-contrast tests.
  - Visual regression screenshots at 1440x900 and 1024x768 with empty, normal, selected, stale, and failed states.
- Configuration Rules:
  - Preferences are stored through a local settings port, validated at startup, and passed explicitly.
  - No environment variable controls graph appearance at runtime.
- Logging Rules:
  - Product Log: document-open failure and graph repair terminal outcome.
  - Field Debug Log: masked selected kind, query scope, and state transition only.
  - Development Log: visual filter and camera diagnostics; production-disabled.
- State Management:
  - Interaction: `Browsing | Searching | Selecting | Recentering`; query, renderer, and repair states remain separate state machines.
- Validation:
  - In-app browser or packaged-app screenshots and canvas-pixel checks confirm nonblank rendering, correct framing, no control overlap, and actual node/edge pixels.
  - Verify 200% zoom and reduced viewport keep every primary control reachable.
  - Verify no internal ID or filename appears as a document title.
- Done Criteria:
  - The document local graph and global route both operate on actual durable topology.
  - All graph controls are visible, reachable, and functional.
  - The experience is familiar to Obsidian users without copying Obsidian branding or visual chrome.
  - No decorative or fixture topology remains in production UI.
- Risks:
  - Too many controls can overwhelm the graph. Keep primary camera/search controls visible and place advanced kind/direction filters in one compact popover.

## Phase 7. Performance, Recovery, Security, and macOS Release Gate

- Goal: prove that attachment and topology workflows are dependable under realistic data, failure, restart, and packaging conditions.
- Scope:
  - Query/render performance
  - Recovery and restart
  - Security/log audits
  - Packaged macOS acceptance
- Required Changes:
  - Add standard and stress datasets defined in Section 11.
  - Measure attachment metadata query, local graph query, global graph initial query, display projection, first meaningful graph paint, interaction latency, and route disposal.
  - Add startup recovery for incomplete attachment and projection operations to the packaged journey.
  - Add log scanning for paths, filenames, document content, tokens, and secrets.
  - Add clean-install smoke with no manual configuration.
  - Add backup/restore round trip containing attachment associations and topology relations.
  - Add final user journey: create documents, link them, attach a file, inspect local/global graph, rename by first line, compare history, restore, restart, and verify all surfaces.
- Architecture Notes:
  - Benchmarks call public query/usecase boundaries and renderer adapter boundaries separately.
  - Release scripts orchestrate tests; they do not contain duplicate product rules.
- TDD Requirements:
  - Regression tests for every user-reported failure.
  - Failure injection and restart tests for every nonterminal state.
  - Renderer leak and nonblank pixel tests.
  - Performance threshold tests with documented hardware and profile.
- Configuration Rules:
  - Clean install uses built-in defaults only.
  - Benchmark profile is an explicit fixture object, not runtime environment mutation.
- Logging Rules:
  - Run all three log-policy audits.
  - Confirm Development Log is absent from production default behavior.
- State Management:
  - Release gate aggregates independent evidence and cannot override a failed component with an overall flag.
- Validation:
  - All focused, workspace, native, integration, packaged UI, restart, visual, accessibility, performance, and security suites pass.
  - Manually verify the real macOS file dialog once per release candidate.
- Done Criteria:
  - Standard profile user-facing query p95 is at most 300ms.
  - Graph interaction remains responsive and first meaningful paint meets Section 11 targets.
  - Clean-profile packaged workflow completes with durable restart readback.
  - No sensitive data appears in logs or UI.
  - All acceptance evidence is linked to executed commands and artifacts.
- Risks:
  - A single 300ms target cannot describe force-layout settlement. Separate query p95, first meaningful paint, and background stabilization targets while keeping user-facing data availability within 300ms.

## 8. TDD Strategy

### 8.1 Test pyramid

#### Domain tests

- Attachment operation transitions and guards
- Attachment snapshot `Known` versus `LegacyUnknown`
- Unlink versus delete semantics
- Graph node/edge invariants
- Revision consistency rules
- Retry and cancellation idempotency

#### Usecase tests

- Select/import/link/unlink orchestration with fake picker, store, clock, ID source, journal, and projection ports
- Per-file partial success
- Attachment-only revision, diff, and restore
- Local/global graph query bounds and display resolution
- Projection freshness and repair

#### Adapter contract tests

- Platform picker returns opaque handles and no paths
- Native import operation survives runtime recreation
- Asset preview/open boundaries do not expose paths
- Durable graph projection writer and reader
- Graph renderer/layout adapter lifecycle
- Local settings adapter validation

#### UI/controller tests

- Every attachment state and action
- Existing asset chooser
- Graph query, renderer, camera, filter, selection, and route lifecycle
- Accessible companion list and focus
- Empty/stale/repairing/failed/degraded states

#### Packaged macOS journeys

- Real app bootstrap with clean profile
- Deterministic test-picker journey in CI
- Real macOS picker manual release check
- Restart readback
- Backup/restore readback
- Screenshot and canvas-pixel verification

### 8.2 Mandatory failure injection

- picker cancelled and picker denied
- source unreadable or changed after selection
- staging write failure
- hashing failure
- object publication failure
- metadata persistence failure
- current revision conflict
- association projection failure
- graph projection failure
- verification mismatch
- cancellation before and after primary commit
- renderer initialization failure
- layout worker timeout
- stale graph cursor
- missing edge endpoint
- app termination at every nonterminal attachment state

### 8.3 Test evidence rules

- A render-string assertion does not prove interaction.
- A controller fake does not prove a native command.
- A native runtime test does not prove visible UI refresh.
- A self-reported smoke boolean does not prove durable readback.
- A screenshot does not prove an action.
- Completion requires evidence from the lowest relevant layer plus a packaged user journey.

## 9. Configuration and Runtime Environment Policy

### 9.1 Allowed

- Read app-data root and platform capability once during composition-root setup.
- Build immutable `AttachmentPolicy`, `GraphQueryPolicy`, `GraphRenderPolicy`, `PreviewPolicy`, and `DebugLogPolicy` objects.
- Inject those objects through constructors or explicit context.
- Store user graph preferences through a typed local settings port with schema validation and built-in defaults.
- Require process restart or explicit application reconstruction for external environment changes.

### 9.2 Rejected

- Reading environment variables inside presentation components, controllers, usecases, or domain code
- Mutating environment values during tests
- Requiring a user to edit config files to attach files or view topology
- Global singleton config or logger lookup
- Dynamic remote feature flags
- Renderer configuration hidden in mutable module variables
- Different domain behavior based on macOS checks

## 10. State Machine Strategy

### 10.1 Attachment operation

```text
Selected
  -> Validating
  -> Staging
  -> Hashing
  -> PublishingObject
  -> PersistingMetadata
  -> PreparingRevision
  -> Associating
  -> Projecting
  -> Verifying
  -> Completed
```

Terminal or recovery states:

- `Cancelled`: cancellation completed before primary commit.
- `Failed`: permanent failure before primary commit with cleanup completed.
- `Conflict`: expected current revision changed; no association commit occurred.
- `RecoveryRequired`: primary commit occurred but a projection or verification step is incomplete.

Every transition returns next state, side-effect requests, stable error code, retryability, and Product Log event when required. UI booleans such as `isImporting && hasFailed && isCancelling` are prohibited.

Mandatory attachment transitions:

| From                  | Event                    | Guard                                                        | To                       | Side-effect request                                      | Failure result                                                 |
| --------------------- | ------------------------ | ------------------------------------------------------------ | ------------------------ | -------------------------------------------------------- | -------------------------------------------------------------- |
| `Selected`            | `ValidationRequested`    | opaque source and operation identity exist                   | `Validating`             | validate source metadata and policy                      | `Failed/ATTACHMENT_INVALID_SELECTION`                          |
| `Validating`          | `ValidationSucceeded`    | size, source, and read capability pass                       | `Staging`                | create bounded staging target                            | `Failed/ATTACHMENT_VALIDATION_FAILED`                          |
| `Staging`             | `StagingCompleted`       | staged byte count matches descriptor                         | `Hashing`                | calculate content identity                               | `Failed/ATTACHMENT_STAGING_FAILED`                             |
| `Hashing`             | `HashCompleted`          | stable content identity exists                               | `PublishingObject`       | publish or deduplicate object                            | `Failed/ATTACHMENT_HASH_FAILED`                                |
| `PublishingObject`    | `ObjectPublished`        | object is durable                                            | `PersistingMetadata`     | persist safe asset metadata                              | `RecoveryRequired/ATTACHMENT_OBJECT_RECONCILIATION_REQUIRED`   |
| `PersistingMetadata`  | `MetadataPersisted`      | metadata references durable object                           | `PreparingRevision`      | load current document and prepare revision               | `RecoveryRequired/ATTACHMENT_METADATA_RECONCILIATION_REQUIRED` |
| `PreparingRevision`   | `RevisionPrepared`       | expected current revision still matches                      | `Associating`            | compare-and-set primary document revision                | `Conflict/DOCUMENT_CURRENT_CONFLICT`                           |
| `Associating`         | `PrimaryCommitSucceeded` | new revision is durable                                      | `Projecting`             | project attachment, history, search, links, and topology | `RecoveryRequired/ATTACHMENT_ASSOCIATION_RECOVERY_REQUIRED`    |
| `Projecting`          | `ProjectionCompleted`    | all required projections report new revision                 | `Verifying`              | perform authoritative readback                           | `RecoveryRequired/ATTACHMENT_PROJECTION_RECOVERY_REQUIRED`     |
| `Verifying`           | `ReadbackMatched`        | current, history, attachment, and topology revisions agree   | `Completed`              | persist terminal journal result                          | `RecoveryRequired/ATTACHMENT_READBACK_MISMATCH`                |
| any pre-commit state  | `CancelRequested`        | primary commit has not happened                              | `Cancelled`              | stop work and reconcile staging                          | `Failed/ATTACHMENT_CANCEL_FAILED`                              |
| any post-commit state | `CancelRequested`        | primary commit has happened                                  | `RecoveryRequired`       | continue verification or repair; do not claim rollback   | `RecoveryRequired/ATTACHMENT_POST_COMMIT_RECOVERY`             |
| `Conflict`            | `RetryRequested`         | source remains valid and a fresh expected revision is loaded | `PreparingRevision`      | recompute attachment snapshot                            | unchanged `Conflict`                                           |
| `RecoveryRequired`    | `RepairRequested`        | operation journal identifies resumable step                  | recorded resumable state | execute only missing side effects                        | `RecoveryRequired` with stable error                           |
| any terminal state    | repeated terminal event  | same operation identity                                      | same terminal state      | return recorded result without writes                    | `OPERATION_IDENTITY_CONFLICT` if payload differs               |

Cancellation, retry, and recovery shall be domain/usecase decisions. UI dismissal is not operation cancellation, and component unmount shall not mutate the operation.

### 10.2 Graph query and repair

```text
Idle -> Loading -> Ready | Empty | Stale | Failed
Stale -> RepairRequested -> Repairing -> Verifying -> Ready | Failed
```

The last valid graph may remain visible during `Stale`, `Repairing`, or retryable `Failed`, but its stale state must be explicit.

Mandatory graph query and repair transitions:

| From                       | Event                 | Guard                                 | To                 | Side-effect request                         | Product event            |
| -------------------------- | --------------------- | ------------------------------------- | ------------------ | ------------------------------------------- | ------------------------ |
| `Idle`                     | `QueryRequested`      | bounded valid query                   | `Loading`          | query durable graph and display projection  | none                     |
| `Loading`                  | `QueryReturned`       | revision equals authoritative current | `Ready` or `Empty` | publish immutable presentation model        | none                     |
| `Loading`                  | `RevisionMismatch`    | graph revision is older               | `Stale`            | retain last valid model and expose repair   | `graph.projection.stale` |
| `Loading`                  | `QueryFailed`         | stable error exists                   | `Failed`           | retain safe previous model when available   | `graph.query.failed`     |
| `Stale`                    | `RepairRequested`     | no repair already active              | `RepairRequested`  | create idempotent repair operation          | none                     |
| `RepairRequested`          | `RepairAccepted`      | operation identity recorded           | `Repairing`        | rebuild required projections                | none                     |
| `Repairing`                | `RepairWorkCompleted` | worker completed                      | `Verifying`        | query freshness and authoritative revisions | none                     |
| `Verifying`                | `RevisionsMatched`    | all required revisions agree          | `Ready` or `Empty` | reload bounded graph                        | `graph.repair.completed` |
| `Repairing` or `Verifying` | `RepairFailed`        | stable error exists                   | `Failed`           | preserve retry information                  | `graph.query.failed`     |

Late query and repair completions shall include generation or operation identity and shall be ignored when they do not match the active request.

### 10.3 Renderer lifecycle

```text
Unmounted -> Initializing -> Ready -> LayingOut -> Stable
LayingOut <-> Paused
Ready | Stable | Paused -> Disposing -> Unmounted
Initializing | LayingOut -> Failed
```

Disposal is mandatory on route change. A failed renderer falls back to the accessible topology list.

Mandatory renderer transitions:

| From                | Event                  | Guard                                     | To             | Required action                         |
| ------------------- | ---------------------- | ----------------------------------------- | -------------- | --------------------------------------- |
| `Unmounted`         | `MountRequested`       | host and adapter capability exist         | `Initializing` | allocate renderer through port          |
| `Initializing`      | `Initialized`          | lifecycle handle is valid                 | `Ready`        | subscribe once and render current model |
| `Initializing`      | `InitializationFailed` | stable adapter error exists               | `Failed`       | render semantic list fallback           |
| `Ready` or `Stable` | `LayoutRequested`      | valid graph and cancellation token        | `LayingOut`    | start background or bounded layout      |
| `LayingOut`         | `PauseRequested`       | layout supports pause/cancel              | `Paused`       | suspend work without losing graph       |
| `Paused`            | `ResumeRequested`      | same graph generation remains active      | `LayingOut`    | resume bounded work                     |
| `LayingOut`         | `LayoutSettled`        | generation matches                        | `Stable`       | publish final positions                 |
| any mounted state   | `DisposeRequested`     | lifecycle handle exists                   | `Disposing`    | cancel work and remove all resources    |
| `Disposing`         | `Disposed`             | workers/listeners/observers count is zero | `Unmounted`    | release host reference                  |

Camera updates and node selection are interaction events inside `Ready`, `LayingOut`, `Stable`, or `Paused`; they do not alter durable graph state.

## 11. Performance Plan

### 11.1 Standard profile

- 5,000 documents
- 20,000 document-link edges
- 10,000 asset metadata records
- 100 attachments on the target document
- 500 document revisions on the target document
- local graph depth 2 capped at 500 nodes
- global initial graph 1,000 nodes and bounded progressive expansion to 10,000 loaded nodes

Targets on documented release hardware:

- document attachment metadata query p95 <= 300ms
- local graph query plus safe display projection p95 <= 300ms
- global initial page query plus safe display projection p95 <= 300ms
- graph first meaningful paint <= 500ms after data arrival for 1,000 nodes
- pointer pan/zoom input response <= 100ms
- editor input must not block longer than one 50ms long-task threshold while layout runs
- route disposal leaves zero live renderer workers and event subscriptions

### 11.2 Stress profile

- 20,000 documents
- 100,000 edges
- 50,000 assets
- 10,000 loaded graph nodes

Stress results do not redefine the 300ms standard target. They verify bounded memory, progressive loading, degraded-label density, cancellation, and absence of crashes.

### 11.3 Measurement separation

- Measure storage/query latency independently.
- Measure display projection independently.
- Measure renderer first paint independently.
- Measure layout stabilization independently and allow it to continue in the background.
- Do not hide a query regression behind a loading animation.

## 12. Logging Strategy

### 12.1 Product Log

Purpose:

- Provide the minimum information required to understand user impact, durable state changes, recovery requirements, and terminal failures.

Allowed information:

- stable event name and error code
- masked operation, workspace, and document identity
- state transition name
- retryable and recovery-required flags
- file, node, and edge count buckets
- duration bucket

Forbidden information:

- filename, absolute or relative path, document title, document body, file bytes, preview content, raw search text, external URL, token, secret, and complete object dumps

Usage location:

- usecase terminal boundaries
- primary commit completion
- recovery requirement and repair completion
- renderer initialization failure when topology becomes unavailable

Allowed events:

- `document.attachment.started`
- `document.attachment.completed`
- `document.attachment.failed`
- `document.attachment.cancelled`
- `document.attachment.recovery_required`
- `graph.query.failed`
- `graph.projection.stale`
- `graph.repair.completed`
- `graph.renderer.failed`

Example:

```text
INFO document.attachment.completed operation_id=masked:... document_id=masked:... file_count=2 duration_bucket=100_300ms
WARN document.attachment.recovery_required operation_id=masked:... state=Projecting error_code=ATTACHMENT_PROJECTION_RECOVERY_REQUIRED retryable=true
ERROR graph.renderer.failed workspace_id=masked:... error_code=GRAPH_RENDERER_INITIALIZATION_FAILED fallback=semantic_list
```

Review criteria:

- Reject free-text-only events without a stable event name.
- Reject duplicate start/end logs emitted by controller, adapter, and usecase for one event; keep the owning usecase event.
- Reject any event that cannot support an operational decision.
- Run a production-log scanner using adversarial filenames, paths, titles, and document content.

### 12.2 Field Debug Log

Purpose:

- Diagnose issues that reproduce only in a local customer environment without enabling unrestricted detailed logging.

Allowed information:

- masked identity and correlation identity
- attachment state and retry count
- non-sensitive policy summary
- expected/actual revision hash prefix generated specifically for diagnostics
- projection names and freshness result
- renderer capability, node/edge count, worker timeout, and cache hit/miss

Forbidden information:

- file path, filename, document title/body, attachment content, preview content, raw query, raw URL, token, key, secret, and unbounded request/response payload

Usage location:

- attachment operation adapter boundary
- projection repair adapter boundary
- renderer/layout adapter diagnostics
- packaged support session with explicit scope

Activation and retention:

- Default to disabled.
- Require explicit scope: component plus masked operation/workspace identity.
- Require an expiration time and bounded retention.
- Record activation and expiration in Product Log without user content.
- Stop collection automatically at expiration.

Example:

```text
DEBUG field.attachment.transition operation_id=masked:... from=Projecting to=RecoveryRequired retry_count=1
DEBUG field.graph.query workspace_id=masked:... scope=local node_count=240 edge_count=580 revision_match=false
DEBUG field.graph.layout renderer_capability=accelerated node_bucket=1000 worker_timeout=false
```

Review criteria:

- Reject a field-debug event without activation scope and expiry.
- Reject raw user values even when the log is short-lived.
- Reject fields already sufficient in Product Log unless the field narrows a specific support diagnosis.
- Verify disabling the policy produces zero Field Debug events.

### 12.3 Development Log

Purpose:

- Explain local test failures, fake-port interactions, mapper output, state transitions, and performance measurements during development.

Allowed information:

- synthetic fixture identity
- fake-port calls
- failure-injection stage
- layout iteration count
- render frame and query timing
- sanitized mapper and serializer summaries

Forbidden information:

- real user data, credentials, production document content, production file metadata, or any event required for correct product behavior

Usage location:

- unit, contract, integration, benchmark, and local development harnesses

Example:

```text
DEV fake.asset_store.publish operation_id=test-operation-1 result=success
DEV attachment.failure_injection stage=after_primary_commit
DEV graph.layout.measurement fixture=standard-1000 iterations=20 first_paint_ms=310
```

Review criteria:

- Compile out or disable Development Log in production default behavior.
- Reject code whose correctness depends on a Development Log side effect.
- Never use log text as the only assertion for durable state.
- Run the production artifact and assert that development event names are absent.

### 12.4 Log ownership matrix

| Event family               | Owning layer                   | Product                         | Field Debug            | Development                    |
| -------------------------- | ------------------------------ | ------------------------------- | ---------------------- | ------------------------------ |
| attachment user outcome    | usecase                        | terminal outcome only           | bounded transitions    | fake calls and injected stages |
| primary commit/recovery    | usecase                        | commit/recovery terminal        | revision comparison    | failure injection              |
| file picker/platform error | adapter mapped through usecase | stable terminal error           | capability summary     | fake picker calls              |
| graph query/repair         | usecase                        | stale/failure/completion        | count and freshness    | fixture query details          |
| renderer/layout            | adapter/presenter boundary     | blocking initialization failure | capability and timeout | frame/layout metrics           |

Controllers and UI components shall not duplicate Product Logs already owned by a usecase.

## 13. Risk and Mitigation

| Risk                                      | Impact                             | Required mitigation                                                             |
| ----------------------------------------- | ---------------------------------- | ------------------------------------------------------------------------------- |
| Static tests pass while real picker fails | Broken primary workflow ships      | Add deterministic packaged picker adapter plus manual real-dialog release check |
| One failed file hides completed imports   | User distrust and duplicate retry  | Track per-file terminal state and preserve completed readback                   |
| Retry duplicates object or revision       | Storage leak and incorrect history | Stable operation ID, idempotency journal, replay tests                          |
| Unlink deletes shared asset               | Data loss                          | Separate unlink/delete ports and reference-count contract tests                 |
| Attachment projection lags graph          | UI contradiction                   | Revision-tagged projection and explicit stale/recovery state                    |
| Graph labels depend on recent list        | Wrong or missing titles            | Complete batched display projection for every returned node                     |
| Hand-written layout fails at scale        | Overlap, unusable topology         | Proven renderer/layout engine behind an adapter                                 |
| accelerated renderer unavailable          | Blank graph                        | Accessible semantic-list topology fallback and explicit error state             |
| Layout blocks editor                      | Poor document authoring UX         | Worker layout, bounded iterations, cancellation, performance gate               |
| Renderer leaks across routes              | Memory and CPU growth              | Mandatory dispose contract and 50-transition leak test                          |
| Too many labels                           | Visual clutter                     | Semantic zoom, degree-aware label priority, search/selection override           |
| Color-only node distinction               | Accessibility failure              | Shape, stroke, icon, label, and color semantics                                 |
| Legacy snapshot interpreted as empty      | Attachment loss on restore         | Preserve `LegacyUnknown` type and serializer tests                              |
| Hidden internal identity reaches UI       | Confusing and unsafe UX            | Safe display presenter and exposure audits                                      |

## 14. Dependency and Boundary Review Checklist

- [ ] Domain imports no UI framework, platform bridge, renderer library, worker, filesystem, or environment APIs.
- [ ] Usecases accept explicit input and return explicit output.
- [ ] File picker, bytes, filesystem, external open, and renderer APIs exist only in adapters.
- [ ] Attachment UI never invokes a platform bridge directly.
- [ ] Graph renderer never queries document or asset repositories.
- [ ] Display labels are complete and do not depend on recent-document UI state.
- [ ] External environment is read once at bootstrap.
- [ ] Config and policies are immutable and injected.
- [ ] No global mutable state or hidden I/O exists.
- [ ] Complex flows use explicit states and tested transitions.
- [ ] Product, Field Debug, and Development logs are separated.
- [ ] Development logs are absent from production default behavior.
- [ ] Tidy First changes are separate from behavior changes.
- [ ] New dependencies pass license, bundle, lifecycle, and performance review.
- [ ] Current and history queries remain separate paths.
- [ ] User-facing query p95 meets 300ms under the standard profile.

### 14.1 Mandatory architecture verification

The reviewer shall record pass/fail evidence for every item. A source search alone is insufficient when a contract or runtime test can prove the rule.

1. Verify the domain layer imports no external framework, platform SDK, database driver, filesystem API, network client, environment API, or renderer library.
2. Verify each changed usecase has an explicit immutable input and an explicit result containing success and stable failure variants.
3. Verify external environment values are read only by bootstrap/composition-root code and are not re-read after application construction.
4. Verify no code path inserts, mutates, or reloads external environment values while the process is running.
5. Verify external API, database, filesystem, network, platform picker, external opener, and renderer access exists only in boundary adapters.
6. Verify every changed external dependency can be replaced by a fake, stub, or in-memory adapter through an application-owned port.
7. Verify every new log event is classified as Product, Field Debug, or Development and passes its class-specific scanner/review.
8. Verify Development Log is disabled or absent in the production default artifact.
9. Verify attachment, graph repair, and renderer lifecycle use explicit states and transitions rather than combinations of flags.
10. Verify structural cleanup and behavior changes are separate review slices and, when commits are requested, separate commits.

Required evidence:

- dependency or architecture test result
- usecase contract tests
- bootstrap environment-access audit
- boundary-access audit
- test-double contract tests
- log scanner result
- state-transition test result
- change-scope or commit review

### 14.2 Data integrity review

- [ ] Primary commit has one documented linearization point.
- [ ] Operation identity replay returns the recorded result without duplicate writes.
- [ ] A payload mismatch under the same operation identity fails with a stable error.
- [ ] Pre-commit cancellation cleans or reconciles staging.
- [ ] Post-commit cancellation becomes recovery, not false rollback.
- [ ] Attachment-only mutation creates a version and preserves first-line title semantics.
- [ ] Unlink changes association only and leaves shared objects intact.
- [ ] Legacy-unknown attachment snapshots cannot be serialized as an empty known list.
- [ ] Every projected record carries or can prove its source revision.
- [ ] Missing or stale topology is visible as stale/recovery, never as successful empty data.

### 14.3 Configuration review

- [ ] Default installation requires no user-edited configuration.
- [ ] All policy defaults are defined in bootstrap or a pure policy constructor.
- [ ] Validated policy objects are immutable.
- [ ] Policy objects are passed by constructor, argument, or explicit context.
- [ ] Tests create policy objects directly and do not mutate process environment.
- [ ] User preferences are schema-validated data, not external environment constants.
- [ ] Changing an external environment constant requires process reconstruction or restart.

## 15. UI Review Checklist

- [ ] Attachment actions are available from the active document.
- [ ] Picker cancel, operation cancel, failure, conflict, and recovery are visually distinct.
- [ ] Multi-file partial success is visible per file.
- [ ] Preview/open/unlink controls have icons, labels, tooltips, focus states, and disabled reasons.
- [ ] Unlink copy states that the stored file is retained.
- [ ] No path, filename-as-document-title, internal ID, hash, or version token is visible.
- [ ] Local graph is real, centered, and interactive.
- [ ] Global graph is bounded and progressively loadable.
- [ ] Pan, zoom, fit, reset, search, filters, selection, neighbor emphasis, and navigation work.
- [ ] Node kinds use shape and color together.
- [ ] Graph labels remain readable and use semantic zoom.
- [ ] Empty, stale, repairing, failed, and degraded-renderer states are explicit.
- [ ] Semantic companion topology list supports keyboard and screen readers.
- [ ] Toolbars remain visible at 1024x768 and 200% zoom.
- [ ] Motion respects reduced-motion preference.
- [ ] Screenshots and pixel checks prove nonblank graph rendering and no overlap.

## 16. Definition of Done

This plan is complete only when all conditions are true:

1. A clean-profile packaged macOS app attaches one and multiple files through the document UI.
2. The real macOS file dialog is manually verified for the release candidate.
3. Deterministic packaged automation verifies import, durable readback, and restart readback.
4. Drag-and-drop and existing-asset linking use the same attachment contract and pass tests.
5. Per-file progress, partial success, retry, cancellation, conflict, and recovery are implemented.
6. Preview, external open, and unlink work from the document inspector.
7. Unlink does not delete shared asset content.
8. Attachment-only mutations append document revisions.
9. Diff shows attachment deltas.
10. Restore applies known attachment snapshots and preserves legacy-unknown associations.
11. Backup/restore preserves asset objects and document associations.
12. Attachment changes update the graph or expose explicit stale/recovery state.
13. Every local/global graph node comes from a durable projection.
14. Every graph node has a safe display label resolved independently of recent documents.
15. First-line document title changes propagate to all topology surfaces.
16. The decorative document knowledge map is removed.
17. A proven topology renderer and layout engine replace circular index positioning.
18. Pan, zoom, fit, reset, pause, drag/pin, selection, search, filter, and navigation work.
19. Local graph centers on the current document and supports depth/direction controls.
20. Global graph supports bounded pagination/progressive expansion.
21. Attachment nodes open attachment detail; document nodes open documents.
22. Empty, stale, repairing, failed, and renderer-degraded states are truthful and actionable.
23. No user-facing surface exposes internal IDs, paths, object hashes, or version tokens.
24. Keyboard-only and VoiceOver-oriented flows pass.
25. Reduced-motion mode is usable.
26. Standard-profile attachment and graph queries meet p95 300ms.
27. Graph first meaningful paint and interaction targets meet Section 11.
28. Renderer workers and listeners are disposed without leaks.
29. Product logs contain no sensitive content.
30. Field Debug logs are bounded and disabled by default.
31. Development logs are absent from production default behavior.
32. Domain and usecase layers remain framework-independent.
33. All external dependencies are replaceable by test doubles through ports.
34. Focused, integration, native, packaged, restart, visual, accessibility, security, and performance tests pass.
35. Historical completion flags are not used to waive any failed acceptance criterion.

## 17. Prohibited Implementation Patterns

- Do not mark the feature complete because a component, command, or test file exists.
- Do not use fixture-only screenshots as the sole packaged evidence.
- Do not expose raw paths or bytes to presentation code.
- Do not model attachment progress with overlapping boolean flags.
- Do not retry by silently creating duplicate operations.
- Do not implement unlink as delete.
- Do not write attachment bytes into Markdown or version metadata.
- Do not resolve graph labels from recent-document lists.
- Do not render fake nodes or decorative edges in production UI.
- Do not hand-write graph physics, force layout, or camera math when a proven engine satisfies the contract.
- Do not persist renderer coordinates as graph truth.
- Do not put renderer-library types in domain or usecase code.
- Do not render all workspace nodes without bounds.
- Do not hide query or projection failure behind a blank canvas or spinner.
- Do not use text glyphs where established semantic icons and tooltips are available.
- Do not reduce labels below readable size to solve overlap.
- Do not add server, SaaS, collaboration, or deferred-platform work to this phase.

## 18. Execution Order and Review Slices

Execute in this strict order:

1. Reproduce and lock honest evidence gates.
2. Normalize attachment operation states and idempotency.
3. Connect complete document attachment UI journeys.
4. Prove version, diff, restore, and projection consistency.
5. Complete graph display-query truth and safe labels.
6. Introduce the renderer/layout adapter after dependency gates pass.
7. Replace local/global topology UI and decorative map.
8. Run recovery, performance, security, accessibility, visual, and packaged release gates.

Recommended independently reviewable slices:

- Test harness and evidence validator only
- Attachment state types and transition tests only
- Native operation replay/cancel/recovery only
- Document attachment queue UI only
- Existing asset link UI only
- Attachment revision/diff/restore only
- Graph display projection only
- Renderer dependency spike and adapter only
- Camera/layout interaction only
- Document local graph replacement only
- Global graph filters/navigation only
- Visual/accessibility polish only
- Release evidence and performance gates only

Each slice must include its tests, validation command, affected boundaries, log classification, configuration impact, and rollback behavior. Structural cleanup and behavior changes must remain separate commits.

### 18.1 Requirement traceability

| ID         | Requirement                                                             | Owning phases | Mandatory evidence                                      |
| ---------- | ----------------------------------------------------------------------- | ------------- | ------------------------------------------------------- |
| `ATT-001`  | Attach one or more selected files from the active document              | 0-2           | packaged interaction plus durable and restart readback  |
| `ATT-002`  | Drag/drop and existing-asset link use the same usecase boundary         | 1-2           | adapter contract and UI interaction tests               |
| `ATT-003`  | Per-file progress, partial success, retry, and cancel are truthful      | 1-2           | exhaustive transition and multi-file failure tests      |
| `ATT-004`  | Preview, external open, and unlink work without path exposure           | 2             | adapter, presentation, packaged journey, exposure audit |
| `ATT-005`  | Unlink does not delete a shared object                                  | 1-3           | reference-count and restart integration tests           |
| `VER-001`  | Attachment-only mutations append document revisions                     | 3             | current/history readback                                |
| `VER-002`  | Diff and restore include attachment semantics                           | 3             | known, legacy-unknown, and missing-object tests         |
| `VER-003`  | Backup and restart preserve associations                                | 3 and 7       | backup/restore and restart journey                      |
| `GRF-001`  | Local and global topology derive from authoritative current versions    | 3-4           | owning-usecase relation creation and projection tests   |
| `GRF-002`  | Every node has a safe label independent of recent-document state        | 4             | display-projection and exposure tests                   |
| `GRF-003`  | First-line title updates every topology surface                         | 4 and 6       | rename, project, local/global render test               |
| `GRF-004`  | Local graph centers on the current document                             | 4 and 6       | bounded query and packaged navigation journey           |
| `GRF-005`  | Global graph is bounded and progressively loadable                      | 4 and 6       | cursor contract, cap, and stress tests                  |
| `GRF-006`  | Topology uses a proven replaceable renderer/layout adapter              | 5             | dependency decision and lifecycle contract              |
| `GRF-007`  | Pan, zoom, fit, search, filters, selection, and navigation work         | 5-6           | interaction tests and packaged visual evidence          |
| `GRF-008`  | A semantic fallback remains usable when visual rendering fails          | 5-6           | forced renderer failure and keyboard journey            |
| `UX-001`   | Cabinet visual system remains coherent and Obsidian-like in interaction | 6             | design-token audit and viewport screenshots             |
| `UX-002`   | Internal IDs, paths, hashes, and tokens never appear                    | 2, 4, 6, 7    | adversarial exposure and screenshot audits              |
| `PERF-001` | User-facing attachment and graph queries meet p95 300ms                 | 4 and 7       | standard-profile benchmark                              |
| `OPS-001`  | Install-once defaults and startup recovery work                         | 0, 3, 7       | clean-profile and interrupted-operation restart         |
| `LOG-001`  | Product, Field Debug, and Development logs remain separated             | all           | event ownership review and log scanners                 |

### 18.2 Task Definition of Ready

A task may start only when:

- [ ] It references one to three traceability IDs.
- [ ] Its two or three functional units are named.
- [ ] Its affected layer and owning port are identified.
- [ ] Its first failing test and expected failure are written.
- [ ] Its configuration, log, and state-machine impact are stated.
- [ ] Its predecessor phase gate is complete.
- [ ] Its rollback and compatibility requirements are known.
- [ ] It contains no deferred-platform, server, SaaS, or collaboration scope.

### 18.3 Task Definition of Done

A task may finish only when:

- [ ] The intended failing test was observed before implementation.
- [ ] The minimum implementation passes focused tests.
- [ ] Structural cleanup is separated and all tests remain green.
- [ ] External dependencies remain behind ports and are replaceable by test doubles.
- [ ] Configuration is explicit and immutable after bootstrap.
- [ ] Log events pass class-specific review.
- [ ] State transitions and failure paths are tested.
- [ ] User-visible error and empty states are tested when UI changes.
- [ ] The exact validation commands and results are recorded.
- [ ] Remaining risks and the next-task decision are recorded.
- [ ] No unchecked item is reported as completed.

## 19. Next Actions

1. Create the first task for Phase 0 only; do not pre-create the full task list.
2. Reproduce the attachment failure in a clean packaged profile and record the exact stage and stable error code without recording a path or filename.
3. Add a failing durable packaged attachment journey that requires post-import query and restart readback.
4. Add a failing graph journey that creates real document links and asserts local/global safe display output.
5. Capture current document and Graph route screenshots to establish the visual failure baseline.
6. Complete Phase 0 exit criteria before changing attachment state contracts or graph dependencies.
7. After each task, reassess this plan's remaining goal and generate only the next 2-3-functional-unit task.

## 20. Execution Status - 2026-07-18

### 20.1 Automated implementation status

- Phase 0 through Phase 7 automated acceptance is complete for the current macOS local desktop scope.
- Tasks 001 through 052 implemented and verified the attachment workflow, durable revision/readback behavior, local/global topology, renderer lifecycle, performance budgets, recovery, visual baseline, and security evidence.
- The final automated audit found and corrected two additional defects instead of waiving them:
  - revision-guarded attachment import status read legacy current-version pointers instead of the authoritative pointer store;
  - canvas startup recovery counted text-only canvas edges against the graph relation budget.
- The final audit also removed a nondeterministic global-graph runtime test collision by assigning every parallel test fixture a process-local sequence in addition to PID and clock identity.

### 20.2 Executed evidence

- Rust: 332 Cargo-generated `--all-targets` test executables passed in their package working directories; failed count 0.
- Desktop presentation/controller/transport: 400 tests passed; failed count 0.
- Packaged macOS UI smoke from a newly built bundle: 200 samples, p95 33ms, error count 0, 112 actions, 40 durable readbacks.
- Topology scale: all 1k/2k, 5k/10k, and 10k/20k node/edge fixtures passed; browser ready maximum 172.4ms and input maximum 26.9ms.
- Native query p95 maximum: 63.807ms. Query plus render p95 maximum: 66.257ms. Both remain below the 300ms user-facing target.
- Visual baseline: 4 viewports, 2 focused crops, and 50 topology transitions passed.
- Current release security scan: 5 required artifacts passed with no denied sensitive marker.
- Source hygiene: `git diff --check` passed.

### 20.3 Failed manual release gate and reopened acceptance

- The plan is `manual_gate_failed_task053_in_progress`, not complete.
- The real macOS file dialog selected a file, but the durable import operation terminated at `link_failed`.
- Inspection without reading or recording the selected path or filename found that the selected existing document's current version predates explicit attachment snapshots. The linking use case therefore returned `legacy_baseline_required` after object and metadata persistence.
- Task 053 must derive an explicit baseline from the durable current association projection, append a new attachment-aware version, preserve every historical snapshot, and re-run packaged plus real-dialog readback acceptance.
- The plan may be declared complete only after the visible attachment appears in the current document and remains visible after app restart.
- The attachment became durable on 2026-07-19, but the first restart exposed `document_store_migration.conflict`: completed migration was re-comparing stale legacy roots with the legitimately advanced authoritative store. Task 054 reopens the restart gate; no plan completion may be claimed until startup and attachment readback both pass.

### 20.4 Final acceptance - 2026-07-19

- The user completed a real macOS file-dialog attachment import.
- The latest durable import operation is `completed`, completed bytes equal total bytes, and the current attachment projection is `ready`.
- Task 053 added explicit legacy attachment baseline recovery without rewriting historical snapshots; usecase 7/7, local runtime 9/9, and desktop import runtime 8/8 passed.
- Task 054 made the completed document-store migration marker authoritative for future startups while rejecting corrupt markers and missing authoritative roots; migration tests 3/3 passed.
- A newly built macOS bundle passed packaged UI smoke with 200 samples, p95 41ms, zero errors, 112 actions, and 40 durable readbacks.
- The real user profile started twice with the new bundle, retained the attachment projection hash, retained the `completed` import state, and left the app process running.
- Desktop presentation/controller tests remain 400/400, the current release security manifest passed, and `git diff --check` passed.
- The current plan status is `complete` for the defined macOS personal local desktop scope. Deferred platforms, server hosting, SaaS, collaboration, and multi-user scope remain excluded.

### 20.5 Reopened Home Knowledge Map Acceptance - 2026-07-19

- Manual inspection found that the Home route's `내 지식 지도` is decorative and does not consume the authoritative global Graph projection.
- The fixed `Cabinet`, `문서`, `검색`, `연결`, and `그래프` nodes can misrepresent the user's current knowledge base and violate `GRF-001`, `GRF-002`, and `GRF-003` on the Home surface.
- Task 055 reopens the Home acceptance gate. Home must load the existing bounded global graph query, render only safe labels and real edges, expose truthful Loading/Empty/Failed states, and keep all internal identities out of visible markup.
- The plan returns to `complete` only after focused render/wiring tests, exposure audit, packaged smoke, and real-profile Home verification pass.
- Real-profile verification found seven current document pointers but only one Graph projection. Task 056 therefore extends the reopened gate to a bounded, idempotent startup reconciliation that backfills only non-ready current projections before Home acceptance can return to complete.

### 20.6 Home Knowledge Map Final Acceptance - 2026-07-19

- Task 055 removed the decorative Home knowledge map and connected the card to the authoritative global Graph query, safe display labels, real edges, document navigation, and explicit Loading/Empty/Failed/retry states.
- Home uses a dedicated bounded summary projection limit of 1,000 while rendering at most six high-degree nodes. The full Graph route retains its two-projection progressive paging policy.
- Task 056 added a framework-independent startup reconciliation usecase over the current-document catalog, current-version pointer, and projection-work ports. Ready documents are skipped and missing, active, or failed work follows the existing idempotent projection state machine.
- The actual profile startup increased durable Graph projections from 1 to 7 without rewriting document content or history. A second reconcile is idempotent in automated tests.
- The rebuilt native Home window displays `7개 항목 · 0개 연결`. The zero edge count is truthful because the current seven documents contain no projected document links.
- Five current documents actually have `Untitled Document` as their first Markdown line; the repeated label is therefore correct under the first-line-title policy and is not an internal ID or fallback path leak.
- Focused UI/controller/wiring tests passed 19/19; reconciliation unit tests passed 3/3; startup runtime integration passed 1/1; desktop binary check, package smoke, debug Tauri bundle, actual-profile restart/readback, native screenshot inspection, and `git diff --check` passed.
- The current plan status returns to `complete` for the defined macOS personal local desktop scope. Deferred platforms, server hosting, SaaS, collaboration, and multi-user scope remain excluded.

### 20.7 Stale Document Purge Correction - 2026-07-19

- User verification invalidated the assumption in Section 20.6 that all seven low-level current records were active user documents. Only `두번째 문서` belonged to the current user-facing Home document projection; six records were historical local leftovers.
- Task 057 permanently deleted the six records after explicit user approval. The purge covered current bodies, path indexes, both pointer stores, both version-history stores, and all derived search/link/Graph projection work.
- Preflight proved that the six records had no Canvas or asset association references. The retained document's single attachment association and asset object were preserved.
- Derived projection files were removed as complete checksum-protected units and regenerated through the existing bounded startup reconciliation; no projection payload was edited manually.
- Durable readback now reports exactly one current document, one pointer in each pointer store, one history in each version store, one search record, one link projection, and one Graph projection.
- An adversarial full app-data scan found zero remaining plain or encoded references to the six deleted document identities.
- Native screenshot inspection shows only `두번째 문서` and `1개 항목 · 0개 연결`; the rebuilt app remains running.
- This section supersedes the seven-document count in Section 20.6. The plan remains `complete` for the current macOS personal local desktop scope.