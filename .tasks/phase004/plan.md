# Sponzey Cabinet Phase Plan: Penpot 20260721 UI Fidelity Implementation

작성일: 2026-07-21  
계획 기준: `PROJECT.md`, `AGENTS.md`, Penpot page `20260721`  
Penpot page id: `0b53b828-083e-80f9-8008-5bea9a88ee0b`  
현재 제품 범위: macOS 개인용 로컬 데스크톱 앱

## 1. Project Goal

이번 개발 목표는 Penpot `20260721` 페이지에 정의된 Sponzey Cabinet의 최종 UI 방향을 현재 macOS 개인용 로컬 데스크톱 앱에 그대로 적용하는 것이다. 이 계획의 완료 상태는 "대략 비슷한 화면"이 아니라, Penpot `20260721`의 공통 셸, 메뉴 구조, 문구, 위치, 간격, 상태 피드백, 상호작용 규칙, 접근성 규칙, 내부 정보 비노출 규칙을 실제 앱에서 사용자가 확인할 수 있는 상태를 의미한다.

현재 최종 제품 목표는 개인 사용자가 개인 PC에 설치해 사용하는 로컬 우선 지식 관리 앱이다. SaaS, 서버 호스팅, 멀티 사용자, 조직/RBAC UI, SSO, 과금, 관리자 콘솔, 실시간 협업은 사용자의 명시적 요구 전까지 구현하지 않는다.

이번 phase의 핵심 산출물은 다음과 같다.

- Penpot `20260721`의 9개 보드를 구현 기준으로 삼는 디자인 적용 계약
- Home, Document, Global Search, Knowledge Map, Canvas, Attachments, Backup and Restore 화면의 일관된 React UI
- 공통 workspace shell의 메뉴, 좌측 최근 문서, 상단 검색, 저장 상태, 우측 inspector 패턴 정착
- Search 메뉴 제거와 상단 global search 단일 진입점 정착
- 내부 document id, version id, asset id, snapshot path, `.md` 파일명, Git 용어 비노출
- 문서 첫 줄 제목 규칙의 UI 전체 반영
- Graph, Canvas, Attachments, Backup 화면의 기능 연결 상태와 empty/error/loading 상태 정렬
- Penpot screenshot 대비 visual regression gate와 route별 UI contract test

## 2. Current Plan Assessment

현재 활성 `.tasks/plan.md`는 Penpot `20260721` 디자인 적용을 목표로 새로 작성된 상태다. `.tasks/phase001`, `.tasks/phase002`, `.tasks/phase003`, `phase_mvp` archive와 `.tasks/readme.md`는 참고 자료일 뿐 현재 source fingerprint의 완료 증거가 아니다. 이번 재검토는 활성 plan을 유지하되, 실제 개발자가 바로 태스크로 분해하고 구현할 수 있도록 선후관계, 검증 기준, 금지 변형 규칙, 상태머신, 설정/로그 정책을 더 명확히 고정한다.

현재 코드베이스에서 확인된 UI 기준선은 다음과 같다.

- `apps/desktop/src/react_workspace_shell.ts`가 공통 shell을 생성한다.
- `apps/desktop/src/react_workspace_home.ts`가 Home UI를 생성한다.
- `apps/desktop/src/react_document_authoring_workbench.ts`가 문서 편집, preview, inspector, history, local graph 일부를 생성한다.
- `apps/desktop/src/react_exploration_surfaces.ts`가 Knowledge Map, Canvas, Attachments 화면을 생성한다.
- `apps/desktop/src/react_backup_recovery.ts`가 Backup and Restore 화면을 생성한다.
- `apps/desktop/public/styles.css`에 기존 Penpot `20260713` 기반 스타일이 남아 있다.
- `react_workspace_shell.ts`의 root attribute에는 `data-design-reference="penpot-20260713"`가 남아 있어 `20260721` 적용 이후 변경되어야 한다.
- 현재 route 목록에는 `Search`가 포함되어 있으며, Penpot `20260721` 기준으로 Search는 sidebar 메뉴가 아니라 상단 global search overlay로만 진입해야 한다.
- current UI는 이미 일부 기능이 구현되어 있지만 Penpot `20260721`의 위치, 언어, 상호작용, inspector 일관성을 완전히 보장하지 않는다.

이번 계획이 보강해야 할 부족한 부분은 다음과 같다.

- Penpot 보드별 구현 대상 파일과 테스트 대상이 명시되어 있지 않다.
- 디자인을 임의 변형하지 않는 금지 규칙이 개발 계획에 명확히 없다.
- visual QA가 "눈으로 확인" 수준이 아니라 export screenshot과 앱 screenshot 비교로 정의되어 있지 않다.
- 공통 shell과 각 route가 같은 디자인 토큰, typography, spacing, 상태 문구를 공유한다는 기준이 부족하다.
- 검색이 별도 메뉴인지 global search인지 혼재될 위험이 남아 있다.
- Graph, Canvas, Attachments, Backup의 우측 inspector 패턴과 toolbar 위치가 화면마다 다르게 구현될 위험이 남아 있다.
- 내부 ID, 파일명, path, Git 용어 비노출을 route별 검증으로 묶는 release gate가 필요하다.

이번 재검토에서 해결한 방향은 다음과 같다.

- Search는 sidebar route가 아니라 `Global Search Overlay`로 고정한다.
- Penpot `20260721`과 다른 route 구조, 메뉴 순서, 문구, toolbar 위치, inspector 위치는 review rejection 사유로 고정한다.
- Phase 1과 Phase 2를 모든 화면 구현의 선행 조건으로 둔다.
- Home과 Document를 먼저 구현해 shell, title, recent shortcut, global search의 공통 규칙을 검증한 뒤 Graph, Canvas, Attachments, Backup을 진행한다.
- Visual fidelity는 Penpot export screenshot과 app screenshot의 구조/문구/style/token 비교로 검증한다.
- Pixel rendering 차이는 허용할 수 있지만, layout hierarchy, action location, visible copy, token color, state feedback, internal exposure mismatch는 실패로 처리한다.
- 모든 phase는 실패 테스트, 최소 구현, 구조 정리, visual/accessibility/internal exposure 검증 순서로 진행한다.

## 3. Penpot 20260721 Source of Truth

Penpot `20260721` 페이지는 이번 phase의 유일한 시각 기준이다. 구현자는 아래 보드를 임의 해석하지 말고 그대로 따라야 한다.

1. `00 Design Direction / 20260721`
   - Board id: `0b53b828-083e-80f9-8008-5beb8e88f2b4`
   - 역할: 전체 디자인 원칙, 공통 작업공간 구조, palette, typography, interaction rule의 기준이다.
2. `01 Home / Unified Workspace`
   - Board id: `0b53b828-083e-80f9-8008-5beb8ff4f246`
   - 역할: Home route의 layout, 문구, 카드 구조, 최근 문서, 내 지식, 오늘의 상태 기준이다.
3. `02 Document / Focused Authoring`
   - Board id: `0b53b828-083e-80f9-8008-5beb91f114ee`
   - 역할: Document route, editor, toolbar, first-line title, document inspector, attachments/history tabs 기준이다.
4. `03 Global Search / One Entry Point`
   - Board id: `0b53b828-083e-80f9-8008-5bebe6dedbbe`
   - 역할: 상단 검색과 `Cmd+K`로만 진입하는 global search overlay 기준이다.
5. `04 Knowledge Map / Explore in Context`
   - Board id: `0b53b828-083e-80f9-8008-5bebe89ba91b`
   - 역할: Knowledge Map route, graph toolbar, graph stage, legend, selected document inspector 기준이다.
6. `05 Canvas / Stable Tooling`
   - Board id: `0b53b828-083e-80f9-8008-5bebec2ea5d1`
   - 역할: Canvas route, fixed toolbar, auto arrange feedback, node/card visual, zoom control 기준이다.
7. `06 Attachments / Library and Context`
   - Board id: `0b53b828-083e-80f9-8008-5bec61a6bc5d`
   - 역할: Attachment library route, file add action, search, filters, table/list, preview, linked document context 기준이다.
8. `07 Backup and Restore / Guided Safety`
   - Board id: `0b53b828-083e-80f9-8008-5bec65f6f145`
   - 역할: Backup and Restore route, safety status, backup history, restore preview, guided actions 기준이다.
9. `08 Interaction Specs / Shared States`
   - Board id: `0b53b828-083e-80f9-8008-5bec699e2314`
   - 역할: 공통 상태, navigation rule, state feedback, click target, responsive behavior, keyboard flow 기준이다.

## 4. Non-Negotiable Design Fidelity Rules

다음 규칙은 선택 사항이 아니다. 이 phase의 모든 구현, 테스트, 리뷰는 이 규칙을 기준으로 통과 또는 거절한다.

