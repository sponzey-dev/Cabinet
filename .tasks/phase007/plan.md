# Obsidian-Style Unified Knowledge Graph and Node Viewer Plan

작성일: 2026-07-25  
기준 문서: `PROJECT.md`, `AGENTS.md`, `README.md`, `ROADMAP.md`  
공식 UX 기준: [Obsidian Graph view](https://obsidian.md/help/plugins/graph)  
이전 활성 계획 보관: `.tasks/phase006`

## 1. Goal and Scope

### 1.1 최종 목표

Sponzey Cabinet의 지식 지도와 모든 노드 기반 탐색 화면에 Obsidian Graph view의 사용자 경험을 동일한 상호작용 규칙으로 적용한다. 동일하다는 의미는 단순히 비슷한 버튼을 배치하는 것이 아니라, 사용자가 어느 노드 뷰어를 사용하더라도 같은 입력이 같은 결과를 만들고 같은 설정이 같은 시각적·물리적 의미를 가지는 것을 뜻한다.

다음 Obsidian Graph view 동작을 Cabinet의 공통 제품 계약으로 채택한다.

- 전역 지식 지도는 현재 workspace의 모든 표시 가능한 current document를 보여준다. page 또는 renderer safety bound에 도달했으면 일부 결과를 전체 결과처럼 표시하지 않고 명시적 incomplete 상태와 이어 불러오기 경로를 제공한다.
- 문서 로컬 지식 지도는 활성 문서를 중심으로 연결된 노드를 보여주고 depth로 탐색 범위를 조절한다.
- 노드 hover 또는 키보드 focus는 해당 노드와 직접 연결된 node/edge를 강조하고 나머지를 약화한다.
- 탐색 가능한 노드 click 또는 `Enter`는 해당 문서나 첨부를 연다.
- 노드 context menu는 해당 노드 종류에서 실제로 지원되는 동작만 제공한다.
- 마우스 wheel 또는 trackpad로 확대·축소하고, 배경 drag로 이동한다.
- 그래프에 키보드 focus가 있을 때 `+`/`-`로 확대·축소하고 방향키로 이동한다.
- `Shift`와 방향키를 함께 사용하면 더 큰 단위로 이동한다.
- 설정 버튼은 그래프 안에서 Filters, Groups, Display, Forces를 한 패널로 연다.
- `기본값 복원`은 현재 뷰의 필터·그룹·표시·물리 설정을 검증된 기본값으로 되돌린다.
- 필터는 제목/안전한 분류 검색, 태그, 첨부, 미해결 링크, 고아 문서를 제어한다.
- 그룹은 검색 규칙과 색상으로 노드를 구분한다.
- 표시 설정은 방향 화살표, label fade threshold, node size, link thickness, 시간순 animation을 제어한다.
- 물리 설정은 center force, repel force, link force, link distance를 제어한다.
- 로컬 지도는 전역 지도와 같은 설정 의미를 사용하며 추가로 depth를 제공한다.

### 1.2 공통 적용 대상

공통 계약을 다음 surface에 적용한다.

1. **Global Knowledge Graph**
   - `지식 지도` route의 전체 workspace 그래프다.
   - 연결이 없는 문서도 `고아 문서 표시`가 켜져 있으면 독립 node로 나타나야 한다.
   - 실제 projection과 current document catalog만 사용하고 fixture, 최근 문서 또는 선택 문서 추정값을 사용하지 않는다.
   - document catalog와 relation projection의 모든 page를 중복과 누락 없이 합성하고, 완료되지 않은 pagination을 전체 workspace 결과로 표시하지 않는다.
2. **Document Local Graph**
   - 문서 화면의 `이 문서의 지식 지도`다.
   - 활성 문서가 중심 node이며 depth 1부터 시작한다.
   - 활성 문서 변경 시 새 문서 중심으로 query와 camera가 일관되게 전환되어야 한다.
3. **Home Knowledge Map Summary**
   - Home의 `내 지식 지도`다.
   - 제한된 수의 node를 보여주는 summary variant이지만 hover/focus, click/Enter, 안전한 label, 안정적인 위치, 전체 화면 이동 규칙은 공통 계약을 따른다.
   - 현재 별도 고정 좌표 SVG/button 구현을 공통 topology viewer summary adapter로 교체한다.
4. **Future Topology Node Viewers**
   - 이번 계획은 새 future viewer나 차후 제품 기능을 구현하지 않는다.
   - 사용자가 별도 범위를 활성화해 새 topology viewer가 추가될 때 동일한 port, interaction policy와 preference schema를 사용하도록 generic contract gate만 유지한다.
5. **Canvas Node Surface**
   - Canvas는 사용자가 자유롭게 배치한 geometry가 canonical인 edgeless surface이므로 ForceAtlas2, Graph Groups, Graph Forces를 적용하지 않는다.
   - hover/focus, context menu, keyboard 접근, 내부 ID 비노출, node kind별 action 검증은 공통 `NodeViewerInteractionPolicy`를 사용한다.
   - Canvas의 single click은 편집 selection을 유지한다. Graph 계열의 single click open을 Canvas에 강제하지 않고, node open은 mode capability가 정의한 명시적 activation gesture 또는 action으로 수행한다.
   - Graph layout을 Canvas에 적용하거나 Canvas geometry를 Graph preference로 덮어쓰는 것을 금지한다.

### 1.3 제품 범위

- 현재 구현 및 릴리스 인증 범위는 macOS 개인용 로컬 데스크톱 앱이다.
- React presentation, TypeScript controller/adapter, Rust local query/projection 경계를 현재 범위로 사용한다.
- Windows/Linux native 인증과 Web/iOS/Android 제품 구현은 `deferred_future`로 유지한다.
- 멀티 사용자, 서버 호스팅, SaaS, 실시간 협업, RBAC, SSO/SCIM, 관리자 콘솔은 포함하지 않는다.
- 외부 서버, 외부 DB, 외부 검색 엔진, Git CLI 또는 수동 환경 설정을 요구하지 않는다.

### 1.4 범위 밖 항목

- Obsidian의 외형, 상표, 아이콘 배치 또는 색상을 pixel 단위로 복제하지 않는다.
- Cabinet의 Penpot 20260721 shell, 디자인 token과 한국어 label을 유지한다.
- Obsidian plugin API, vault 파일 구조, bookmark 포맷을 복제하지 않는다.
- 3D graph, AI clustering, semantic embedding, remote graph provider를 이번 계획에 포함하지 않는다.
- Graph node 위치를 문서 데이터나 Markdown에 저장하지 않는다.
- 사용자 입력 없이 Graph 관계를 새로 생성하거나 Markdown link를 자동 수정하지 않는다.

## 2. Current Plan Assessment

### 2.1 보관 결과

- 이전 Milkdown/Crepe 및 wikilink 자동완성 계획, `state.md`, `task001.md`부터 `task030.md`까지를 `.tasks/phase006`으로 이동했다.
- `.tasks/phase001`부터 `.tasks/phase005`까지의 기존 phase archive는 그대로 유지했다.
- 이전 계획의 완료 증거는 새 Graph 계획의 완료 증거로 재사용하지 않는다.
- 새 계획의 모든 완료 표시는 현재 source state에서 다시 검증한다.

### 2.2 현재 구현에서 유지할 강점

- `react_exploration_surfaces.ts`의 전역 지도와 `react_document_authoring_workbench.ts`의 로컬 지도는 `ReactTopologyVisualHost`를 공유한다.
- `TopologyVisualOrchestrator`가 renderer와 layout adapter를 조립하고 stale generation을 거부한다.
- `SigmaTopologyRendererAdapter`가 Sigma/Graphology를 presentation infrastructure로 격리한다.
- `ForceAtlas2TopologyLayoutAdapter`가 worker 기반 layout과 자원 해제를 담당한다.
- selection-only update에서는 topology를 다시 계산하지 않고 기존 position을 보존한다.
- 최초 layout 완료 전 provisional position을 숨겨 진입 시 위치가 갑자기 바뀌는 현상을 방지한다.
- node drag 후 position을 pin하고 자동 layout을 pause하는 최소 동작이 있다.
- global graph query와 local graph query가 `scope`로 구분되어 있다.
- global query는 bounded pagination과 session cap을 가지지만, document catalog와 projection catalog에 하나의 cursor를 함께 전달하는 현재 방식의 완전성은 검증되지 않았다.
- local query는 center document, depth, direction, unresolved, assets를 명시적으로 받는다.
- camera와 일부 graph preference가 검증된 내부 preference adapter를 통해 저장된다.
- title과 breadcrumb를 presenter에서 해결하고 일반 UI에 내부 ID와 저장 경로를 노출하지 않는다.
- 1k/5k/10k topology 성능 evidence schema와 fail-closed validator가 존재한다. 각 profile은 최소 20회 route cycle과 resize sample, blank stage·position/camera drift 0건, dispose 뒤 pending timer·active layout·active renderer 0건을 함께 증명해야 통과한다. report는 packaged macOS WebView의 measured 결과와 current source/app artifact fingerprint를 모두 요구하며 in-process 또는 simulated fixture는 release evidence가 될 수 없다. 현재 source fingerprint의 실제 측정 결과가 있다는 뜻은 아니며 Phase 9에서 다시 생성하고 검증한다.
- current document projection은 revision 1의 검증된 version timestamp를 선택적 최초 생성 시각으로 영속하고 이후 revision에서 불변으로 보존한다. native Global/Local Graph DTO, client-core, desktop transport와 presenter가 이 optional 값을 손실 없이 전달한다. legacy unknown은 추정하지 않으며 time-lapse 상태머신과 renderer visibility 연결은 Phase 9의 남은 작업이다.
- pure time-lapse controller는 authoritative 시각과 identity tie-break로 known document를 정렬하고 legacy/non-document unknown을 추정 없는 baseline으로 유지한다. `Idle/Playing/Paused/Completed/Cancelled/Disposed` 전이와 endpoint-complete edge visibility가 구현됐다. renderer projection과 Sigma/Graphology hidden mapping은 key/position을 제거하지 않아 visibility-only update가 layout을 재시작하지 않는다. Global/Local 공통 React host는 one-shot scheduler, 재생·일시정지·재개·초기화, reduced-motion 즉시 완료와 visible semantic accessibility를 연결하며 summary/Canvas에는 timeline control을 노출하지 않는다.

### 2.3 현재 구현의 주요 격차

1. **공통 viewer가 불완전하다**
   - Global과 Local은 renderer를 공유하지만 필터 toolbar와 상세 panel을 각각 별도로 구현한다.
   - 구현 증거: Home summary는 authoritative graph에서 degree, 안전 label과 identity 순으로 최대 6개를 결정적으로 고른 뒤 공통 presenter/model과 `ReactTopologyVisualHost(mode="summary")`를 사용한다. 별도 SVG, 고정 좌표와 Home 전용 node action은 제거됐다.
   - 남은 격차는 Canvas의 공통 interaction subset과 새 viewer 등록 gate다.
2. **Obsidian과 activation 규칙이 다르다**
   - 현재 Sigma adapter는 single click을 selection, double click을 open으로 사용한다.
   - 목표 계약은 hover로 관계를 미리 보고 single click/Enter로 열며 context menu로 추가 작업을 제공하는 것이다.
3. **hover/focus 관계 강조가 없다**
   - 현재 emphasis는 selected/center에서만 계산된다.
   - renderer event에 hover enter/leave와 background activation이 없다.
4. **설정 경험이 분산되고 부족하다**
   - graph setting panel, 기본값 복원, group rule, display slider, force slider가 없다.
   - 로컬 필터가 문서 우측 panel에 chip으로 나열되어 공간을 과도하게 사용한다.
   - 전역 route의 depth control은 global scope에서 disabled 상태로 노출되어 의미가 불명확하다.
5. **필터와 projection 계약이 Obsidian parity에 부족하다**
   - tag node와 tag filter가 renderer kind에 없다.
   - orphan document의 포함 여부를 명시하는 query가 없다.
   - unresolved와 existing-only의 사용자 의미가 별도 규칙으로 정리되지 않았다.
   - loaded page에서만 제목 substring filter를 수행하므로 전역 workspace 검색과 visual filter 의미가 혼재한다.
6. **표시와 물리 제어가 hard-coded다**
   - node size, edge size/color, label threshold가 mapper에 고정되어 있다.
   - ForceAtlas2 gravity와 slowDown이 adapter에 고정되어 있다.
   - link distance와 link force를 사용자 preference로 전달할 port가 없다.
7. **키보드와 context menu 계약이 부족하다**
   - 숨겨진 semantic list의 roving focus는 있지만 graph camera arrow pan, `+`/`-` zoom, context menu keyboard invocation이 없다.
   - node context menu action을 node kind별 capability로 검증하는 계약이 없다.
8. **layout 안정성 규칙이 부분적이다**
   - 최초 진입 jump는 차단했지만 filter/group/display 변경 중 position 유지 규칙이 명시되지 않았다.
   - topology mutation 시 기존 node position을 initial position으로 전달하지 않아 새 node 하나 때문에 전체 cluster가 크게 이동할 위험이 있다.
9. **preference scope가 불명확하다**
   - 현재 schema는 depth, direction, kind toggles와 camera 한 벌만 보존한다.
   - global camera와 local camera, summary behavior가 분리되지 않는다.
   - group/display/force 설정의 migration과 corrupt fallback이 없다.
10. **전역 Graph 완전성 계약이 안전하지 않다**
   - `GetGlobalKnowledgeGraphUsecase`가 current document catalog와 graph projection catalog에 같은 cursor를 전달하고 두 `next_cursor` 중 하나만 반환한다.
   - 두 catalog의 정렬 순서나 page 경계가 다르면 document 또는 projection이 건너뛰어질 수 있다.
   - desktop merge가 page별 `candidateCount`를 단순 합산하므로 page 사이에 중복 node가 있으면 표시 count를 과대 계산할 수 있다.
   - 10k session cap 도달을 전체 Graph 완료처럼 표시해서는 안 되며 explicit incomplete/capacity state로 처리해야 한다.
11. **문서 변경과 모든 Graph surface의 갱신 계약이 분산되어 있다**
   - 문서 생성, current version 저장, 첫 줄 제목 변경, 삭제, wikilink 변경과 asset association 변경 뒤 Global, Local, Home Summary가 같은 projection revision으로 갱신된다는 공통 계약이 없다.
   - 여러 변경이 연속으로 발생할 때 refresh를 coalesce하고 stale query/layout generation을 폐기하는 규칙이 필요하다.
   - 구현 증거: current 삭제는 expected version guard, current projection/pointer 제거, `DocumentDeleted` fan-out과 복구 재시도 경계까지 연결됐다. 저장 완료 문서의 제목 기반 확인 UI, 실패 시 현재 selection 보존, 성공 시 빈 Document route 전환, Local Graph center close, root-owned Home/사이드바 reload와 Graph refresh 요청도 연결됐다.
12. **기준 문서의 활성 계획 설명이 오래되었다**
   - `PROJECT.md`, `README.md`, `ROADMAP.md`는 현재 `.tasks/plan.md`가 Crepe/wikilink 계획이라고 설명하지만 해당 계획은 `.tasks/phase006`에 보관되었다.
   - 이 문구는 이번 Graph 계획의 완료 증거로 사용하지 않는다. Phase 9의 검증이 끝난 뒤 실제 구현 상태와 활성 계획 설명을 함께 갱신한다.
13. **workspace 전체 Graph snapshot authority가 없다**
   - 현재 `GraphProjectionRecord.freshness_revision`은 각 center document의 current version과 projection 일치 여부만 나타낸다.
   - current document catalog와 모든 projection page가 하나의 workspace 시점에 속한다는 것을 보장하는 revision 또는 snapshot token은 현재 port에 없다.
   - composite cursor에 존재하지 않는 workspace revision을 임의로 넣지 말고, Phase 2 첫 작업에서 snapshot authority와 mutation 시 갱신 책임을 port 계약으로 먼저 정의해야 한다.

### 2.4 충돌 해결

- 기존 `single click 선택 + double click 열기`는 Obsidian식 `hover/focus 관계 확인 + single click/Enter 열기`로 교체한다.
- 선택 상세는 제거하지 않는다. hover/focus/keyboard selection이 상세 정보를 갱신하고 activation 직전에도 selection을 확정한다.
- node drag는 click과 분리한다. pointer 이동이 명시적 drag threshold를 넘은 경우 activation을 발생시키지 않는다.
- Home 고정 좌표 summary는 공통 viewer summary mode로 교체한다.
- Canvas는 공통 node interaction subset만 적용하고 force-directed layout과 graph filter를 적용하지 않는다.
- 현재 graph preference는 schema migration을 거쳐 확장한다. environment variable이나 숨겨진 global singleton으로 대체하지 않는다.
- 전역 Graph의 current document와 relation projection은 독립 cursor 또는 두 cursor를 포함한 opaque composite cursor로 순회한다. 한 catalog의 cursor를 다른 catalog에 재사용하지 않는다.
- pagination 구현 전에 `WorkspaceGraphSnapshotPort`를 추가해 current document와 projection page가 같은 snapshot token으로 조회되는 계약을 고정한다. adapter가 이 계약을 제공하지 못하면 cursor 구현을 진행하지 않는다.
- session safety bound는 정상 완료가 아니다. bound 도달 시 마지막으로 검증된 graph를 유지하고 `IncompleteCapacity` 상태와 사용자 action을 제공하며 전체 문서 수라고 주장하지 않는다.
- document mutation은 durable write와 projection revision 확정 뒤 공통 graph refresh signal을 발행한다. 각 surface가 저장 command를 직접 가로채거나 서로 다른 임시 graph를 만들지 않는다.
- 기준 문서의 오래된 활성 계획 문구는 현재 구현을 검증하기 전 선행 수정하지 않고 Phase 9에서 검증 결과와 함께 갱신한다.

### 2.5 주요 문서 충돌 ledger

#### `DOC-001` - `PROJECT.md` 활성 계획 상태

- Severity/Type: Major / Status drift
- Plan location: `.tasks/plan.md` > `1. Goal and Scope`
- Document location: `PROJECT.md:76` > `현재 구현 기준선`, 특히 `PROJECT.md:78`
- Conflict: `PROJECT.md`는 활성 계획을 Crepe/wikilink 구현 계획으로 설명하지만 해당 계획은 `.tasks/phase006`에 보관되었고 현재 활성 계획은 unified Graph/node viewer다.
- Authority/Resolution: 제품 범위와 editor 기준은 `PROJECT.md`를 유지한다. 활성 계획 상태만 Phase 9에서 실제 구현 및 검증 결과와 함께 갱신한다.
- Impact/Status: 현재 Graph 계획의 완료 여부를 `PROJECT.md:78`로 판단하지 않는다. `Document update required`.

#### `DOC-002` - `README.md` 활성 계획 및 완료 주장

- Severity/Type: Major / Status drift
- Plan location: `.tasks/plan.md` > `2. Current Plan Assessment`
- Document location: `README.md:5` > `Current State`, 특히 `README.md:9`
- Conflict: `README.md`는 Crepe/wikilink 계획의 자동 회귀 완료 상태를 현재 `.tasks/plan.md`의 상태처럼 설명한다.
- Authority/Resolution: 실행 방법과 현재 제품 사용 설명은 `README.md`를 유지하되, 이번 Graph phase 완료 증거로 재사용하지 않는다. Phase 9에서 source fingerprint 기반 결과로 교체한다.
- Impact/Status: 과거 editor 검증은 Graph 완료 증거가 아니다. `Document update required`.

#### `DOC-003` - `ROADMAP.md` 활성 계획 항목

- Severity/Type: Major / Status drift
- Plan location: `.tasks/plan.md` > `5. Implementation Phases`
- Document location: `ROADMAP.md:42` > `현재 개발 상태`, 특히 `ROADMAP.md:45`
- Conflict: 로드맵의 활성 계획이 Crepe/CodeMirror 유지 계획으로 남아 현재 9개 Graph phase와 일치하지 않는다.
- Authority/Resolution: macOS 개인 로컬 범위와 장기 단계는 `ROADMAP.md`를 우선한다. 활성 계획 설명만 Phase 9에서 구현 결과에 맞춰 갱신한다.
- Impact/Status: 제품 범위 충돌은 없지만 진행 상태를 오해할 수 있다. `Document update required`.

## 3. Architecture and Boundaries

### 3.1 목표 구조

```text
GlobalGraphQuery / LocalGraphQuery / HomeGraphSummaryQuery
  -> usecase output DTO
  -> Tauri transport adapter
  -> GraphDisplayPresenter
  -> TopologyViewModelBuilder
  -> TopologyViewerController
       -> NodeViewerInteractionPolicy (pure)
       -> TopologyFilterPolicy (pure)
       -> TopologyGroupPolicy (pure)
       -> TopologyPreferenceController (pure)
  -> ReactTopologyViewer
       -> SigmaTopologyRendererAdapter
       -> ForceAtlas2TopologyLayoutAdapter
       -> GraphSettingsPanel
       -> NodeContextMenu
       -> SemanticNavigationAdapter
```

### 3.2 공통 계약

#### `NodeViewerInteractionPolicy`

Graph, Home summary, Document local graph, Canvas가 공유하는 pure policy다.

```text
NodeViewerInput:
  viewerId
  nodeKey
  nodeKind
  capability
  pointerPosition?
  keyboardOrigin?

NodeViewerEvent:
  FocusEntered
  FocusLeft
  PointerEntered
  PointerLeft
  PointerPressed
  PointerMoved
  PointerReleased
  ActivateRequested
  ContextRequested
  BackgroundActivated
  ViewerDisposed

NodeViewerDecision:
  interactionState
  selectionCommand?
  activationCommand?
  contextMenuCommand?
  dragCommand?
  announcement?
```

규칙:

- node key는 callback payload로만 사용하고 visible label로 표시하지 않는다.
- hover와 keyboard focus는 같은 neighborhood emphasis 결과를 만든다.
- click과 drag는 threshold와 release target으로 결정적으로 구분한다.
- Global, Local, Summary는 navigable node의 click release를 activation으로 결정한다.
- Canvas는 click release를 selection으로 결정하고 explicit activation request에서만 open command를 만든다.
- disabled 또는 navigation 불가 node는 open command를 만들지 않는다.
- context menu에는 capability가 허용한 command만 포함한다.
- background activation은 transient hover/focus emphasis와 context menu를 닫는다.

#### `TopologyViewerMode`

```text
Global:
  source = progressively loaded complete workspace graph
  center = none
  depth = not applicable
  supports settings/groups/timeline/pagination

Local:
  source = active document neighborhood
  center = active document
  depth = 1..N within backend-supported bound
  supports settings/groups/timeline

Summary:
  source = deterministic bounded global summary
  center = highest-priority safe document or none
  settings panel = hidden
  settings semantics = inherited read-only summary defaults
  click/hover/keyboard/open = common behavior

Canvas:
  source = durable canvas viewport
  layout = user-authored geometry
  graph filters/forces/groups = unsupported by design
  node interaction = common accessibility/context subset
  single click = editor selection
  explicit activation = capability-approved open
```

#### `TopologyViewerPreference`

기존 `DesktopGraphPreference`를 versioned schema로 확장한다.

```text
TopologyViewerPreference:
  schemaVersion
  global:
    filter
    groups
    display
    forces
    camera
  local:
    depth
    direction
    filter
    groups
    display
    forces
    camera

Filter:
  searchExpression
  showTags
  showAttachments
  existingDocumentsOnly
  showOrphans
  showExternalLinks

Group:
  groupId
  enabled
  query
  colorToken
  priority

Display:
  showArrows
  textFadeThreshold
  nodeScale
  linkThickness
  animationMode

Forces:
  centerForce
  repelForce
  linkForce
  linkDistance
```

규칙:

- raw CSS color 대신 검증된 Cabinet graph color token 또는 bounded color value를 사용한다.
- group priority는 목록 순서이며 첫 번째로 일치하는 enabled group의 색상을 적용한다.
- corrupt preference는 전체 runtime을 실패시키지 않고 검증된 default로 대체한다.
- global과 local camera를 분리한다.
- Summary는 별도 user preference를 저장하지 않는다.
- preference는 workspace open 시 adapter에서 한 번 읽고 검증한 immutable snapshot으로 controller에 전달한다.
- 사용자가 UI에서 변경한 preference는 environment 변경이 아니라 명시적 application command다.
- save failure는 현재 session의 검증된 preference를 유지하고 사용자에게 저장 실패를 안전하게 알린다.

#### `GlobalGraphCursor`와 완전성

전역 Graph pagination은 서로 다른 두 catalog를 하나의 raw document ID cursor로 순회하지 않는다.

```text
WorkspaceGraphSnapshotPort:
  beginSnapshot(workspaceId) -> snapshotToken
  listCurrentDocuments(snapshotToken, documentCursor?)
  listGraphProjections(snapshotToken, projectionCursor?)
  validateSnapshot(snapshotToken) -> Valid | Changed | Expired

GlobalGraphCursor:
  schemaVersion
  documentCursor?
  projectionCursor?
  documentExhausted
  projectionExhausted
  snapshotToken
```

규칙:

- cursor는 usecase와 transport가 검증하는 opaque token이며 일반 UI, accessibility tree와 로그에 노출하지 않는다.
- snapshot token의 생성과 검증은 usecase가 소비하는 port 뒤에 두고 filesystem, DB 또는 adapter generation 값을 usecase DTO에 직접 노출하지 않는다.
- local adapter는 current document catalog와 graph projection catalog가 같은 token에서 읽히도록 snapshot을 제공한다. 기존 저장소가 이를 지원하지 않으면 두 catalog mutation이 함께 증가시키는 monotonic workspace graph revision을 infrastructure boundary에 추가한다.
- current document catalog와 graph projection catalog는 각자 자신의 cursor로만 다음 page를 조회한다.
- `complete=true`는 두 catalog가 모두 exhausted이고 snapshot token이 마지막 검증에서도 `Valid`일 때만 반환한다.
- node와 edge는 stable identity로 deduplicate하고 `candidateCount`, `loadedNodeCount`, `loadedEdgeCount`를 합성 결과에서 다시 계산한다.
- relation projection에 없는 current document도 document node로 포함한다.
- document catalog에 없는 deleted document node와 해당 dangling edge는 결과에서 제거한다.
- page 도중 revision이 바뀌면 기존 page와 새 page를 섞지 않고 `RevisionChanged`를 반환해 첫 page부터 재시작한다.
- safety bound 도달은 `IncompleteCapacity`이며 `Ready/Complete`가 아니다.

#### `GraphLoadState`

Graph query와 refresh 절차는 React component의 boolean 조합이 아니라 순수 application policy로 관리한다.

```text
State:
  Idle
  LoadingFirstPage
  LoadingNextPage
  Complete
  RefreshQueued
  Refreshing
  Stale
  IncompleteCapacity
  Failed
  Disposed

Event:
  LoadRequested
  PageLoaded
  CatalogsExhausted
  RefreshRequested
  RefreshCoalesced
  SnapshotChanged
  CapacityReached
  LoadFailed
  RetryRequested
  DisposeRequested
```

규칙:

- transition function은 renderer, React, Tauri와 외부 I/O에 의존하지 않고 next state와 side-effect request만 반환한다.
- React와 Sigma adapter는 event를 전달하고 command를 실행할 뿐 상태 전이 규칙을 소유하지 않는다.
- `CatalogsExhausted`는 snapshot token이 valid일 때만 `Complete`로 전이한다.
- `SnapshotChanged`는 mixed page를 버리고 최신 snapshot의 `LoadingFirstPage`로 전이한다.
- `CapacityReached`는 마지막 verified graph를 유지한 `IncompleteCapacity`로 전이한다.
- refresh 실패는 마지막 verified graph가 있으면 `Stale`, 없으면 `Failed`로 전이한다.
- `Disposed` 뒤 page, refresh와 layout callback은 상태와 renderer를 변경하지 않는다.

#### `GraphRefreshContract`

Graph 갱신은 route별 임시 callback이 아니라 durable mutation 결과를 입력으로 받는 application-level 계약으로 통합한다.

```text
GraphRefreshCause:
  DocumentCreated
  CurrentVersionCommitted
  DerivedTitleChanged
  DocumentDeleted
  LinkProjectionReplaced
  AssetAssociationChanged
  ProjectionRepaired

GraphRefreshRequest:
  workspaceId
  sourceRevision
  cause

GraphRefreshDecision:
  refreshGlobal
  refreshLocalCenter?
  refreshHomeSummary
  invalidateAppearanceOnly = false
```

규칙:

- durable write 또는 projection replacement가 성공하기 전에 refresh 완료를 표시하지 않는다.
- 연속 mutation은 workspace와 source revision 기준으로 coalesce하고 가장 최신 generation만 적용한다.
- 현재 열린 local center가 삭제되면 임의 첫 node로 바꾸지 않고 명시적 empty/closed-document 상태로 전환한다.
- 제목만 바뀌어도 current label과 group/search match를 다시 계산하되 selection 때문에 layout을 재시작하지 않는다.
- topology가 실제로 바뀌면 기존 node position을 seed로 사용해 새 generation을 시작한다.
- refresh 실패는 마지막 verified graph를 유지하고 stale 상태와 retry action을 제공한다.

### 3.3 Renderer와 layout port 확장

`TopologyRendererPort`는 vendor와 독립된 의미만 표현한다.

추가 renderer event:

- `NodeHovered`
- `NodeHoverCleared`
- `NodeContextRequested`
- `BackgroundActivated`
- `NodeDragStarted`
- `NodeDragCompleted`
- `CameraChanged`

추가 renderer command:

- `applyAppearance(appearance)`
- `panBy(delta)`
- `zoomBy(step)`
- `openContextMenu(anchor)`
- `closeContextMenu()`

추가 model:

- node kind `tag`
- node visual group token
- hover/focus/selected/center emphasis를 분리한 presentation state
- directed edge arrow 여부
- label visibility policy
- node scale와 edge thickness

`TopologyLayoutRequest`에는 검증된 force setting과 기존 position을 포함한다.

```text
TopologyLayoutRequest:
  generation
  nodes:
    key
    initialPosition?
    pinnedPosition?
  edges
  forces:
    centerForce
    repelForce
    linkForce
    linkDistance
  reducedMotion
  iterationLimit
  timeoutMs
```

layout 규칙:

- 기존 node는 topology가 바뀌어도 마지막 안정 position을 initial position으로 사용한다.
- 새 node만 deterministic seed position에서 시작한다.
- hover, focus, selection, label, group color, arrow, node size, link thickness 변경은 layout을 재시작하지 않는다.
- force setting 또는 topology 변경만 새 layout generation을 시작한다.
- stale generation은 renderer에 적용하지 않는다.
- 최초 안정 position 전 provisional graph를 노출하지 않는다.
- node drag 완료는 해당 node를 pin하고 simulation을 pause한다.
- `기본값 복원`은 pin을 해제하고 default force로 새 generation을 시작한다.
- reduced-motion 환경에서는 긴 animation을 사용하지 않고 deterministic final state를 즉시 적용한다.

### 3.4 Query와 projection 경계

필터 의미를 다음 두 층으로 분리한다.

1. **Data query filter**
   - 전체 workspace 결과의 포함 여부를 결정한다.
   - tags, attachments, existing documents, orphans, unresolved links를 다룬다.
   - DB/index/projection 접근은 Rust/Tauri boundary에서 수행한다.
2. **Visual filter and groups**
   - 이미 반환된 bounded DTO에서 safe label, tag, group breadcrumb로 표시와 색상을 계산한다.
   - 내부 ID, 파일명, 저장 경로, 본문 전체를 검색하지 않는다.
   - visual filter 결과에서 양 끝 node가 없는 edge는 제거한다.

필요한 query 확장:

- global query는 독립 document/projection cursor를 포함한 opaque composite cursor와 source revision을 사용한다.
- global query에 `includeTags`, `includeOrphans`, `existingDocumentsOnly`, bounded search expression을 추가한다.
- local query에 backend가 검증하는 depth 범위를 추가하되 첫 release bound는 성능 evidence로 결정한다.
- node DTO에 필요한 경우 `tags`, `createdAt`, `isOrphan` 같은 안전한 presentation metadata를 추가한다.
- tag와 time-lapse 데이터가 current projection에서 제공되지 않으면 adapter에서 추정하지 않는다. 먼저 usecase output과 projection contract를 추가한다.
- global graph는 모든 current document를 candidate로 삼고 pagination된 node/edge 결과를 반환한다.
- 고아 문서는 edge가 없어도 node 결과에 포함한다.
- deleted document, stale title, old version link를 표시하지 않는다.
- global query의 `complete`, `candidateCount`, `loadedNodeCount`, `loadedEdgeCount`, `nextCursor`는 deduplicate된 합성 결과와 일치해야 한다.
- 각 page query와 current revision 검증은 정상 index에서 p95 300ms 목표를 적용한다. 전체 workspace 조립은 background pagination으로 진행하되 첫 meaningful graph를 막지 않는다.

### 3.5 Surface 조립 규칙

- Global, Local, Summary는 하나의 `ReactTopologyViewer`와 같은 controller를 사용한다.
- surface별 React component는 mode와 capability만 전달하고 interaction logic을 복제하지 않는다.
- 공통 settings panel은 Global과 Local에서 같은 section과 control 의미를 사용한다.
- Local에서만 depth control을 settings panel 최상단에 표시한다.
- Summary는 settings panel을 숨기고 `전체 화면` action을 제공한다.
- node detail과 context menu는 같은 safe `NodePresentation`을 사용한다.
- Graph route와 document route가 각자 node kind label, action availability, color를 다시 계산하지 않는다.
- future topology viewer는 공통 contract suite를 통과해야 current UI action catalog에 등록할 수 있다.

### 3.6 UI 구조

Full topology viewer:

```text
Graph Surface
  Header
  Stage
    Sigma Canvas
    Initial Layout Status
    Empty / Failed / Repairing Overlay
    Settings Button (top-right)
    Settings Panel
      Local Depth (Local only)
      Filters
      Groups
      Display
      Forces
      Restore Defaults
    Node Context Menu
    Zoom / Fit Controls
    Legend
    Screen Reader Summary
```

UI 규칙:

- settings panel은 stage 위 overlay로 열고 graph viewport의 width를 갑자기 바꾸지 않는다.
- panel open/close로 node position이나 camera가 바뀌지 않는다.
- control은 icon과 tooltip을 사용하고 slider에는 현재 값과 accessible label을 제공한다.
- 좁은 document inspector에서는 panel을 stage 전체 overlay 또는 anchored popover로 표시하되 control을 toolbar 한 줄에 압축하지 않는다.
- context menu는 viewport 안으로 clamp하고 scroll/resize/document switch 시 닫는다.
- hover label은 node와 겹치지 않도록 renderer label policy로 처리한다.
- 내부 ID, 파일명, storage path는 label, tooltip, context menu, screen-reader text에 표시하지 않는다.

## 4. Cross-Cutting Rules

- **GV-TDD**: 각 phase는 pure policy 또는 port contract의 실패 테스트를 먼저 작성하고 최소 구현으로 통과시킨 뒤 adapter/UI를 연결한다. 검증하지 않은 항목을 완료로 표시하지 않는다.
- **GV-TIDY**: 기존 Global/Local/Home 중복 추출, naming, file move, dead control 제거는 동작 변경과 분리한다. Tidy 변경 후 기존 테스트가 모두 통과해야 한다.
- **GV-BOUNDARY**: Domain은 Graph UI, Sigma, ForceAtlas2, React, Tauri에 의존하지 않는다. Usecase는 명시적 input/output과 port만 사용한다. Sigma/Graphology/ForceAtlas2는 desktop infrastructure adapter 안에 둔다.
- **GV-IO**: DB, filesystem, index, network, environment, Tauri global 접근은 transport/infrastructure boundary에서만 수행한다. renderer, React component, interaction policy, group policy는 fake port로 테스트 가능해야 한다.
- **GV-CONFIG**: 환경 변수와 외부 config file을 추가하지 않는다. environment는 bootstrap에서 한 번만 읽는다. Graph preference는 명시적 user preference application data이며 composition root에서 port를 주입한다. 런타임 environment 재조회나 mutable singleton을 금지한다.
- **GV-LOG**: 정상 hover, pan, zoom, click, settings 변경은 Product Log에 남기지 않는다. `graph.load.incomplete_capacity`, `graph.refresh.failed`, `graph.preference.save_failed`, query/layout/renderer 실패만 stable event name, masked workspace identity, error code, retryability와 duration bucket으로 기록한다. query text, title, tag, group label, document ID, Markdown, path는 기록하지 않는다. 새 Field Debug 출력을 추가하지 않으며 기존 Field Debug session은 명시적 범위·만료·마스킹이 있을 때만 사용한다. Development Log는 test/local build에만 두고 production 기본 결과물에서 비활성화한다.
- **GV-STATE**: graph load/refresh, viewer lifecycle, interaction과 timeline transition은 framework-independent pure policy로 정의하고 React/Sigma/Tauri adapter가 상태 규칙을 소유하지 않게 한다. graph load는 `Idle/LoadingFirstPage/LoadingNextPage/Complete/RefreshQueued/Refreshing/Stale/IncompleteCapacity/Failed/Disposed`, viewer lifecycle은 `Unmounted/Initializing/LayingOut/Stable/Paused/Failed/Disposing`, interaction은 `Idle/Hovered/Focused/Pressed/Dragging/ContextOpen/Navigating`, timeline은 `Idle/Playing/Paused/Completed/Cancelled`를 사용한다. settings panel의 단순 `Closed/Open`은 지역 UI state로 두되 다른 절차 flag와 결합하지 않는다.
- **GV-COMPLETENESS**: Global은 current document와 relation projection을 독립 cursor로 끝까지 순회하고 stable identity로 deduplicate한다. 두 catalog가 같은 revision에서 exhausted되기 전에는 complete를 반환하지 않는다. safety bound 도달, revision change와 page conflict를 성공으로 표시하지 않는다.
- **GV-FRESHNESS**: document create/save/title/delete, link projection과 asset association 변경은 durable revision 확정 뒤 Global, Local, Home Summary refresh를 요청한다. refresh는 coalesce하며 stale generation을 폐기하고 마지막 verified graph를 보존한다.
- **GV-STABILITY**: appearance-only 변경은 layout generation을 만들지 않는다. topology/force 변경은 이전 position을 seed로 사용한다. selection과 hover 때문에 node가 이동하면 실패다. 최초 provisional coordinate, stale generation, route disposal 뒤 result를 노출하지 않는다.
- **GV-UX-PARITY**: Global, Local, Summary에서 hover/focus 강조, click/Enter activation, context menu, drag threshold, pan/zoom, label, node kind action 의미를 복제 구현하지 않는다. Canvas는 같은 policy의 accessibility/context subset을 사용하되 click selection을 보존한다. mode capability가 금지한 control은 disabled로 노출하지 말고 렌더링하지 않는다.
- **GV-ACCESS**: graph stage는 keyboard focus를 받을 수 있어야 한다. `+`/`-`, arrow, `Shift+arrow`, `Enter`, `ContextMenu`/`Shift+F10`, `Escape`를 지원한다. semantic node list는 visual canvas와 같은 node universe와 selection을 공유한다. focus indicator, forced-colors, reduced-motion, screen-reader announcement를 검증한다.
- **GV-PERF**: 각 사용자-facing Graph query page와 current revision 검증은 정상 index에서 p95 300ms 목표를 유지한다. initial layout p95는 3,000ms 이하, hover/pan/settings p95와 resize 단일 main-thread task는 50ms 이하로 제한한다. 각 1k/5k/10k profile은 최소 20개 heap sample을 수집하고 peak heap delta 128MiB 이하, 20회 route dispose 뒤 retained heap delta 32MiB 이하를 증명한다. hover/focus reducer와 appearance update는 10k fixture에서 synchronous unbounded scan을 매 pointer event마다 반복하지 않는다. 1k/5k/10k에서 query, initial layout, interaction frame, memory와 resource disposal evidence를 현재 source fingerprint로 기록한다.
- **GV-PRIVACY**: 일반 UI, accessibility tree, screenshot evidence와 로그에 내부 document/version/asset ID, file name, storage path, Graph projection cursor를 노출하지 않는다.
- **GV-DATA**: graph는 current document/link/asset/tag projection을 읽기만 한다. UI interaction과 settings가 Markdown, document relation, Canvas geometry를 수정하지 않는다.
- **GV-SCOPE**: macOS local desktop만 release gate에 포함한다. deferred platform이나 서버 기능을 현재 task로 만들지 않는다.

## 5. Implementation Phases

### Phase 1. Common Viewer Contract and Baseline

목표와 범위:

- 모든 node viewer가 따라야 할 interaction, mode, capability, preference, appearance 계약을 먼저 고정한다.
- 현재 사용자 동작을 바꾸기 전에 Global/Local/Home/Canvas 차이를 executable test로 기록한다.

변경할 경계:

- `apps/desktop/src/node_viewer_interaction_policy.ts`
- `apps/desktop/src/topology_viewer_contract.ts`
- `apps/desktop/src/topology_renderer_port.ts`
- 공통 contract test와 import boundary test
- 현재 action manifest 및 requirement evidence의 Graph 항목

먼저 실패할 테스트:

- hover와 keyboard focus가 동일한 neighbor emphasis command를 만든다.
- pointer press/release와 drag threshold가 click activation과 drag completion을 구분한다.
- navigation 불가 node는 activation command를 만들지 않는다.
- Global/Local/Summary capability가 지원하지 않는 control을 구분한다.
- Canvas는 force/group capability를 거부하고 node interaction subset만 허용한다.
- Canvas single click은 selection을 만들고 Graph node activation command를 만들지 않는다.
- visible presentation이 internal key를 label로 fallback하지 않는다.
- renderer port가 vendor type을 import하지 않는다.

최소 구현:

- pure type, transition, capability validator와 fake renderer contract만 추가한다.
- 실제 Sigma event와 React UI를 변경하지 않는다.

검증:

```text
node --experimental-strip-types --test \
  apps/desktop/tests/node_viewer_interaction_policy_tests.ts \
  apps/desktop/tests/topology_renderer_port_tests.ts \
  apps/desktop/tests/*graph*contract*.ts
```

관찰 가능한 완료 조건:

- 공통 event에서 selection, activation, drag, context command가 결정적으로 계산된다.
- 네 surface의 capability matrix가 테스트로 고정된다.
- 기존 UI 동작은 변하지 않는다.

고유 위험과 중단 조건:

- current Canvas activation 의미가 Graph와 충돌하면 공통 subset을 더 좁히고 Canvas geometry command를 topology contract에 넣지 않는다.

적용 규칙: `GV-TDD`, `GV-TIDY`, `GV-BOUNDARY`, `GV-STATE`, `GV-UX-PARITY`, `GV-PRIVACY`.

### Phase 2. Authoritative Global Graph Completeness and Mutation Freshness

목표와 범위:

- 전역 Graph가 current document와 relation projection을 누락·중복 없이 합성하도록 pagination 계약을 먼저 바로잡는다.
- 문서 및 관계 mutation 뒤 Global, Local, Home Summary가 같은 durable revision으로 자동 갱신되는 공통 흐름을 고정한다.

변경할 경계:

- Rust global graph usecase input/output과 graph projection/current document reader port
- local adapter의 independent cursor 또는 composite cursor 구현
- Tauri global graph transport DTO
- desktop graph controller의 page merge, completeness와 capacity state
- composition root의 typed graph refresh signal wiring

먼저 실패할 테스트:

- document catalog와 projection catalog의 정렬 순서와 page 크기가 달라도 모든 current document와 relation이 정확히 한 번 포함된다.
- workspace snapshot token 없이 complete 결과를 만들 수 없으며 invalid/expired token은 안정적인 failure 또는 restart decision을 반환한다.
- 한 catalog만 먼저 exhausted되어도 다른 catalog의 pagination을 끝까지 계속한다.
- page 사이 중복 node/edge가 stable identity로 deduplicate되고 count가 과대 계산되지 않는다.
- page 도중 source revision이 바뀌면 서로 다른 revision의 결과를 섞지 않고 첫 page 재시작 decision을 반환한다.
- deleted document와 dangling edge는 current result에 남지 않고, relation 없는 current document는 독립 node로 남는다.
- session safety bound 도달은 `IncompleteCapacity`이며 `Ready/Complete`가 아니다.
- document create/save/title/delete, link projection replacement와 asset association mutation이 durable completion 뒤 한 번의 coalesced refresh를 요청한다.
- 연속 mutation 중 stale graph query와 layout generation은 최종 surface에 적용되지 않는다.
- 열린 local center가 삭제되면 임의 문서를 center로 선택하지 않고 명시적 empty state를 반환한다.
- refresh 실패는 마지막 verified graph를 보존하고 stable error code와 retryability를 반환한다.
- `GraphLoadState`의 complete, snapshot changed, capacity, refresh failure, retry와 dispose 전이가 pure transition test를 통과한다.
- 각 page query와 revision guard가 정상 index fixture에서 p95 300ms 이내다.

최소 구현:

- 먼저 `WorkspaceGraphSnapshotPort`와 fake port contract를 추가한 뒤 두 catalog의 진행 상태와 snapshot token을 가진 opaque composite cursor를 추가한다.
- usecase가 deduplicate된 node/edge/count와 `complete`, `sourceRevision`, `nextCursor`를 반환하게 한다.
- existing mutation completion point에서 typed `GraphRefreshRequest`를 발행하고 root controller가 Global/Local/Home refresh를 조정한다.
- route component가 저장·삭제 command를 직접 가로채거나 임시 node를 삽입하지 않는다.

검증:

```text
cargo test -p cabinet-usecases --test global_graph_tests --locked --offline
cargo test -p cabinet-adapters --test durable_global_graph_listing_tests --locked --offline
node --experimental-strip-types --test \
  apps/desktop/tests/tauri_global_graph_transport_tests.ts \
  apps/desktop/tests/desktop_graph_controller_tests.ts \
  apps/desktop/tests/desktop_entry_route_integration_tests.ts
```

관찰 가능한 완료 조건:

- link가 없는 문서를 포함한 모든 current document가 pagination 완료 뒤 전역 지도에 정확히 한 번 나타난다.
- 생성, 저장, 첫 줄 제목 변경, 삭제, wikilink와 첨부 association 변경이 수동 재구축 없이 세 Graph surface에 반영된다.
- incomplete, revision conflict와 refresh failure를 빈 graph 또는 완료 상태로 숨기지 않는다.
- cursor, revision과 내부 identity가 사용자 UI와 로그에 노출되지 않는다.

고유 위험과 중단 조건:

- 두 catalog가 비교 가능한 workspace revision을 제공하지 않으면 adapter에서 시간을 추정하지 않는다. 먼저 revision snapshot port를 추가하고 atomic read 범위를 계약으로 고정한다.
- 전체 결과가 10k evidence profile을 넘으면 node를 조용히 버리지 않는다. explicit incomplete state를 유지하고 measured level-of-detail 또는 추가 page ingestion 설계를 완료하기 전 전체 완료로 표시하지 않는다.

적용 규칙: `GV-TDD`, `GV-BOUNDARY`, `GV-IO`, `GV-LOG`, `GV-STATE`, `GV-COMPLETENESS`, `GV-FRESHNESS`, `GV-PERF`, `GV-PRIVACY`.

### Phase 3. Sigma Interaction and Stable Navigation

목표와 범위:

- Obsidian식 hover 연결 강조, single activation, context request, background clear, keyboard pan/zoom을 공통 renderer path에 연결한다.
- node drag와 click을 오작동 없이 구분한다.

변경할 경계:

- `sigma_topology_renderer_adapter.ts`
- `topology_visual_orchestrator.ts`
- `react_topology_visual_host.ts`
- node context action presenter
- semantic navigation adapter

먼저 실패할 테스트:

- Sigma enter/leave node event가 `NodeHovered/NodeHoverCleared`로 변환된다.
- hover node와 incident edge만 primary/neighbor이고 unrelated node는 muted다.
- hover clear 후 기존 selected/center emphasis가 복구된다.
- 이동량이 threshold 미만인 release는 activation을 한 번 발생시킨다.
- threshold를 넘은 drag는 activation을 발생시키지 않고 position을 pin한다.
- right-click 또는 `Shift+F10`이 safe node context request를 만든다.
- background click과 `Escape`가 transient emphasis/context menu를 닫는다.
- wheel은 Sigma 기본 zoom을 유지하고 `+`/`-`가 bounded zoom step을 적용한다.
- arrow와 `Shift+arrow`가 서로 다른 bounded pan delta를 적용한다.
- selection, hover, context open은 layout request를 만들지 않는다.
- route dispose 뒤 hover/camera/layout callback을 무시한다.

최소 구현:

- renderer event bridge와 pure interaction controller를 연결한다.
- document는 single click/Enter로 열고 attachment는 preview/open action으로 연결한다.
- unresolved/external node는 capability가 있는 경우에만 context action을 제공한다.
- context menu는 실제 callback이 없는 action을 렌더링하지 않는다.

검증:

```text
node --experimental-strip-types --test \
  apps/desktop/tests/sigma_topology_renderer_adapter_tests.ts \
  apps/desktop/tests/topology_visual_orchestrator_tests.ts \
  apps/desktop/tests/react_topology_visual_host_accessibility_tests.ts
node scripts/build_desktop_assets.mjs
```

관찰 가능한 완료 조건:

- Global과 Local에서 같은 pointer/keyboard 입력이 같은 viewer command를 만든다.
- hover/focus 중 node position과 camera가 변하지 않는다.
- drag 후 node는 drop position에 남고 accidental open이 없다.
- single click/Enter activation이 double-click 의존을 제거한다.

고유 위험과 중단 조건:

- Sigma의 camera drag와 node drag event가 충돌하면 pointer capture owner를 renderer adapter에서 하나로 통합하기 전 UI 연결을 진행하지 않는다.

적용 규칙: `GV-TDD`, `GV-BOUNDARY`, `GV-STATE`, `GV-STABILITY`, `GV-UX-PARITY`, `GV-ACCESS`, `GV-PERF`.

### Phase 4. Versioned Graph Preference and Settings Panel

목표와 범위:

- Filters, Groups, Display, Forces와 기본값 복원을 하나의 공통 settings panel로 제공한다.
- global/local preference를 분리해 안전하게 저장하고 기존 schema를 migration한다.

변경할 경계:

- `desktop_graph_preference.ts`와 controller/transport
- local native preference adapter
- `react_graph_settings_panel.ts`
- composition root의 명시적 preference injection

먼저 실패할 테스트:

- 이전 schema가 새 default 의미를 보존하며 migration된다.
- corrupt, NaN, out-of-range slider, duplicate group priority, unsafe color가 전체 default로 fail closed 된다.
- global camera 변경이 local camera를 덮어쓰지 않는다.
- settings open/close가 camera, layout와 graph stage geometry를 바꾸지 않는다.
- appearance setting은 renderer update만 만들고 layout request를 만들지 않는다.
- force setting은 debounced/coalesced된 최신 layout generation 하나만 만든다.
- 기본값 복원은 현재 mode만 default로 되돌리고 다른 mode preference를 변경하지 않는다.
- preference save failure가 session setting을 되돌리거나 environment를 변경하지 않는다.
- settings panel의 모든 control이 label, current value, keyboard operation을 가진다.

최소 구현:

- versioned DTO, parser, migration, fake persistence port, common panel을 추가한다.
- panel section은 Filters, Groups, Display, Forces 순서를 유지한다.
- Global/Local에 같은 panel component를 연결하되 Local depth만 mode-specific slot으로 추가한다.

검증:

```text
node --experimental-strip-types --test \
  apps/desktop/tests/desktop_graph_preference*.ts \
  apps/desktop/tests/react_graph_settings_panel_tests.ts \
  apps/desktop/tests/tauri_graph_preference_transport_tests.ts
```

관찰 가능한 완료 조건:

- 앱 재시작 후 Global과 Local 설정이 각각 복원된다.
- 설정 panel이 graph를 밀어내거나 node를 재배치하지 않는다.
- 기본값 복원 결과가 deterministic하다.
- 새 environment/config file이 없다.

고유 위험과 중단 조건:

- 기존 native preference record가 부분 migration을 지원하지 않으면 schema 전체를 atomic replacement하고 old record를 손상시키지 않는 migration test를 먼저 추가한다.

적용 규칙: `GV-TDD`, `GV-CONFIG`, `GV-IO`, `GV-LOG`, `GV-STATE`, `GV-STABILITY`, `GV-ACCESS`.

### Phase 5. Complete Graph Filter, Tag, Orphan and Group Data

목표와 범위:

- Obsidian과 같은 필터 의미를 실제 current workspace graph query에 연결한다.
- tag, orphan, unresolved, attachment, existing-only와 group matching을 fixture가 아닌 authoritative projection에서 제공한다.

변경할 경계:

- Rust graph query usecase input/output
- graph projection/index port와 local adapter
- Tauri global/local graph transport DTO
- desktop graph controller
- graph display presenter, filter/group pure policy

먼저 실패할 테스트:

- global graph는 `showOrphans=true`일 때 link가 없는 current document를 node로 포함한다.
- `showOrphans=false`일 때 isolated node만 제외하고 connected edge를 보존한다.
- `existingDocumentsOnly=true`가 unresolved node를 제외하되 existing document를 삭제하지 않는다.
- tag filter와 tag node toggle이 current metadata에서 동작한다.
- attachment toggle이 association edge와 attachment node를 함께 포함/제외한다.
- deleted document와 old title/version은 query 결과에 나타나지 않는다.
- group query는 safe title/tag/group breadcrumb만 사용하고 body, path, internal identity를 검색하지 않는다.
- first matching enabled group priority가 deterministic color token을 반환한다.
- candidate/filtered count와 opaque composite pagination cursor가 필터 변경 시 정확히 reset된다.
- query가 정상 index fixture에서 p95 300ms 이내다.

최소 구현:

- missing metadata를 usecase DTO에 명시적으로 추가한다.
- current projection이 제공하지 않는 tag/createdAt/orphan 값을 UI에서 추정하지 않는다.
- search expression은 기존 검증된 search parser/contract를 재사용한다. 같은 문법을 별도 ad-hoc parser로 다시 만들지 않는다.
- group matching은 pure policy로 구현하고 external I/O를 호출하지 않는다.

검증:

```text
cargo test -p cabinet-usecases --test global_graph_tests --locked --offline
cargo test -p cabinet-usecases --test local_knowledge_graph_tests --locked --offline
cargo test -p cabinet-adapters --test durable_global_graph_listing_tests --locked --offline
node --experimental-strip-types --test \
  apps/desktop/tests/desktop_graph_controller_tests.ts \
  apps/desktop/tests/tauri_global_graph_transport_tests.ts \
  apps/desktop/tests/topology_visual_filter_tests.ts \
  apps/desktop/tests/topology_group_policy_tests.ts
```

관찰 가능한 완료 조건:

- 전역 지도에서 연결이 없는 문서가 설정에 따라 나타난다.
- tag/attachment/unresolved/existing-only filter 결과가 native query와 UI에서 일치한다.
- group color가 reload와 pagination 뒤에도 같은 node에 적용된다.
- 내부 ID와 path가 filter/group UI에 보이지 않는다.

고유 위험과 중단 조건:

- current document metadata에 tag 또는 created time authority가 없으면 UI 추정값을 만들지 말고 application query 계약을 먼저 추가한다.
- global completeness가 pagination으로만 보장되면 group count를 전체 count처럼 표시하지 않는다.

적용 규칙: `GV-TDD`, `GV-BOUNDARY`, `GV-IO`, `GV-LOG`, `GV-PERF`, `GV-PRIVACY`, `GV-DATA`.

### Phase 6. Display and Force Semantics

목표와 범위:

- 방향 화살표, label fade, node scale, link thickness와 네 가지 force setting을 공통 renderer/layout에 적용한다.
- 설정 변경 중 안정적인 위치와 bounded resource 사용을 보장한다.

변경할 경계:

- topology appearance model/mapper
- Sigma reducer/settings adapter
- ForceAtlas2 layout request/factory
- topology layout controller와 coalescer
- time-lapse controller의 기반 metadata

먼저 실패할 테스트:

- arrow off/on이 edge direction rendering만 바꾸고 edge topology를 바꾸지 않는다.
- text fade threshold가 zoom에 따른 label visibility를 결정한다.
- node scale과 link thickness가 bounded renderer attribute로 매핑된다.
- center/repel/link/distance slider가 각각 올바른 ForceAtlas2 setting으로 변환된다.
- appearance 변경은 layout worker를 재시작하지 않는다.
- rapid force slider 입력은 마지막 값 하나로 coalesce된다.
- topology 변경은 기존 node position을 initial position으로 전달하고 새 node만 seed position을 받는다.
- stale force generation과 disposed worker는 결과를 적용하지 않는다.
- reset은 pin과 custom force를 해제하고 default final position으로 수렴한다.
- reduced-motion에서는 animated transition을 사용하지 않는다.

최소 구현:

- vendor-independent bounded appearance/force DTO를 추가한다.
- Sigma와 ForceAtlas2 adapter가 DTO를 vendor setting으로 변환한다.
- hard-coded gravity/slowDown/label threshold/size 값을 adapter default mapper에서 제거한다.

검증:

```text
node --experimental-strip-types --test \
  apps/desktop/tests/sigma_topology_renderer_adapter_tests.ts \
  apps/desktop/tests/forceatlas2_topology_layout_adapter_tests.ts \
  apps/desktop/tests/topology_visual_orchestrator_tests.ts \
  apps/desktop/tests/topology_resize_coalescer_tests.ts
```

관찰 가능한 완료 조건:

- 각 slider가 즉시 설명 가능한 한 가지 시각/물리 효과를 만든다.
- display control은 위치를 바꾸지 않는다.
- force 변경은 progressive loading 상태를 표시하며 stale jump를 만들지 않는다.
- worker/timer/listener가 route 전환 후 0개로 정리된다.

고유 위험과 중단 조건:

- ForceAtlas2 worker API가 목표 force를 직접 지원하지 않으면 의미가 다른 setting에 억지로 매핑하지 않는다. adapter capability를 명시하고 대체 가능한 layout port 구현을 먼저 검토한다.

적용 규칙: `GV-TDD`, `GV-BOUNDARY`, `GV-STATE`, `GV-STABILITY`, `GV-PERF`, `GV-ACCESS`.

### Phase 7. Global and Local Obsidian-Parity Surfaces

목표와 범위:

- 전역 지식 지도와 문서 로컬 지도를 같은 viewer component와 settings semantics로 완성한다.
- local depth와 center 변경을 active document lifecycle에 연결한다.

변경할 경계:

- `react_exploration_surfaces.ts`
- `react_document_authoring_workbench.ts`
- shared `ReactTopologyViewer`
- desktop composition root의 global/local query와 preference wiring
- node detail/context action presenter

먼저 실패할 테스트:

- Global은 center 없이 모든 current document와 설정상 포함 node를 표시한다.
- Local은 active document를 center로 유지하고 depth 변경 시 정확한 query를 보낸다.
- Local depth control은 settings panel 최상단에만 있고 Global에는 나타나지 않는다.
- Global과 Local의 filter/group/display/forces label과 effect가 동일하다.
- hover/focus/click/Enter/context/drag/pan/zoom action contract가 두 surface에서 동일하다.
- Local에서 다른 document node를 열면 active document와 center가 함께 전환된다.
- document create/save/title change/delete projection event가 열린 Global/Local graph를 자동 refresh한다.
- settings panel open, node selection, route switch, resize가 layout jump를 만들지 않는다.
- local inspector scroll과 graph stage size가 좁은 viewport에서도 깨지지 않는다.
- Failed/Stale/Repairing 상태는 dead button이나 원문 error를 노출하지 않는다.

최소 구현:

- 두 surface의 toolbar/filter/detail 중복을 공통 viewer slot으로 교체한다.
- node context menu는 `문서 열기`, `이 문서 중심으로 보기`, `연결 정보 보기`, attachment preview 등 실제 callback이 있는 action만 렌더링한다.
- Local center가 바뀌면 stale generation을 무시하고 최신 center result만 표시한다.

검증:

```text
node --experimental-strip-types --test \
  apps/desktop/tests/desktop_react_exploration_surfaces_tests.ts \
  apps/desktop/tests/desktop_react_authoring_workbench_tests.ts \
  apps/desktop/tests/desktop_graph_controller_tests.ts \
  apps/desktop/tests/all_route_shared_shell_tests.ts
node scripts/build_desktop_assets.mjs
```

관찰 가능한 완료 조건:

- 사용자는 Global과 Local에서 control을 다시 배우지 않아도 된다.
- Global은 전체 graph, Local은 active document neighborhood라는 차이만 유지한다.
- Local depth 변경, center 변경, document mutation이 수동 재구축 없이 반영된다.
- node 선택과 resize가 위치를 갑자기 바꾸지 않는다.

고유 위험과 중단 조건:

- document inspector의 최소 width에서 settings panel이 접근 불가능하면 chip toolbar를 다시 추가하지 말고 full-stage overlay/popup geometry를 먼저 수정한다.

적용 규칙: `GV-TDD`, `GV-TIDY`, `GV-UX-PARITY`, `GV-STABILITY`, `GV-ACCESS`, `GV-PRIVACY`, `GV-DATA`.

### Phase 8. Home Summary and All-Viewer Consistency

목표와 범위:

- Home의 별도 고정 좌표 graph를 shared Summary mode로 교체한다.
- Canvas가 공통 node interaction subset을 지키고 차후 새 viewer가 공통 계약 없이 등록되지 못하도록 generic gate를 추가한다.

변경할 경계:

- `react_workspace_home.ts`
- shared topology viewer summary adapter
- Canvas node interaction bridge
- unified UI action catalog와 requirement evidence
- all-viewer contract tests

먼저 실패할 테스트:

- Home summary는 authoritative global graph의 deterministic bounded subset만 사용한다.
- Home summary는 shared renderer/model/presenter를 사용하고 `compactMapPositions`를 사용하지 않는다.
- Home hover/focus/click/Enter label과 activation이 Global/Local과 동일하다.
- Home summary는 settings panel, group editor, force slider를 렌더링하지 않는다.
- `전체 화면`은 Graph route를 열고 현재 Home camera를 global preference에 덮어쓰지 않는다.
- Canvas node interaction은 common context/accessibility policy와 mode-specific selection/activation capability를 사용한다.
- Canvas drag는 durable canvas geometry command를 사용하고 topology pin/force command를 사용하지 않는다.
- generic viewer fixture가 capability/action/ID exposure contract를 빠뜨리면 gate가 실패한다. 이번 phase에서 차후 제품 viewer 자체는 구현하지 않는다.

최소 구현:

- Home custom SVG/button renderer를 Summary mode로 교체한다.
- compact subset selection은 pure deterministic policy로 유지하되 visual rendering은 공통 host를 사용한다.
- Canvas는 공통 interaction decision을 adapter command로 번역하고 existing revision guard를 유지한다.

구현 증거:

- Home summary의 pure bounded selector, 공통 presenter/model/host 조립과 document-only activation을 구현했다.
- Summary/Canvas capability는 camera/layout control을 금지하며 공통 host가 해당 control과 keyboard camera command를 노출하지 않는다.
- Home `전체 화면`은 기존 Graph route callback을 유지하고 summary camera를 저장하지 않는다.
- Canvas single click과 Enter/Space selection, document/attachment의 명시적 open은 공통 `NodeViewerInteractionPolicy`의 Canvas capability를 통과한다. drag/resize는 기존 durable geometry callback에 남아 topology pin/layout과 분리된다.
- Global, Local, Home Summary, Canvas는 중앙 viewer registry에 mode와 `shared_topology_host|authored_geometry` strategy를 등록하며 모드와 layout strategy가 모순되면 gate가 실패한다.
- Canvas hover/focus는 source/target marker로 연결 카드와 edge만 강조하고 비연결 항목을 약화한다. 우클릭과 `Shift+F10`은 공통 context decision을 거쳐 선택과 available document/attachment 열기만 제공하며 geometry/revision을 변경하지 않는다.

검증:

```text
node --experimental-strip-types --test \
  apps/desktop/tests/desktop_react_workspace_home_tests.ts \
  apps/desktop/tests/*canvas*interaction*.ts \
  apps/desktop/tests/*topology*.ts \
  apps/desktop/tests/seven_route_exposure_gate_tests.ts
```

관찰 가능한 완료 조건:

- Home, Global, Local에서 같은 node가 같은 label, kind color, hover/focus, activation 의미를 가진다.
- Home summary에 hard-coded position renderer가 남지 않는다.
- Canvas geometry는 손상되지 않으면서 공통 접근/activation 규칙을 따른다.
- 새 topology viewer가 공통 contract 없이 추가될 수 없다.

고유 위험과 중단 조건:

- Sigma summary mount가 Home startup budget을 초과하면 별도 renderer를 유지하지 말고 lazy shared host와 static pre-layout snapshot adapter를 측정한 뒤 선택한다.

적용 규칙: `GV-TDD`, `GV-BOUNDARY`, `GV-UX-PARITY`, `GV-ACCESS`, `GV-PERF`, `GV-PRIVACY`.

### Phase 9. Time-Lapse, Performance, Packaged Verification and Documentation

목표와 범위:

- creation-time animation을 완성하고 대규모 graph, resize, route lifecycle, packaged macOS 경험을 release evidence로 검증한다.
- 주요 문서를 실제 구현 상태로 갱신한다.

변경할 경계:

- time-lapse pure controller와 renderer visibility adapter
- topology benchmark/evidence collector
- packaged UI smoke
- `PROJECT.md`, `README.md`, `ROADMAP.md`, `AGENTS.md`, requirement evidence catalog

먼저 실패할 테스트:

- timeline은 `Idle -> Playing -> Paused -> Completed`와 Cancelled/Disposed 전이를 따른다.
- node/edge는 created-time order와 deterministic tie-breaker로 나타난다.
- pause/resume가 같은 cursor에서 계속되고 reset이 전체 graph를 복원한다.
- timeline은 document data, relation, preference를 수정하지 않는다.
- 1k/5k/10k query/layout/hover/pan/settings benchmark evidence가 complete하지 않으면 release gate가 실패한다.
- repeated Graph/Document/Home route 전환 뒤 worker/timer/listener/resource count가 0으로 돌아온다.
- resize 중 camera/position이 유지되고 UI가 freeze되지 않는다.
- visible/accessibility/log evidence에 ID, path, title 원문 dump가 없다.

최소 구현:

- authoritative `createdAt` metadata가 Phase 5에서 검증된 경우에만 timeline을 연결한다.
- benchmark와 packaged smoke가 실패하면 문서 완료 상태를 갱신하지 않는다.
- scale report validator는 lifecycle 필드 누락과 0이 아닌 종료 잔존 수를 stable finding ID로 fail-closed 처리한다. 실제 collector는 profile별 동일 lifecycle 측정을 생성해야 하며 fixture 값으로 대체하지 않는다.
- scale report validator는 query p95 300ms, initial layout p95 3,000ms, hover/pan/settings p95와 resize max task 50ms, 최소 20개 heap sample, peak heap delta 128MiB, dispose 후 retained heap delta 32MiB를 고정 예산으로 검증한다. report가 자체 budget을 선언해 통과 조건을 완화하는 방식은 허용하지 않는다.
- scale report는 `runtime=packaged_macos_webview`, `collectionMode=measured`, current source fingerprint와 current app artifact fingerprint가 모두 일치해야 한다. Node/in-process preflight 결과는 회귀 탐지에 사용할 수 있지만 Phase 9 release gate를 충족하지 않는다.

검증:

```text
node scripts/build_desktop_assets.mjs
node --experimental-strip-types --test apps/desktop/tests/*.ts
cargo test --workspace --locked --offline
scripts/run_desktop_app.sh
```

수동 macOS 검증:

1. Home summary hover/focus/click과 전체 화면 이동을 확인한다.
2. Global에서 wheel/trackpad zoom, background pan, arrow/Shift+arrow pan을 확인한다.
3. node hover 연결 강조와 single click 문서 열기를 확인한다.
4. node drag가 accidental open 없이 고정되는지 확인한다.
5. context menu가 viewport 밖으로 잘리지 않고 실제 action만 제공하는지 확인한다.
6. Filters, Groups, Display, Forces를 변경하고 즉시 반영되는지 확인한다.
7. 기본값 복원 후 graph가 안정적으로 수렴하는지 확인한다.
8. Local에서 depth와 center document 변경을 확인한다.
9. window resize와 route 반복 전환에서 freeze, blank stage, position jump가 없는지 확인한다.
10. 앱 재시작 후 global/local preference가 각각 복원되는지 확인한다.

관찰 가능한 완료 조건:

- time-lapse와 모든 Obsidian parity control이 current data에서 동작한다.
- 자동·수동 gate가 모두 현재 source state에서 통과한다.
- 문서가 구현 범위, macOS 인증 범위와 deferred platform을 정확히 설명한다.
- 개발 앱 실행에 필요한 스크립트 외 테스트 전용 임시 script를 추가하지 않는다.

고유 위험과 중단 조건:

- actual macOS Tauri WebView를 검증하지 못하면 packaged UX 완료를 표시하지 않는다.
- 10k graph가 interaction budget을 충족하지 못하면 UI spinner로 숨기지 말고 level-of-detail, label culling, pagination/viewport projection을 먼저 설계한다.

적용 규칙: `GV-TDD`, `GV-LOG`, `GV-STATE`, `GV-STABILITY`, `GV-ACCESS`, `GV-PERF`, `GV-PRIVACY`, `GV-SCOPE`.

## 6. Risks and Decisions

### 6.1 Obsidian parity의 의미

- 결정: interaction semantics와 설정 의미를 동일하게 구현하고 Cabinet 디자인 token을 사용한다.
- 이유: pixel clone은 Cabinet의 shell/접근성 규칙과 충돌하지만 입력과 결과가 다르면 사용자가 Obsidian 경험을 재사용할 수 없다.
- 완료 판단: hover, activation, context, navigation, settings effect를 behavior test와 manual matrix로 비교한다.

### 6.2 Global과 Local의 설정 공유

- 결정: setting type과 control 의미는 공유하되 값과 camera는 global/local namespace로 분리 저장한다.
- 이유: 작은 Local graph에 적합한 force/depth가 큰 Global graph에 그대로 적용되면 사용자 경험이 깨진다.
- 영향: 동일한 조작을 제공하면서 mode 전환으로 설정이 서로 덮어쓰이지 않는다.

### 6.3 Home summary

- 결정: Home은 공통 Summary mode를 사용하되 settings editor를 제공하지 않는다.
- 이유: Home card에 전체 settings를 넣으면 중복되고 좁은 화면을 망치지만 별도 renderer를 유지하면 interaction 규칙이 다시 갈라진다.
- 영향: 같은 renderer/presenter/interaction을 쓰고 상세 설정은 `전체 화면`에서 수행한다.

### 6.4 Canvas

- 결정: Canvas는 Graph force/layout 규칙에서 제외하고 common node interaction subset만 적용한다.
- 이유: Canvas 위치는 사용자 데이터이며 force layout으로 바꾸면 데이터 손상이다.
- 영향: hover/focus/context/accessibility 의미는 공유하지만 Canvas single click은 selection으로 남고 explicit activation만 node를 연다.

### 6.5 Node click과 drag

- 결정: single click/Enter를 activation으로 사용하고 drag threshold를 넘은 gesture는 activation을 취소한다.
- 이유: Obsidian Graph의 click-open 경험과 현재 drag 기능을 동시에 보존해야 한다.
- 영향: detail presentation은 hover/focus/context로 유지하며 double click 의존을 제거한다.

### 6.6 Position persistence

- 결정: session 안에서는 안정 position과 pin을 보존하지만 Graph node position을 document/domain 데이터로 저장하지 않는다.
- 이유: Graph layout은 presentation preference이며 문서 관계의 canonical data가 아니다.
- 영향: route session과 appearance 변경 중 jump를 막되 backup/document version에 임의 geometry를 섞지 않는다.

### 6.7 Tag, orphan, timeline metadata

- 결정: authoritative current projection metadata가 있을 때만 표시한다.
- 이유: UI 추정값은 잘못된 graph와 stale title을 만든다.
- 영향: 필요한 metadata가 없으면 Phase 5 usecase/port를 먼저 확장하고 feature를 가짜로 완료하지 않는다.

### 6.8 Large graph

- 결정: bounded page query는 유지하되 10k profile을 전체 workspace의 의미적 상한으로 사용하지 않는다. renderer safety bound를 넘으면 explicit incomplete state를 반환하고 level-of-detail 또는 추가 page ingestion을 측정해 확장한다.
- 이유: 모든 label과 edge를 무조건 한 frame에 그리는 것은 p95 300ms와 안정성을 해친다.
- 영향: query는 전체 current document를 누락 없이 순회하고 renderer는 measured bound를 따른다. safety bound 도달 상태를 완료 또는 전체 count로 표시하지 않는다.

### 6.9 Preference와 configuration

- 결정: Graph preference는 사용자 application data이며 environment configuration과 분리한다.
- 이유: AGENTS.md의 runtime environment 변경 금지를 지키면서 사용자가 settings를 바꿀 수 있어야 한다.
- 영향: environment는 bootstrap에서 재조회하지 않고 preference port는 명시적으로 주입한다.

### 6.10 전역 Graph 완전성과 safety bound

- 결정: current document와 projection catalog는 독립 cursor로 순회하고 같은 revision에서 둘 다 exhausted된 경우에만 complete로 판정한다.
- 이유: 현재 하나의 cursor를 두 catalog에 전달하는 방식과 page count 합산은 누락, 중복과 잘못된 전체 수를 만들 수 있다.
- 영향: 10k session bound는 검증 profile이자 safety stop이지 제품의 전체 문서 의미가 아니다. bound 도달 시 explicit incomplete state를 제공하고 전체 결과라고 표시하지 않는다.

### 6.11 기준 문서의 오래된 활성 계획 설명

- 결정: `PROJECT.md`, `README.md`, `ROADMAP.md`의 Crepe/wikilink 활성 계획 설명은 이번 계획의 완료 근거로 사용하지 않는다.
- 이유: 해당 계획과 task는 `.tasks/phase006`으로 이동했고 현재 활성 목표는 unified Graph/node viewer다.
- 영향: Phase 9 검증이 완료되면 실제 구현 결과, test count, 수동 검증 상태와 함께 세 문서를 갱신한다. 구현 전 문구만 선행 변경해 완료처럼 보이게 하지 않는다.

## 7. Definition of Done

다음 항목은 실제 검증 전까지 `[ ]`로 유지한다.

- [x] Global, Local, Home Summary가 같은 topology viewer contract를 사용한다.
- [x] Canvas가 common context/accessibility subset과 mode-specific click selection을 사용하고 durable geometry를 보존한다.
- [x] hover와 keyboard focus가 연결 node/edge를 강조하고 unrelated graph를 약화한다.
- [x] hover/focus/selection 때문에 node position이나 camera가 바뀌지 않는다.
- [x] navigable node single click과 `Enter`가 정확한 문서/첨부를 연다.
- [x] node drag는 accidental activation 없이 drop position에 pin된다.
- [x] right-click과 `Shift+F10` context menu가 실제 지원 action만 제공한다.
- [x] wheel/trackpad, `+`/`-`, arrow, `Shift+arrow`, background drag가 일관되게 동작한다.
- [x] Global은 모든 current document를 대상으로 하고 설정에 따라 orphan document를 포함한다.
- [x] Global pagination은 document/projection 독립 cursor와 같은 source revision을 사용하며 두 catalog가 exhausted되기 전에 complete를 반환하지 않는다.
- [x] Global pagination은 검증된 workspace snapshot token을 사용하고 snapshot authority가 adapter port 뒤에 존재한다.
- [x] page merge는 node/edge/count를 stable identity로 deduplicate하고 safety bound 도달을 explicit incomplete state로 표시한다.
- [x] Local은 active document center와 검증된 depth를 사용한다.
- [x] Filters가 tag, attachment, existing-only/unresolved, orphan, external 의미를 정확히 적용한다.
- [x] Groups가 safe query와 deterministic priority/color로 동작한다.
- [x] Display의 arrows, label fade, node scale, link thickness가 layout 변경 없이 적용된다.
- [x] Forces의 center, repel, link, distance가 bounded layout setting으로 적용된다.
- [x] 기본값 복원이 현재 mode의 filter/group/display/force/pin을 deterministic default로 복원한다.
- [x] settings panel open/close, resize, selection, appearance 변경이 position jump를 만들지 않는다.
- [x] topology mutation은 기존 position을 seed로 사용하고 새 node 때문에 전체 graph가 갑자기 재배치되지 않는다.
- [x] 문서 생성·저장·제목 변경·삭제와 link/asset projection 변경이 durable completion 뒤 Global, Local, Home Summary를 자동 갱신한다.
- [x] graph refresh 실패와 revision change는 마지막 verified graph를 보존하고 stale generation을 폐기한다.
- [x] provisional/stale/disposed layout 결과가 사용자에게 노출되지 않는다.
- [x] time-lapse가 authoritative creation order로 동작하고 document data를 수정하지 않는다.
- [x] global/local preference가 독립적으로 저장·migration·복원된다.
- [x] corrupt preference와 save failure가 safe state와 stable error로 처리된다.
- [x] 모든 graph UI와 accessibility tree에 internal ID, file name, path, cursor가 노출되지 않는다.
- [x] Product/Field Debug/Development Log가 정책대로 분리되고 문서 내용과 식별 원문을 기록하지 않는다.
- [x] Graph query가 정상 index release fixture에서 p95 300ms 목표를 충족한다.
- [x] 1k/5k/10k query, layout, interaction, resize long-task, memory, disposal evidence가 현재 source fingerprint에서 통과한다.
- [x] Home/Global/Local/Canvas와 route transition regression test가 통과한다.
- [x] desktop 전체 Node test, 관련 Rust test, asset build가 통과한다.
- [x] 실제 macOS Tauri 앱에서 pointer, keyboard, settings, resize, reload를 수동 검증한다.
- [x] `PROJECT.md`, `README.md`, `ROADMAP.md`, `AGENTS.md`, requirement evidence가 실제 구현 상태와 일치한다.

## 8. Completion

1. 실제 release `.app`에서 hover, zoom/pan, keyboard, node open, drag pin, custom context menu, Global/Local 설정, resize/route 왕복과 재시작 preference 복원을 검증했다.
2. task071은 WebView 기본 context menu 노출을 차단했고 task072는 초기 Graph query가 복원된 preference를 덮어쓰는 경쟁을 제거했다.
3. current source `50773918e276b122876e988a26f8cca0325bc7869f3189df30997cb428d69150`와 app `0e9e90ea00a45559a7a2bcb73203688ff6605bd66c612b38081ea098001b02f0`에서 desktop 925/925, Rust 전체, asset/release build, packaged initial/restart/scale gate가 통과했다.
4. 이 계획의 Definition of Done은 모두 충족됐다. 새 제품 목표는 이 계획을 phase archive로 보존한 뒤 별도 활성 계획으로 정의한다.