- Penpot `20260721`의 화면 구조, route 구성, 메뉴 순서, 주요 문구, 상태 문구, action label, toolbar 위치, inspector 위치를 임의로 바꾸지 않는다.
- 구현 중 디자인을 개선한다는 이유로 다른 색상, 다른 spacing scale, 다른 navigation 구조, 다른 카드 구조, 다른 검색 진입점을 만들지 않는다.
- Penpot `20260721`에 없는 sidebar Search 메뉴를 추가하지 않는다.
- Search는 상단 검색 입력과 `Cmd+K` overlay로만 진입한다.
- 좌측 sidebar의 최근 문서 영역은 route 이동으로 바뀌지 않는다.
- Document 메뉴는 마지막 작업 문서로 복귀한다. Search 결과 화면으로 이동하지 않는다.
- 문서 제목은 문서 첫 번째 물리적 줄에서 파생한다. 별도 제목 입력 UI를 만들지 않는다.
- 일반 UI에는 내부 document id, version id, asset id, snapshot path, `.md` 파일명, Git commit/branch/repository 용어를 표시하지 않는다.
- 문서, 첨부, Canvas, Graph의 선택 상세 정보는 우측 inspector 하나로 통합한다. 중첩 패널을 만들지 않는다.
- Canvas 자동 정렬 중에도 toolbar가 사라지거나 화면 밖으로 밀리면 실패로 처리한다.
- 모든 icon button은 최소 44x44px hit target, 접근성 이름, hover/focus 상태를 가진다.
- 구현자가 Penpot에서 값이 확인되지 않는 항목을 임의 생성해야 할 때는 `00 Design Direction / 20260721`의 token과 interaction rule만 사용한다.
- 코드의 data attribute, test fixture, presenter output에도 사용자가 보는 영역에는 내부 구현명을 노출하지 않는다.
- 개발자가 편의상 임시 문구를 넣으면 해당 task는 완료 처리하지 않는다.

## 5. Design Acceptance Matrix

각 화면은 아래 acceptance matrix를 통과해야 완료된다. 하나라도 실패하면 해당 phase를 완료로 표시하지 않는다.

| Penpot Board                            | 구현 Route 또는 Surface   | 필수 구현 파일                                                                                                     | 필수 테스트                                                                                       | 완료 판정                                                                                     |
| --------------------------------------- | --------------------- | ------------------------------------------------------------------------------------------------------------ | -------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------- |
| `00 Design Direction / 20260721`        | shared design system  | `apps/desktop/public/styles.css`, `react_workspace_shell.ts`, `ko_kr_catalog.ts`                             | shell contract, token contract, accessibility target test                                    | palette, typography, shell frame, state copy가 20260721과 일치한다.                             |
| `01 Home / Unified Workspace`           | Home                  | `react_workspace_home.ts`, `tauri_home_transport.ts`                                                         | home render, projection count, no fixture document, internal exposure audit                  | 없는 문서를 표시하지 않고 실제 projection과 최근 문서를 보여준다.                                                |
| `02 Document / Focused Authoring`       | Document              | `react_document_authoring_workbench.ts`, `react_document_attachment_panel.ts`, `document_inspector_state.ts` | authoring render, save flow, attachment flow, history/diff/restore render, title propagation | first-line title, editor, inspector, attachment, history가 같은 current document를 기준으로 동작한다. |
| `03 Global Search / One Entry Point`    | Global search overlay | `react_workspace_shell.ts`, `desktop_search_navigation.ts`, `desktop_search_result_window.ts`                | keyboard flow, overlay lifecycle, result opening, return context, p95 search budget          | sidebar Search 없이 상단 검색과 `Cmd+K`만으로 검색이 동작한다.                                             |
| `04 Knowledge Map / Explore in Context` | Knowledge Map         | `react_exploration_surfaces.ts`, `react_topology_visual_host.ts`, `graph_display_presenter.ts`               | graph projection, filter, selected inspector, no fixture nodes, p95 graph query budget       | 실제 link/backlink/attachment projection만 node와 edge로 표시한다.                                 |
| `05 Canvas / Stable Tooling`            | Canvas                | `react_exploration_surfaces.ts`, `desktop_canvas_controller.ts`, `canvas_viewport_projection.ts`             | toolbar persistence, auto arrange, mutation queue, reopen persistence                        | toolbar가 항상 보이고 document/asset/note/edge mutation이 저장된다.                                  |
| `06 Attachments / Library and Context`  | Attachments           | `react_exploration_surfaces.ts`, `desktop_asset_controller.ts`, `asset_display_presenter.ts`                 | import flow, preview, linked document, unlink safety, p95 asset query budget                 | 파일 추가, 검색, 미리보기, 연결/해제가 실제 asset lifecycle과 연결된다.                                         |
| `07 Backup and Restore / Guided Safety` | Backup and Restore    | `react_backup_recovery.ts`, `desktop_backup_recovery_controller.ts`, `backup_manifest_presenter.ts`          | backup create, manifest count, restore preview, restore apply, no path exposure              | 백업 생성과 복원 preview/apply가 안전하게 동작하고 path를 기본 노출하지 않는다.                                     |
| `08 Interaction Specs / Shared States`  | all routes            | shared shell, modal/focus, CSS, accessibility evidence                                                       | keyboard, responsive, 44px target, state copy, visual gate                                   | 모든 route가 같은 상태 언어, keyboard flow, responsive rule을 따른다.                                  |

Visual acceptance는 다음 세 단계로 판정한다.

1. Structural comparison:
   - sidebar, topbar, main content, toolbar, inspector의 존재와 순서가 Penpot board와 일치한다.
   - route별 주요 landmark와 action target이 board의 위치 관계를 유지한다.
2. Content comparison:
   - visible Korean copy, menu label, action label, empty/error/loading copy가 Penpot board와 일치한다.
   - 내부 id, `.md` 파일명, snapshot path, Git 용어가 visible text와 accessible name에 없다.
3. Style comparison:
   - CSS token, dominant color, typography scale, spacing class, target size가 `00 Design Direction / 20260721`과 일치한다.
   - font rendering 차이로 인한 antialiasing mismatch만 허용한다.

## 6. Architecture Direction

UI 적용은 시각 변경처럼 보여도 아키텍처 규칙을 반드시 지킨다.

- React component는 표시와 사용자 event dispatch만 담당한다.
- route 상태, search overlay 상태, selected item state, inspector tab state는 controller 또는 UI model에서 명시적으로 계산한다.
- 도메인 규칙은 UI component에 넣지 않는다.
- 문서 제목 파생 규칙은 기존 domain/usecase 또는 presenter 계약을 사용한다. React에서 별도 title parsing을 재구현하지 않는다.
- Graph, Canvas, Attachment, Backup 데이터는 각 transport/controller를 통해 전달하고 component 내부에서 native command를 직접 호출하지 않는다.
- 외부 파일 접근, Tauri command, filesystem, backup path, asset import는 boundary adapter에서만 처리한다.
- UI에 필요한 표시 이름은 display presenter에서 만든다. component는 내부 id를 직접 문자열로 노출하지 않는다.
- route navigation은 `desktop_route_controller`, `desktop_document_menu_target`, `desktop_search_navigation`, `desktop_search_return_context`, `workspace_shell_contract` 계열의 계약을 통해 관리한다.
- 디자인 token은 CSS custom property 또는 shared style contract로 모아 route별 ad hoc color를 제거한다.
- visual evidence tool은 개발 도구다. production runtime이 Penpot API, screenshot baseline, visual comparison library를 import하면 안 된다.
- route별 component는 `create...Element` factory와 presenter output을 유지하되, board-specific styling을 component 내부 inline style로 흩뿌리지 않는다.
- UI가 요구하는 새 상태가 생기면 controller/model contract에 명시하고 test double로 검증한다.

## 7. Development Principles

- TDD를 사용한다. 각 UI 변경은 먼저 failing render/contract/behavior test를 만든 뒤 최소 구현한다.
- Tidy First를 적용한다. 기존 CSS class와 component 구조 정리가 필요하면 기능 변경과 분리한다.
- 테스트 가능한 구조를 우선한다. component 내부에서 `Date.now`, random, filesystem, Tauri API, window global을 직접 읽지 않는다.
- 변경은 보드 단위 또는 공통 shell 단위로 리뷰 가능한 크기로 나눈다.
- visual fidelity 변경은 snapshot/image evidence를 남긴다.
- style-only 변경도 route별 accessibility와 internal exposure gate를 통과해야 한다.
- 구현 task는 기능 2~3개 단위를 넘지 않는다.
- 하나의 task에서 Tidy First 구조 정리와 user-facing 기능 변경을 함께 완료로 주장하지 않는다. 둘이 같은 파일에 있더라도 completion report에서 구분한다.
- Penpot 디자인 적용 중 기존 기능 regression이 발견되면, UI 변경을 멈추고 실패 테스트로 regression을 먼저 고정한다.
- 사용자 확인 가능한 화면이 없는 model-only 변경은 해당 화면의 render 또는 smoke evidence와 연결될 때까지 phase 완료로 인정하지 않는다.

## 8. Implementation Sequence and Review Units

이번 plan은 아래 순서로만 실행한다. 후행 phase는 선행 phase의 Done Criteria와 필수 테스트가 통과된 뒤 시작한다.

1. Phase 1 `Penpot Design Contract and Baseline Extraction`
   - 선행 조건: Penpot MCP 접근 가능 또는 기존 export baseline 존재.
   - 리뷰 단위: board inventory, visual baseline, design reference shell failing test.
2. Phase 2 `Design Tokens and Shared Workspace Shell`
   - 선행 조건: Phase 1 완료.
   - 리뷰 단위: shell route contract, sidebar menu, global search entry, token CSS.
3. Phase 3 `Home / Unified Workspace`
   - 선행 조건: Phase 2 완료.
   - 리뷰 단위: Home render, projection wiring, no fixture document.
4. Phase 4 `Document / Focused Authoring`
   - 선행 조건: Phase 2 완료, Phase 3의 title/shortcut contract 통과.
   - 리뷰 단위: authoring layout, save, attachment panel, inspector tabs, history/diff/restore UI.
5. Phase 5 `Global Search / One Entry Point`
   - 선행 조건: Phase 2 완료, Document return context contract 정의.
   - 리뷰 단위: overlay lifecycle, keyboard behavior, result opening, return context.
6. Phase 6 `Knowledge Map / Explore in Context`
   - 선행 조건: Phase 3과 Phase 4의 title/projection contract 통과.
   - 리뷰 단위: graph projection render, filter bar, selected inspector.
7. Phase 7 `Canvas / Stable Tooling`
   - 선행 조건: Phase 4 title contract와 Phase 6 display reference contract 통과.
   - 리뷰 단위: toolbar, mutation queue, auto arrange, viewport persistence.
8. Phase 8 `Attachments / Library and Context`
   - 선행 조건: Phase 4 attachment operation contract 통과.
   - 리뷰 단위: asset import, library filtering, selected preview, linked document context.
9. Phase 9 `Backup and Restore / Guided Safety`
   - 선행 조건: Phase 4, Phase 7, Phase 8의 document/asset/canvas durable state contract 통과.
   - 리뷰 단위: backup manifest, restore preview/apply, path exposure audit.
10. Phase 10 `Shared Interaction States, Accessibility, and Responsive Behavior`
    - 선행 조건: Phase 2부터 Phase 9의 route surfaces 존재.
    - 리뷰 단위: keyboard, focus restoration, responsive, state copy, 44px target.
11. Phase 11 `Visual Fidelity Gate and Packaged App Verification`
    - 선행 조건: Phase 1부터 Phase 10 완료.
    - 리뷰 단위: screenshot comparison, packaged smoke, p95 budget, final exposure audit.

각 review unit은 다음 산출물을 남긴다.

- 관련 Penpot board id
- 변경 파일 목록
- 먼저 실패한 테스트 이름과 실패 이유
- 통과한 테스트 명령
- screenshot 또는 DOM evidence 위치
- 남은 mismatch 또는 다음 task로 넘긴 결정 사항

## 9. Implementation Phases

### Phase 1. Penpot Design Contract and Baseline Extraction

- Goal:
  - Penpot `20260721`을 구현 가능한 디자인 계약으로 고정한다.
  - 각 board의 layout, typography, color, 주요 문구, route behavior, interaction rule을 코드에서 참조 가능한 기준으로 문서화한다.
- Scope:
  - Penpot board export image 생성
  - board별 requirement inventory 작성
  - current app screenshot capture 준비
  - 디자인 변형 금지 gate 정의
- Required Changes:
  - `.tasks/penpot-20260721/` 또는 동등한 작업 디렉터리에 board export evidence를 저장한다.
  - `apps/desktop/src` 내 디자인 기준 식별자를 `penpot-20260721`로 변경할 준비 항목을 정의한다.
  - visual comparison 기준을 수치화한다.
- Architecture Notes:
  - production source에는 Penpot plugin 의존을 넣지 않는다.
  - Penpot extraction script는 개발 도구 또는 task evidence로만 둔다.
  - UI runtime은 Penpot API에 의존하지 않는다.
- TDD Requirements:
  - design reference id가 `penpot-20260721`로 노출되는 shell contract test를 먼저 작성한다.
  - route 목록에서 sidebar Search가 제거된다는 failing test를 먼저 작성한다.
  - board name과 route mapping이 누락되면 실패하는 plan/design inventory test를 작성한다.
- Configuration Rules:
  - Penpot file/page id는 production runtime config가 아니다.
  - visual gate에서 필요한 reference path는 test input으로 명시 전달한다.
  - 앱 실행 중 Penpot 관련 환경 값을 읽지 않는다.
- Logging Rules:
  - Product Log: 없음.
  - Field Debug Log: 없음.
  - Development Log: visual extraction script 실행 시 board count, export path, mismatch count만 기록한다.
- State Management:
  - 상태머신은 필요 없다.
  - 단, visual comparison 결과는 `Pending -> Captured -> Compared -> Accepted/Rejected` 상태로 test evidence에 기록한다.
- Validation:
  - Penpot page `20260721`에 9개 board가 존재하는지 확인한다.
  - 각 board id가 plan의 id와 일치하는지 확인한다.
  - export된 이미지와 board name이 누락 없이 연결되는지 확인한다.
- Done Criteria:
  - 디자인 기준과 구현 route mapping이 명시된다.
  - 모든 후속 task가 Penpot `20260721` 기준 보드를 참조할 수 있다.
  - runtime code에 Penpot API 의존이 없다.
- Risks:
  - Penpot 접근이 끊기면 visual baseline을 새로 만들 수 없다.
  - reference image가 갱신되면 코드 변경과 구분해 baseline update를 별도 변경으로 처리해야 한다.

### Phase 2. Design Tokens and Shared Workspace Shell

- Goal:
  - `00 Design Direction / 20260721`의 공통 작업공간 구조를 실제 shell에 적용한다.
  - 모든 route가 같은 left sidebar, topbar, global search, saved status, content/inspector frame을 공유하게 한다.
- Scope:
  - `react_workspace_shell.ts`
  - `workspace_shell_contract.ts`
  - `ko_kr_catalog.ts`
  - `apps/desktop/public/styles.css`
  - shell render tests
- Required Changes:
  - `data-design-reference`를 `penpot-20260721`로 변경한다.
  - sidebar 메뉴를 `홈`, `문서`, `지식 지도`, `캔버스`, `첨부 파일`, `백업과 복원` 순서로 고정한다.
  - sidebar Search route를 제거한다.
  - 상단 global search 입력은 모든 route에서 같은 위치, 같은 placeholder `문서와 첨부 파일 검색`, 같은 `Cmd K` hint를 보여준다.
  - 좌측 최근 문서 section label을 `최근 문서`로 고정한다.
  - 좌측 하단 저장 상태는 `모든 변경 저장됨`, `변경 사항 저장 중`, `마지막 저장을 확인하세요` 상태를 같은 위치에서 보여준다.
  - settings/help/profile처럼 Penpot에 있는 compact topbar controls는 text-heavy button이 아니라 icon target으로 구현한다.
  - Noto Sans KR typography 기준을 적용한다.
  - palette를 `Cabinet Teal #0F8F83`, `Knowledge Blue #4E72E6`, `Decision Amber #D89A20`, `Reference Rose #D85C7B`, `Ink #18212B`, `Canvas #F4F7F8` 중심으로 정리한다.
- Architecture Notes:
  - shell model은 route별 데이터 조회 결과를 직접 받지 않는다.
  - `documentShortcuts`는 root에서 계산된 최근 문서만 받는다.
  - route가 바뀌어도 `documentShortcuts` source가 search result, graph selection, canvas selection으로 바뀌면 안 된다.
  - shell은 navigation event를 dispatch하고 실제 route 결정은 controller에 위임한다.
- TDD Requirements:
  - sidebar navigation order test를 작성한다.
  - Search 메뉴가 sidebar에 없다는 test를 작성한다.
  - topbar search가 Home, Document, Graph, Canvas, Attachments, Backup에서 동일한 placeholder/action id를 가진다는 test를 작성한다.
  - route 변경 후 document shortcut list가 동일하게 유지된다는 integration test를 작성한다.
  - `data-design-reference="penpot-20260721"` test를 작성한다.
- Configuration Rules:
  - font와 color token은 runtime config가 아니라 CSS token으로 고정한다.
  - 사용자 설정 파일로 theme 값을 주입하지 않는다.
- Logging Rules:
  - Product Log: route navigation 실패, save status recovery required만 기록한다.
  - Field Debug Log: route transition 디버깅이 필요할 때 route from/to, masked document reference, duration만 기록한다.
  - Development Log: render test에서 class/token mismatch만 기록한다.
- State Management:
  - route state는 `Home | Document | Graph | Canvas | Assets | Backup`으로 제한한다.
  - global search overlay는 `Closed -> Opening -> Open -> NavigatingResult -> Closed` 상태로 정의한다.
  - saved status는 `Saved -> Saving -> SaveFailed -> RecoveryRequired` 상태로 표시한다.
- Validation:
  - 모든 route screenshot에서 sidebar width, topbar height, menu order가 일치한다.
  - sidebar 최근 문서는 route 이동만으로 바뀌지 않는다.
  - Search nav button이 존재하지 않는다.
- Done Criteria:
  - Penpot `01`부터 `07` board의 shell 영역과 실제 앱 shell이 같은 구조를 가진다.
  - 모든 shell contract test가 통과한다.
  - 일반 UI에 내부 id/path/Git 용어가 노출되지 않는다.
- Risks:
  - 기존 Search route 기반 test가 실패할 수 있다. route 삭제가 아니라 global overlay로 대체한다는 contract를 명확히 갱신해야 한다.

### Phase 3. Home / Unified Workspace

- Goal:
  - `01 Home / Unified Workspace` 보드를 실제 Home route에 그대로 적용한다.
  - Home은 개인 workspace의 현재 상태와 이어서 작업할 문서를 한눈에 보여줘야 한다.
- Scope:
  - `react_workspace_home.ts`
  - `tauri_home_transport.ts`
  - `workspace_home_contract` 관련 presenter/model
  - home render tests
- Required Changes:
  - Home heading을 Penpot 문구 기준으로 정리한다.
  - `이어서 작업하기` card는 최근 편집 문서 한 개를 강조하고 `계속 편집` action을 제공한다.
  - `최근 문서` list는 first-line derived title만 표시한다.
  - `.md` filename, document id, path, version id를 표시하지 않는다.
  - `내 지식` panel은 실제 graph projection의 document count와 edge count를 표시한다.
  - 존재하지 않는 fixture 문서나 hardcoded node를 표시하지 않는다.
  - `오늘의 상태`는 실제 local workspace projection에서 계산된 counts만 표시한다.
  - empty state에서는 `아직 문서가 없습니다`와 `첫 문서 만들기` action을 Penpot spec에 맞춰 표시한다.
- Architecture Notes:
  - Home component는 projection을 직접 계산하지 않는다.
  - Home model은 usecase output 또는 presenter output만 받는다.
  - Graph summary는 durable projection에서 가져오며 UI fixture로 생성하지 않는다.
- TDD Requirements:
  - Home이 first-line title을 표시하고 filename/id를 표시하지 않는 test를 작성한다.
  - empty workspace에서 hardcoded documents가 나오지 않는 test를 작성한다.
  - graph summary가 projection count와 일치하는 test를 작성한다.
  - `계속 편집`이 마지막 작업 문서 open action을 호출하는 test를 작성한다.
- Configuration Rules:
  - Home 표시 항목은 외부 설정 파일로 제어하지 않는다.
  - 기본 workspace는 first run adapter가 준비한 local store에서 읽는다.
- Logging Rules:
  - Product Log: Home projection load failed, recovery action invoked.
  - Field Debug Log: projection freshness, count mismatch, rebuild requested.
  - Development Log: test fixture projection contents.
- State Management:
  - Home projection state를 `Loading -> Ready | Empty | Stale | Failed`로 명시한다.
  - `Stale`은 repair action을 함께 제공한다.
- Validation:
  - Penpot `01` screenshot과 실제 Home screenshot을 비교한다.
  - 없는 문서가 표시되지 않는다.
  - 최근 문서와 sidebar 문서 shortcut이 같은 title contract를 따른다.
- Done Criteria:
  - Home route가 Penpot `01`의 layout과 문구를 따른다.
  - Home에서 사용자가 문서 작성, 지도 열기, 최근 문서 열기를 바로 수행할 수 있다.
- Risks:
  - workspace projection 손상 시 빈 Home처럼 보이면 안 된다. recovery state를 명확히 표시해야 한다.

### Phase 4. Document / Focused Authoring

- Goal:
  - `02 Document / Focused Authoring` 보드를 실제 Document route에 그대로 적용한다.
  - 문서 작성, preview, 첨부, 연결, 이력, diff, restore가 한 화면 안에서 일관되게 동작해야 한다.
- Scope:
  - `react_document_authoring_workbench.ts`
  - `react_document_attachment_panel.ts`
  - `document_inspector_state.ts`
  - `document_history_presenter.ts`
  - `document_diff_operation_presenter.ts`
  - CodeMirror integration tests
- Required Changes:
  - Document route top area는 `프로젝트 / Cabinet`, first-line title, save status, compact more action을 Penpot 기준으로 구성한다.
  - editor toolbar는 Penpot의 icon order를 따른다: heading, bold, italic, link, list, checklist, table.
  - toolbar button은 44x44px target과 accessible label을 가진다.
  - editor mode는 `편집` 중심으로 표시하고 source/preview/split이 필요한 경우 Penpot layout 안에서만 노출한다.
  - 문서 title UI는 별도 input이 아니라 editor 첫 줄에서 파생된 title display만 사용한다.
  - preview와 editor는 같은 current body를 반영한다.
  - 우측 inspector는 `개요`, `연결`, `첨부`, `이력` tab을 가진다.
  - 첨부 tab은 `파일 추가`, attachment list, status, unlink/open/preview action을 제공한다.
  - 이력 tab은 version list, compare, restore preview, restore apply flow를 사용자 친화 문구로 표시한다.
  - 내부 version id는 UI에서 숨기고 `오늘 10:42`, `자동 저장`, `복원 전 버전` 같은 읽을 수 있는 label만 표시한다.
- Architecture Notes:
  - document body mutation은 authoring controller를 통해 usecase로 전달한다.
  - CodeMirror extension은 UI behavior만 담당하고 저장 규칙을 소유하지 않는다.
  - diff/restore command는 existing usecase/transport 계약을 사용한다.
  - attachment import는 platform picker adapter와 asset import transport 뒤에 둔다.
- TDD Requirements:
  - 첫 줄 제목 변경 후 Home, sidebar shortcut, Document header, Graph/Canvas linked title이 같은 title을 표시하는 cross-surface test를 작성한다.
  - save button과 `Cmd+S`가 durable save/readback을 수행하는 test를 작성한다.
  - attachment add button이 file picker/import command flow를 시작하는 test를 작성한다.
  - attachment failure가 orphan association을 남기지 않는 test를 유지 또는 보강한다.
  - history diff에서 internal version id가 노출되지 않는 render test를 작성한다.
  - restore preview 없이 restore apply button이 활성화되지 않는 test를 작성한다.
- Configuration Rules:
  - editor behavior는 runtime 중간 환경 값으로 바꾸지 않는다.
  - attachment size/type limit은 bootstrap에서 검증된 config object로 adapter/usecase에 전달한다.
- Logging Rules:
  - Product Log: document.saved, attachment.associated, attachment.unlinked, diff.previewed, restore.completed, restore.failed.
  - Field Debug Log: attachment state machine transition, restore transition, masked document reference, error code.
  - Development Log: editor command dispatch, fake transport calls.
  - 로그에는 문서 본문, diff hunk 원문, 원본 파일명, 절대 경로를 기록하지 않는다.
- State Management:
  - save state: `Clean -> Dirty -> Saving -> Saved | Failed | RecoveryRequired`.
  - attachment state: `Selected -> Validating -> Staging -> Storing -> Associating -> Completed | Failed | Cancelled | RecoveryRequired`.
  - restore state: `Previewing -> PreviewReady -> Applying -> Verifying -> Completed | Conflict | Failed | Cancelled | RecoveryRequired`.
- Validation:
  - Penpot `02` screenshot과 실제 Document screenshot을 비교한다.
  - title, filename, id exposure audit를 통과한다.
  - attachment add/unlink/preview가 UI에서 실제 동작한다.
  - diff/restore flow가 current/history 기준을 분리한다.
- Done Criteria:
  - Document route는 Penpot `02`의 layout과 interaction을 따른다.
  - 사용자는 문서 작성, 저장, 첨부, 이력 비교, 복원을 같은 route에서 완료할 수 있다.
- Risks:
  - 기존 document workbench가 많은 책임을 가진다. 필요한 Tidy First 없이 구조 변경을 크게 하면 regression 위험이 높다.

### Phase 5. Global Search / One Entry Point

- Goal:
  - `03 Global Search / One Entry Point` 보드를 상단 검색 overlay로 구현한다.
  - Search는 별도 sidebar menu가 아니라 global command/search surface다.
- Scope:
  - `desktop_search_navigation.ts`
  - `desktop_search_return_context.ts`
  - `desktop_search_result_window.ts`
  - `desktop_route_query_lifecycle.ts`
  - `react_workspace_shell.ts`
  - search render/keyboard tests
- Required Changes:
  - 상단 검색 input focus 또는 `Cmd+K`가 global search overlay를 연다.
  - overlay는 현재 route 위에 뜨며 sidebar/menu context를 바꾸지 않는다.
  - overlay 문구는 Penpot `03` 기준으로 `제목, 본문, 첨부 파일 이름을 한 번에 검색합니다.`를 사용한다.
  - 결과 group은 `문서`, `첨부 파일`로 구분한다.
  - result row는 title, snippet, readable category/date/file type/size만 표시한다.
  - 결과에서 Enter는 문서 또는 첨부를 열고 overlay를 닫는다.
  - `Esc`는 overlay를 닫고 이전 작업 문서 또는 이전 route로 복귀한다.
  - 결과 하단은 `N개 결과 · NNms` 형식으로 표시한다.
- Architecture Notes:
  - search overlay state는 route state와 분리한다.
  - 검색 결과 model은 presenter에서 만들어 UI에 전달한다.
  - query execution은 search usecase/transport를 통해 수행한다.
  - component가 documents/assets store를 직접 검색하지 않는다.
- TDD Requirements:
  - sidebar Search menu가 없고 global overlay만 열리는 test를 작성한다.
  - `Cmd+K`, search submit, Esc, Enter keyboard flow test를 작성한다.
  - 검색 결과가 p95 300ms budget metadata를 표시하는 test를 작성한다.
  - 내부 id/path/filename이 결과에 노출되지 않는 test를 작성한다.
  - 검색 결과에서 문서 열기 후 Document menu가 마지막 작업 문서를 유지하는 test를 작성한다.
- Configuration Rules:
  - 검색 budget threshold는 bootstrap config object로 전달하되 UI가 환경 변수를 직접 읽지 않는다.
  - 검색 index path는 UI에 전달하지 않는다.
- Logging Rules:
  - Product Log: search.completed with duration bucket, result count, error code.
  - Field Debug Log: query hash, index freshness, candidate count, filtered count.
  - Development Log: fake query and result ordering.
- State Management:
  - overlay state: `Closed -> Open -> Searching -> ResultsReady | Empty | Failed -> Closed`.
  - keyboard focus state를 modal focus restoration policy와 연결한다.
- Validation:
  - Penpot `03` screenshot과 실제 overlay screenshot을 비교한다.
  - 모든 route에서 search overlay가 같은 위치와 크기로 열린다.
  - 검색은 실제 document/asset index를 사용한다.
- Done Criteria:
  - Search 기능은 중복 메뉴 없이 단일 진입점으로 동작한다.
  - 검색 결과에서 사용자는 문서 또는 첨부를 바로 열 수 있다.
- Risks:
  - 기존 route 기반 Search 테스트를 overlay 기반으로 갱신해야 한다.

### Phase 6. Knowledge Map / Explore in Context

- Goal:
  - `04 Knowledge Map / Explore in Context` 보드대로 graph route를 구현한다.
  - Graph는 fixture가 아니라 실제 문서 링크, 백링크, 첨부 관계 projection만 보여준다.
- Scope:
  - `react_exploration_surfaces.ts`
  - `react_topology_visual_host.ts`
  - `topology_visual_orchestrator.ts`
  - `topology_visual_filter.ts`
  - `graph_display_presenter.ts`
  - graph controller/transport tests
- Required Changes:
  - route heading, description, count, filter bar를 Penpot `04` 위치와 문구로 정렬한다.
  - filter bar는 `지도에서 문서 찾기`, `전체`, `2단계`, `첨부 포함`, `필터` 순서와 의미를 따른다.
  - graph stage는 grid background, node/edge visual, legend, fit/zoom controls를 갖는다.
  - selected document inspector는 `선택한 문서`, incoming/outgoing count, directly linked documents, open action을 표시한다.
  - node label은 first-line title만 사용한다.
  - unresolved/external/attachment node는 사용자 친화 label로 표시한다.
  - projection이 비어 있으면 없는 fixture 문서를 만들지 않고 empty state를 표시한다.
- Architecture Notes:
  - graph projection은 usecase/transport에서 받고 UI에서 추정 생성하지 않는다.
  - graph renderer adapter는 visual positioning만 담당한다.
  - graph filter는 presenter/model 계층에서 테스트 가능하게 분리한다.
- TDD Requirements:
  - wikilink/markdown link 기준으로 edge가 표시되는 contract test를 작성한다.
  - 없는 문서 node가 fixture로 표시되지 않는 test를 작성한다.
  - selected inspector가 internal id 대신 title/count를 표시하는 test를 작성한다.
  - filter query가 visible nodes/edges를 결정적으로 줄이는 test를 작성한다.
  - graph empty/error/stale state render test를 작성한다.
- Configuration Rules:
  - graph layout preference는 명시적 preference object로 전달한다.
  - graph query depth/scope는 UI state로 관리하고 환경 값으로 바꾸지 않는다.
- Logging Rules:
  - Product Log: graph.loaded, graph.reindex.requested, graph.failed.
  - Field Debug Log: projection generation, node/edge counts, stale reason.
  - Development Log: layout node positions in tests only.
- State Management:
  - graph state: `Loading -> Ready | Empty | Stale | Failed`.
  - selection state: `None -> NodeSelected -> OpenRequested`.
  - reindex state: `Idle -> Requested -> Running -> Completed | Failed`.
- Validation:
  - Penpot `04` screenshot과 실제 Graph screenshot을 비교한다.
  - 실제 문서 링크 기준으로 node/edge가 표시된다.
  - p95 300ms 조회 budget을 측정한다.
- Done Criteria:
  - 사용자는 지식 지도에서 실제 문서 관계를 보고 선택 문서로 이동할 수 있다.
  - Graph UI는 Penpot `04` 구조를 벗어나지 않는다.
- Risks:
  - graph renderer library의 자동 layout 결과가 Penpot과 완전히 같을 수 없다. 이 경우 구조, toolbar, inspector, color, node state, interaction fidelity를 우선하고 node coordinates는 deterministic fixture visual test로 고정한다.

### Phase 7. Canvas / Stable Tooling

- Goal:
  - `05 Canvas / Stable Tooling` 보드대로 Canvas route를 구현한다.
  - Canvas toolbar와 auto arrange 상태가 안정적으로 보이고 실제 document/asset/card 조작이 동작해야 한다.
- Scope:
  - `react_exploration_surfaces.ts`
  - `desktop_canvas_controller.ts`
  - `canvas_viewport_projection.ts`
  - `canvas_minimap_projection.ts`
  - `canvas_text_edit_dialog.ts`
  - canvas runtime/render tests
- Required Changes:
  - Canvas heading은 `캔버스 / Cabinet 제품 지도` 형태를 따른다.
  - toolbar는 `선택`, `문서`, `메모`, `파일`, `연결`, `자동 정렬`, save status 순서로 고정한다.
  - 자동 정렬 실행 중 toolbar가 사라지지 않게 한다.
  - 자동 정렬 결과는 pending preview와 apply/cancel action으로 표시한다.
  - document node, note node, asset node, edge visual을 Penpot `05` 기준으로 정렬한다.
  - zoom control은 Penpot의 bottom control 위치와 크기를 따른다.
  - Canvas inspector가 필요한 경우 우측 single inspector 패턴을 사용한다.
  - canvas node title은 first-line document title 또는 asset display name presenter를 사용한다.
- Architecture Notes:
  - Canvas mutation은 queue/controller/usecase를 통해 수행한다.
  - UI component가 durable repository를 직접 호출하지 않는다.
  - auto arrange는 deterministic layout adapter로 분리한다.
  - partial mutation failure는 state machine으로 표시한다.
- TDD Requirements:
  - auto arrange 중 toolbar visible test를 작성한다.
  - add document/add asset/add note/connect/remove mutation flow test를 작성한다.
  - Canvas reopen 후 node geometry와 viewport가 유지되는 test를 작성한다.
  - node label에 internal id/path가 노출되지 않는 test를 작성한다.
  - zoom/pan control accessibility test를 작성한다.
- Configuration Rules:
  - canvas default zoom, grid size, layout spacing은 code token 또는 injected policy object로 전달한다.
  - runtime 중간 환경 값으로 layout을 바꾸지 않는다.
- Logging Rules:
  - Product Log: canvas.mutation.completed, canvas.arrange.applied, canvas.recovery.required.
  - Field Debug Log: mutation queue state, operation id, retry count, masked canvas reference.
  - Development Log: fake layout adapter output.
- State Management:
  - mutation state: `Idle -> Queued -> Applying -> Confirmed | Failed | RecoveryRequired`.
  - auto arrange state: `Idle -> Previewing -> PreviewReady -> Applying -> Applied | Cancelled | Failed`.
  - text edit dialog state: `Closed -> Editing -> Saving -> Closed | Failed`.
- Validation:
  - Penpot `05` screenshot과 실제 Canvas screenshot을 비교한다.
  - 자동 정렬 버튼 실행 후 toolbar/action button이 계속 보인다.
  - document/asset placement가 실제 저장소에 반영되고 reopen 뒤 유지된다.
- Done Criteria:
  - Canvas route가 Penpot `05` UI와 조작 흐름을 따른다.
  - 사용자는 문서, 메모, 파일, 연결을 실제로 추가하고 저장할 수 있다.
- Risks:
  - 기존 Canvas 기능이 UI와 runtime 사이에서 일부만 연결되어 있으면 controller contract를 먼저 안정화해야 한다.

### Phase 8. Attachments / Library and Context

- Goal:
  - `06 Attachments / Library and Context` 보드대로 attachment library를 구현한다.
  - 첨부 파일은 문서 부속물이 아니라 독립 asset library이면서 문서 context와 연결되어야 한다.
- Scope:
  - `react_exploration_surfaces.ts`
  - `react_document_attachment_panel.ts`
  - `desktop_asset_controller.ts`
  - `asset_display_presenter.ts`
  - `attachment_operation_presenter.ts`
  - asset import/drop transport tests
- Required Changes:
  - route heading, description, `파일 추가`, search, type filters, sort control을 Penpot `06` 기준으로 배치한다.
  - file list/table columns를 `파일`, `연결 문서`, `수정`, `크기` 기준으로 표시한다.
  - selected asset preview panel은 file type, dimensions/pages, size, linked documents, open/preview/link/unlink actions를 표시한다.
  - attachment search는 filename과 linked document title을 대상으로 한다.
  - file picker import와 drag/drop import 모두 같은 state machine과 presenter를 사용한다.
  - 원본 파일명/절대 경로는 필요 이상으로 노출하지 않는다. 표시 이름은 sanitized display name만 사용한다.
- Architecture Notes:
  - asset bytes는 asset storage port 뒤에 둔다.
  - attachment metadata와 document association은 분리한다.
  - linked document display는 `DisplayReference` presenter를 통해 title만 표시한다.
- TDD Requirements:
  - file add action이 import operation을 시작하는 UI test를 작성한다.
  - import success 후 asset list와 selected preview가 갱신되는 test를 작성한다.
  - linked document count/title이 actual association과 일치하는 test를 작성한다.
  - unlink가 공유 asset 원본을 삭제하지 않는 usecase/adapter test를 유지한다.
  - UI exposure audit에서 absolute path/internal asset id가 없는 test를 작성한다.
- Configuration Rules:
  - file type/size policy는 bootstrap config object로 전달한다.
  - UI가 환경 변수나 외부 설정 파일을 직접 읽지 않는다.
- Logging Rules:
  - Product Log: attachment.import.completed, attachment.association.completed, attachment.unlink.completed, attachment.failed.
  - Field Debug Log: operation state, validation reason, content hash prefix only when safe, retry count.
  - Development Log: fake picker/drop payload in tests.
- State Management:
  - import state: `Selected -> Validating -> Staging -> Storing -> Indexing -> Associating -> Completed | Failed | Cancelled | RecoveryRequired`.
  - preview state: `None -> Loading -> Ready | Unsupported | Failed`.
- Validation:
  - Penpot `06` screenshot과 실제 Attachments screenshot을 비교한다.
  - UI에서 파일 첨부가 실제로 성공하고 문서에도 연결 상태가 보인다.
  - 검색과 필터 결과가 300ms budget 안에서 반환된다.
- Done Criteria:
  - 사용자는 Attachments route에서 파일을 추가, 검색, 미리보기, 연결 문서 확인, 연결 해제할 수 있다.
- Risks:
  - OS file picker는 automated browser test에서 직접 다루기 어렵다. Tauri command contract와 fake picker adapter test를 함께 사용한다.

### Phase 9. Backup and Restore / Guided Safety

- Goal:
  - `07 Backup and Restore / Guided Safety` 보드대로 backup/restore route를 구현한다.
  - 사용자가 자신의 지식 공간 전체가 안전한지 이해하고 복원 전 영향을 확인할 수 있어야 한다.
- Scope:
  - `react_backup_recovery.ts`
  - `desktop_backup_recovery_controller.ts`
  - `backup_manifest_presenter.ts`
  - backup/restore transport tests
- Required Changes:
  - heading과 description을 Penpot `07` 기준으로 표시한다.
  - `새 백업 만들기` primary action을 제공한다.
  - safety status panel은 `내 지식 공간이 안전합니다`, 마지막 백업 시각, 문서/첨부/캔버스 count를 표시한다.
  - backup history table은 `만든 시각`, `내용`, `크기` 기준으로 표시한다.
  - selected backup inspector는 restore preview, included content summary, restore action, cancel action을 제공한다.
  - 백업 위치는 `이 Mac에 저장` 같은 사용자 친화 문구로 표시하고 절대 경로를 기본 노출하지 않는다.
- Architecture Notes:
  - backup package 생성/검증/복원은 usecase와 adapter에 위임한다.
  - UI는 restore preview와 restore command를 분리한다.
  - backup path formatting은 presenter에서 처리한다.
- TDD Requirements:
  - backup list가 internal package id/path를 노출하지 않는 render test를 작성한다.
  - restore preview 없이 restore apply가 비활성인 test를 작성한다.
  - restore conflict/recovery required state가 error code와 recovery action을 표시하는 test를 작성한다.
  - backup 생성 후 manifest counts가 UI에 반영되는 test를 작성한다.
- Configuration Rules:
  - backup default directory는 platform adapter가 결정한다.
  - UI는 backup path 환경 값을 직접 읽지 않는다.
- Logging Rules:
  - Product Log: backup.created, restore.previewed, restore.completed, restore.failed.
  - Field Debug Log: backup manifest counts, verification step, masked package reference.
  - Development Log: fake backup package fixture.
- State Management:
  - backup state: `Idle -> Creating -> Verifying -> Ready | Failed`.
  - restore state: `Previewing -> PreviewReady -> Applying -> Verifying -> Completed | Conflict | Failed | RecoveryRequired`.
- Validation:
  - Penpot `07` screenshot과 실제 Backup screenshot을 비교한다.
  - backup/export/restore가 document current/history, assets, canvas를 포함한다.
  - restore 후 reopen으로 durable readback을 검증한다.
- Done Criteria:
  - 사용자는 UI에서 백업을 만들고, 기록을 보고, 안전하게 복원 preview와 apply를 수행할 수 있다.
- Risks:
  - 복원은 데이터 mutation blast radius가 크므로 UI 작업보다 usecase conflict/idempotency test가 먼저 안정적이어야 한다.

### Phase 10. Shared Interaction States, Accessibility, and Responsive Behavior

- Goal:
  - `08 Interaction Specs / Shared States` 보드의 공통 상호작용 규칙을 모든 route에 적용한다.
- Scope:
  - shared CSS
  - modal/focus utilities
  - shell and route render tests
  - accessibility evidence collector
- Required Changes:
  - `저장됨`, `저장 중`, `복구 필요`, `실패` state copy와 visual style을 shared state presenter와 shared CSS token으로 연결한다.
  - empty/error/loading states를 route별로 Penpot spec에 맞춘다.
  - 44x44px minimum target을 주요 action에 적용한다.
  - icon button은 accessible name과 tooltip을 가진다.
  - `Cmd+K`, `Cmd+N`, `Cmd+S`, `Esc`, arrow navigation, Enter behavior를 명시한다.
  - viewport width `>=1280`, `900-1279`, `<900` responsive behavior를 구현한다.
  - inspector는 900-1279에서 drawer로 전환하고 `<900`에서 main content 우선으로 전환한다.
- Architecture Notes:
  - keyboard shortcuts는 route component 내부에 흩뿌리지 않고 shortcut controller/policy로 모은다.
  - accessibility evidence는 production runtime behavior와 분리된 test/evidence layer에서 수집한다.
- TDD Requirements:
  - keyboard flow test를 작성한다.
  - icon button accessible name test를 작성한다.
  - responsive class/landmark test를 작성한다.
  - error/empty/loading state copy test를 작성한다.
  - development log가 production 기본 route output에 포함되지 않는 test를 작성한다.
- Configuration Rules:
  - responsive breakpoint는 CSS token으로 고정한다.
  - breakpoint를 runtime 환경 값으로 바꾸지 않는다.
- Logging Rules:
  - Product Log: recovery action invoked, persistent failure surfaced.
  - Field Debug Log: focus restoration failure, keyboard command rejected reason.
  - Development Log: accessibility measurement details.
- State Management:
  - modal/search/drawer focus state는 `Closed -> Opening -> Open -> RestoringFocus -> Closed`로 관리한다.
- Validation:
  - Penpot `08`의 interaction specs를 route별 checklist로 검증한다.
  - keyboard-only navigation으로 주요 action에 도달한다.
  - 화면 폭별 screenshot에서 overlap과 clipped text가 없다.
- Done Criteria:
  - 모든 route가 같은 상호작용 언어와 상태 피드백을 사용한다.
  - 접근성 gate와 responsive screenshot gate가 통과한다.
- Risks:
  - 기존 CSS가 route별로 강하게 결합되어 있으면 Tidy First로 class 책임을 먼저 분리해야 한다.

### Phase 11. Visual Fidelity Gate and Packaged App Verification

- Goal:
  - Penpot `20260721` 디자인 적용이 실제 앱과 packaged `.app`에서 검증되게 한다.
- Scope:
  - visual evidence collector
  - packaged smoke harness
  - UI exposure audit
  - performance benchmark integration
- Required Changes:
  - Penpot reference screenshot과 app route screenshot을 route별로 저장한다.
  - shell, Home, Document, Search overlay, Graph, Canvas, Attachments, Backup screenshot을 비교한다.
  - visual mismatch threshold를 정의한다.
  - internal exposure audit를 모든 screenshot text extraction 또는 DOM text audit에 적용한다.
  - route별 search/query/render p95 300ms budget evidence를 수집한다.
  - macOS packaged app에서 Home, Document, Graph, Canvas, Attachments, Backup, global search overlay를 smoke로 검증한다.
- Architecture Notes:
  - visual evidence tool은 production app dependency가 아니다.
  - 테스트 harness는 app runtime에 test-only global을 주입하지 않는다.
  - packaged app smoke는 user-facing route만 검증하고 내부 implementation detail을 노출하지 않는다.
- TDD Requirements:
  - visual gate script의 pass/fail parser test를 작성한다.
  - internal exposure forbidden pattern test를 작성한다.
  - packaged smoke evidence contract test를 작성한다.
  - p95 300ms benchmark result mapping test를 작성한다.
- Configuration Rules:
  - test reference path는 command argument로 전달한다.
  - 앱 runtime은 visual gate 환경 변수를 읽지 않는다.
- Logging Rules:
  - Product Log: 없음.
  - Field Debug Log: 없음.
  - Development Log: screenshot path, mismatch count, route name, duration.
- State Management:
  - evidence state: `Pending -> Capturing -> Comparing -> Accepted | Rejected`.
- Validation:
  - 모든 route visual gate 통과.
  - 모든 route internal exposure audit 통과.
  - packaged app smoke 통과.
  - p95 300ms budget evidence 통과 또는 초과 항목에 명확한 remediation task 기록.
- Done Criteria:
  - Penpot `20260721` 디자인 적용을 현재 source fingerprint와 packaged app에서 증명한다.
  - 완료 주장은 archive가 아니라 현재 실행 결과로만 한다.
- Risks:
  - 완전 pixel-perfect 비교는 rendering engine/font 환경 때문에 false positive가 생길 수 있다. 그래도 layout, spacing, hierarchy, copy, color token, interaction state mismatch는 실패로 처리한다.

## 10. TDD Strategy

모든 phase는 다음 순서를 따른다.

1. 실패하는 테스트를 먼저 작성한다.
2. 테스트가 실제로 실패하는지 확인한다.
3. Penpot `20260721` 기준을 만족하는 최소 구현을 작성한다.
4. 테스트를 통과시킨다.
5. 중복 CSS, 중복 component, 불명확한 presenter를 Tidy First 기준으로 정리한다.
6. route별 render test, behavior test, accessibility test, exposure audit를 실행한다.
7. 필요한 경우 app screenshot을 캡처하고 Penpot reference와 비교한다.

필수 테스트 종류는 다음과 같다.

- Shell contract test
- Route render test
- Keyboard behavior test
- Search overlay behavior test
- Document save/attachment/history/diff/restore UI test
- Graph projection render test
- Canvas mutation and toolbar persistence test
- Attachment import/library render test
- Backup restore guided flow test
- Internal exposure audit
- Responsive screenshot or layout contract test
- Packaged macOS smoke test
- Query/render p95 300ms benchmark

## 11. Configuration and Runtime Environment Policy

- UI 디자인 적용을 위해 외부 설정 파일을 추가하지 않는다.
- Penpot page id와 board id는 개발 계획과 test evidence의 기준이며 production runtime config가 아니다.
- 앱 실행 중 Penpot API, design file, environment variable을 읽지 않는다.
- 외부 환경 값은 bootstrap에서 최초 1회만 받아 config object로 검증한다.
- UI component는 환경 값, filesystem path, Tauri API, process global을 직접 조회하지 않는다.
- style token은 CSS custom property 또는 compile-time shared token으로 제공한다.
- test harness는 필요한 reference path와 viewport를 command argument로 명시 전달한다.
- 설치 1회 후 실행 흐름은 유지한다. 사용자가 font, theme, DB, search server, Git CLI, Node.js, 설정 파일을 직접 준비해야 디자인이 보이는 구조를 만들지 않는다.

## 12. Logging Strategy

이번 phase에서 로그는 디자인 적용 자체보다 사용자 작업 흐름의 실패 추적에만 사용한다.

### Product Log

- route navigation failure
- document save completed/failed
- attachment import/association/unlink completed/failed
- graph projection failed/reindex requested
- canvas mutation completed/failed/recovery required
- backup created/restore completed/restore failed
- search completed/failed with duration bucket

Product Log에는 문서 본문, diff hunk 원문, 원본 파일명, 절대 경로, 내부 id, asset bytes, Git 용어를 기록하지 않는다.

### Field Debug Log

- 특정 사용자의 명시적 진단 범위에서만 활성화한다.
- route transition, search query hash, projection freshness, attachment operation state, canvas mutation queue, restore state transition을 기록할 수 있다.
- 활성화 범위와 만료 조건 없이 추가하지 않는다.
- 민감 정보는 hash 또는 count로 대체한다.

### Development Log

- visual comparison mismatch
- fake transport call
- render test fixture
- accessibility measurement detail
- benchmark sample timing

Development Log는 production 기본 route output이나 packaged 기본 동작에 포함하지 않는다.

## 13. State Machine Strategy

다음 흐름은 명시적 상태머신 또는 상태 전이 함수로 관리한다.

- Global Search Overlay:
  - States: `Closed`, `Open`, `Searching`, `ResultsReady`, `Empty`, `Failed`
  - Events: `FocusSearch`, `CommandK`, `QueryChanged`, `SearchSucceeded`, `SearchFailed`, `SelectResult`, `Escape`
  - Terminal: `Closed`
- Document Save:
  - States: `Clean`, `Dirty`, `Saving`, `Saved`, `Failed`, `RecoveryRequired`
  - Events: `BodyChanged`, `SaveRequested`, `SaveSucceeded`, `SaveFailed`, `RecoveryRequested`
- Attachment Import:
  - States: `Selected`, `Validating`, `Staging`, `Storing`, `Indexing`, `Associating`, `Completed`, `Failed`, `Cancelled`, `RecoveryRequired`
  - Events: `FilePicked`, `ValidationPassed`, `Stored`, `AssociationSucceeded`, `OperationFailed`, `Cancel`, `Recover`
- Canvas Mutation:
  - States: `Idle`, `Queued`, `Applying`, `Confirmed`, `Failed`, `RecoveryRequired`
  - Events: `AddNode`, `MoveNode`, `ResizeNode`, `Connect`, `Remove`, `ApplySucceeded`, `ApplyFailed`, `Recover`
- Canvas Auto Arrange:
  - States: `Idle`, `Previewing`, `PreviewReady`, `Applying`, `Applied`, `Cancelled`, `Failed`
  - Events: `ArrangeRequested`, `PreviewReady`, `Apply`, `Cancel`, `ApplySucceeded`, `ApplyFailed`
- Restore:
  - States: `Previewing`, `PreviewReady`, `Applying`, `Verifying`, `Completed`, `Conflict`, `Failed`, `Cancelled`, `RecoveryRequired`
  - Events: `PreviewRequested`, `PreviewSucceeded`, `ApplyRequested`, `VersionConflict`, `ApplySucceeded`, `VerifyFailed`, `Recover`

상태 전이는 UI component 내부 boolean 조합으로 표현하지 않는다. 상태 변경은 Product Log 또는 Field Debug Log 정책과 연결한다.

## 14. Dependency and Boundary Rules

- Domain은 UI, CSS, React, Tauri, Penpot, filesystem, DB에 의존하지 않는다.
- Usecase는 Domain과 port interface만 사용한다.
- Adapter는 Tauri command, filesystem, platform picker, local store, visual evidence tool을 경계에서 처리한다.
- React component는 presenter/model output만 렌더링한다.
- Presenter는 내부 id/path/Git 용어를 사용자 문구로 변환한다.
- Search, Graph, Canvas, Attachments, Backup은 서로의 내부 store를 직접 읽지 않는다.
- 공통 shell은 route별 business logic을 알지 않는다.
- 디자인 token은 CSS layer에 두고 domain/usecase에 전달하지 않는다.

## 15. Risk and Mitigation

- Risk: 기존 `20260713` 스타일이 route별로 남아 있어 `20260721` 구조와 충돌한다.
  - Mitigation: Phase 2에서 token과 shell부터 정리하고 route별 화면은 그 이후 적용한다.
- Risk: Search route 제거가 기존 navigation test와 충돌한다.
  - Mitigation: Search를 삭제하지 말고 global overlay 계약으로 이동한다. 기존 route controller에는 return context만 남긴다.
- Risk: 실제 graph/canvas renderer 결과가 Penpot node 위치와 완전히 일치하지 않는다.
  - Mitigation: renderer 영역 내부의 dynamic coordinates는 deterministic fixture에서 비교하고, shell/toolbar/inspector/copy/token은 strict comparison한다.
- Risk: Visual comparison이 font rendering 차이로 불안정하다.
  - Mitigation: exact pixel threshold와 structural DOM/style assertions를 함께 사용한다.
- Risk: UI 노출 audit가 hidden data attribute까지 잡아 false positive를 만들 수 있다.
  - Mitigation: user-visible text와 accessible name을 우선 audit하고, data attributes는 외부 노출 가능 속성만 별도 audit한다.
- Risk: attachment picker와 packaged app smoke 자동화가 어렵다.
  - Mitigation: fake picker contract, Tauri command test, manual smoke evidence checklist를 함께 둔다.
- Risk: dirty worktree에서 unrelated changes를 건드릴 수 있다.
  - Mitigation: task별 변경 파일을 제한하고, unrelated modified/deleted 파일은 되돌리지 않는다.

## 16. Mandatory Validation Criteria

모든 task와 phase completion report는 아래 항목을 명시적으로 확인한다. 확인하지 않은 항목은 완료로 표시하지 않는다.

1. 도메인 계층이 외부 프레임워크에 의존하지 않는지 확인한다.
   - `crates/cabinet-domain` 또는 domain-equivalent package가 React, Tauri, filesystem, DB driver, Penpot, browser API를 import하지 않는지 검사한다.
   - UI 디자인 적용을 위해 domain type에 CSS class, route name, visual state name을 추가하지 않는다.
2. 유스케이스가 명시적 입력과 출력을 가지는지 확인한다.
   - document save, search, graph query, canvas mutation, attachment import, backup restore usecase는 command/query DTO와 result DTO를 가진다.
   - UI event object, DOM event, Tauri invoke payload를 usecase에 직접 전달하지 않는다.
3. 외부 환경 값이 프로그램 시작 이후 암묵적으로 재조회되지 않는지 확인한다.
   - `process.env`, Tauri env, shell env, config file read가 bootstrap/composition root 바깥에 없는지 검사한다.
   - test는 env mutation이 아니라 explicit config object를 생성한다.
4. 설정 값이 프로세스 중간에 삽입되거나 변경되지 않는지 확인한다.
   - search budget, asset limit, backup path, logging mode, feature availability는 runtime 중간 setter로 바꾸지 않는다.
   - 설정 변경이 필요하면 명시적 restart/reconfigure flow를 별도 future task로 기록한다.
5. 외부 API, DB, 파일시스템, 네트워크 접근이 경계 계층에만 존재하는지 확인한다.
   - React component와 usecase가 filesystem, Tauri file picker, local store implementation을 직접 호출하지 않는다.
   - adapter/transport/infrastructure 파일에서만 외부 I/O를 수행한다.
6. 테스트 더블로 외부 의존성을 대체할 수 있는지 확인한다.
   - file picker, asset store, document repository, graph projection, backup package store, clock, id generator, logger는 fake 구현으로 교체 가능해야 한다.
   - UI test는 fake controller/transport를 주입해 keyboard와 render behavior를 검증한다.
7. 로그가 3단계 정책에 맞게 분리되어 있는지 확인한다.
   - Product Log, Field Debug Log, Development Log event name과 허용 field를 task completion report에 기록한다.
   - 문서 본문, diff hunk 원문, 파일 bytes, 원본 파일명, 절대 경로, secret은 어떤 로그에도 넣지 않는다.
8. 개발용 로그가 프로덕션 기본 동작에 포함되지 않는지 확인한다.
   - production build output, packaged app smoke, user-facing DOM text에서 `DEV`, fake fixture, debug dump가 없는지 검사한다.
   - visual evidence script 로그는 test artifact로만 남긴다.
9. 복잡한 내부 흐름이 플래그 조합이 아니라 명시적 상태 전이로 표현되는지 확인한다.
   - search overlay, save, attachment import, canvas mutation, auto arrange, restore는 state enum과 transition test를 가진다.
   - boolean 3개 이상으로 조합된 flow control이 보이면 state machine으로 바꾼다.
10. 리팩터링과 기능 변경이 가능한 한 분리되어 있는지 확인한다.
    - CSS token 정리, component extraction, presenter rename은 Tidy First 항목으로 기록한다.
    - user-facing layout, behavior, data wiring 변경은 기능 변경 항목으로 분리한다.

## 17. AGENTS.md Conflict Resolution

`AGENTS.md`와 `.tasks/plan.md`가 충돌하면 `AGENTS.md`를 우선한다. 이번 plan은 아래 기준으로 충돌을 해결한다.

- `AGENTS.md`가 현재 release scope를 macOS 개인용 로컬 데스크톱 앱으로 제한하므로, Penpot 디자인 적용 중 Web/iOS/Android, Windows/Linux release gate를 추가하지 않는다.
- `AGENTS.md`가 멀티 사용자, self-host, SaaS, 조직/RBAC UI, SSO/SCIM, 과금, 관리자 콘솔을 금지하므로, 해당 navigation item과 placeholder card를 만들지 않는다.
- `AGENTS.md`가 internal id/path/Git 용어 노출을 금지하므로, Penpot에 없는 technical detail panel을 만들지 않는다.
- `AGENTS.md`가 외부 설정 파일 최소화를 요구하므로, 디자인 적용을 위해 theme config file이나 runtime feature flag를 추가하지 않는다.
- `AGENTS.md`가 TDD와 Tidy First를 요구하므로, screenshot만 맞추고 테스트 없이 완료 처리하지 않는다.

## 18. Review Checklist

- Penpot `20260721` board id를 task와 PR description에 연결했는가.
- route 구조가 Penpot와 다른 방식으로 변형되지 않았는가.
- sidebar에 Search 메뉴가 없는가.
- 상단 global search가 모든 route에서 같은 위치와 문구로 동작하는가.
- 좌측 최근 문서가 route 이동으로 바뀌지 않는가.
- Document menu가 마지막 작업 문서를 보여주는가.
- 문서 제목이 첫 줄에서 파생되고 UI 전체에서 일관되는가.
- `.md` 파일명, document id, version id, asset id, snapshot path, Git 용어가 user-facing UI에 없는가.
- Graph가 실제 projection만 표시하고 fixture 문서를 만들지 않는가.
- Canvas auto arrange 중 toolbar가 계속 보이는가.
- Attachment add/link/unlink/preview가 실제 operation과 연결되는가.
- Backup restore가 preview와 apply를 분리하는가.
- Product/Field Debug/Development Log가 분리되어 있는가.
- Development Log가 production 기본 동작에 포함되지 않는가.
- 외부 I/O가 boundary adapter에만 있는가.
- React component가 domain rule을 재구현하지 않는가.
- TDD 순서가 지켜졌는가.
- visual evidence와 packaged smoke evidence가 현재 source fingerprint에서 생성되었는가.
- p95 300ms query/render budget 증거가 있는가.

## 19. Definition of Done

이번 plan은 다음 조건을 모두 만족해야 완료된다.

- `00 Design Direction / 20260721`의 token, typography, interaction rule이 shared shell과 CSS에 반영되었다.
- `01 Home / Unified Workspace`가 실제 Home route에 반영되었다.
- `02 Document / Focused Authoring`이 실제 Document route에 반영되었다.
- `03 Global Search / One Entry Point`가 상단 search overlay로 반영되었다.
- `04 Knowledge Map / Explore in Context`가 실제 projection 기반 Graph route에 반영되었다.
- `05 Canvas / Stable Tooling`이 실제 Canvas route에 반영되었다.
- `06 Attachments / Library and Context`가 실제 Attachments route에 반영되었다.
- `07 Backup and Restore / Guided Safety`가 실제 Backup route에 반영되었다.
- `08 Interaction Specs / Shared States`가 모든 route의 상태, keyboard, responsive, accessibility 규칙에 반영되었다.
- 모든 route에서 internal id/path/Git/file implementation detail exposure audit가 통과한다.
- 모든 route에서 주요 user-facing query/render path가 p95 300ms 목표를 충족하거나 초과 사유와 다음 remediation task가 기록되어 있다.
- macOS packaged app smoke에서 Home, Document, Global Search, Knowledge Map, Canvas, Attachments, Backup and Restore가 확인된다.
- 작업 결과가 `PROJECT.md`와 `AGENTS.md`의 현재 범위와 충돌하지 않는다.
- SaaS, 서버 호스팅, 멀티 사용자, 조직 관리자, SSO, 과금, 실시간 협업 UI를 추가하지 않았다.

## 20. Prohibited Implementation Patterns

- Penpot와 다른 menu order를 적용하지 않는다.
- sidebar Search 메뉴를 되살리지 않는다.
- global search를 단순 버튼처럼 만들지 않는다.
- route 이동 시 좌측 최근 문서를 변경하지 않는다.
- 문서 제목 입력란을 별도로 만들지 않는다.
- `.md` 파일명이나 내부 document id를 제목 대체로 표시하지 않는다.
- Graph가 없는 관계를 임의 fixture로 표시하지 않는다.
- Canvas 자동 정렬 중 toolbar를 숨기지 않는다.
- Attachment bytes를 Markdown body나 version record에 저장하지 않는다.
- restore preview 없이 restore apply를 수행하지 않는다.
- React component에서 Tauri command, filesystem, environment variable을 직접 호출하지 않는다.
- 설정 값을 runtime 중간에 재조회하거나 변경하지 않는다.
- Development Log를 production 기본 화면이나 packaged 기본 동작에 포함하지 않는다.
- 시각 차이를 "나중에 맞춘다"라고 남기고 완료 처리하지 않는다.
- "유사하게 구현"을 완료로 주장하지 않는다. Penpot `20260721`과의 대조 증거가 있어야 한다.

## 21. Task Breakdown Rules

다음 단계에서 task file을 만들 때는 이 규칙을 적용한다.

- 한 task는 기능 2~3개 단위로 제한한다.
- 한 task는 하나의 Penpot board 또는 공통 shell 일부만 대상으로 한다.
- 한 task는 실패 테스트, 최소 구현, 구조 정리, 검증 결과 기록을 모두 포함한다.
- task 파일명은 `.tasks/task001.md`, `.tasks/task002.md`처럼 3자리 zero-padding을 사용한다.
- task 생성 시 전체 task 목록을 한 번에 확정하지 않는다. 이전 task 완료 결과를 기준으로 다음 task를 만든다.
- task completion report에는 실제 실행한 명령, 실패/통과 결과, 수정 파일, 남은 mismatch, 다음 task 결정을 기록한다.
- visual evidence가 필요한 task는 Penpot board export와 app screenshot artifact path를 기록한다.
- user-facing UI 변경 task는 internal exposure audit를 포함한다.
- 설정, 로그, 상태 전이 변경 task는 해당 정책 검증 항목을 별도 checkbox로 포함한다.

## 22. Next Actions

1. Penpot `20260721` board export baseline을 생성한다.
2. `.tasks/task001.md`를 생성하고 Phase 1의 design contract와 shell failing tests를 시작한다.
3. `react_workspace_shell.ts`와 `workspace_shell_contract.ts`의 route/menu contract를 `20260721` 기준으로 정리한다.
4. Search sidebar route 제거와 global search overlay 계약을 먼저 안정화한다.
5. Home과 Document route를 먼저 적용해 공통 shell과 title/shortcut/search 규칙을 검증한다.
6. Graph, Canvas, Attachments, Backup route를 순서대로 적용한다.
7. Interaction Specs, accessibility, responsive, visual evidence, packaged smoke를 마지막 gate로 묶는다.