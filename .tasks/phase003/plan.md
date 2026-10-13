# Phase 016 Development Plan: 메뉴별 제품 기능 완성도와 통합 UI 정상화

## 0. Document Status

- 상태: `completed`
- 작성 기준일: 2026-07-20
- 완료 검증일: 2026-07-20
- 최종 재검증일: 2026-07-21
- current source fingerprint: `f26d68820f16e2a2610c616d30b6787f542e4e8b255ec5a18c4d2adf57db0723`
- current app fingerprint: `2756d39c3da77a0a497d51feb5c1fbbda0e0237e935ab69855d5e35f401be3b6`
- 제품 범위: macOS 단일 사용자 로컬 설치형 Sponzey Cabinet
- 상위 계약 우선순위: `AGENTS.md` -> `PROJECT.md` -> 이 계획 -> 현재 코드 -> 과거 task와 release evidence
- 과거 계획: `.tasks/phase001/plan.md`의 문서 기능 완성 결과와 `.tasks/phase002/plan.md`의 첨부/토폴로지 완성 결과를 보존한다.
- 계획 목적: 구현된 기능을 메뉴별로 다시 나열하는 데 그치지 않고, 사용자가 각 메뉴의 정체성과 동작을 예측할 수 있고 모든 액션이 실제 유스케이스와 영속 readback까지 연결되는 제품 경험을 완성한다.
- 완료 판단: 소스, 버튼, 정적 HTML 또는 단위 테스트만 존재한다고 완료하지 않는다. 실제 패키지 macOS 앱에서 메뉴별 핵심 흐름과 메뉴 간 왕복 흐름이 영속 데이터로 검증되어야 한다.
- 현재 플랫폼 제한: Windows/Linux native 인증과 Web/iOS/Android 제품 개발은 `deferred_future`로 유지한다.
- 현재 제품 제한: 멀티 사용자, 서버 호스팅, SaaS, 실시간 협업, 조직/RBAC UI, SSO/SCIM, 과금과 관리자 콘솔은 사용자의 명시적 요구 전까지 개발하지 않는다.
- 내부 구현 비노출: 사용자에게 Git, repository, branch, commit, 내부 document/version/asset ID, snapshot path, 절대 파일 경로를 표시하지 않는다.
- 검색 메뉴 정책: 검색은 사이드바의 독립 메뉴가 아니라 모든 메뉴에서 접근하는 전역 도구로 유지한다. 검색 결과는 별도 route로 표시할 수 있지만 주 탐색 메뉴에는 포함하지 않는다.
- 문서 메뉴 정책: 문서 메뉴는 검색 메뉴로 이동시키지 않는다. 마지막으로 작업하던 문서를 우선 복원하고, 작업 문서가 없을 때만 최근 문서 또는 문서 시작 화면을 표시한다.

## 1. Project Goal

### 1.1 최종 사용자 목표

Sponzey Cabinet을 한 번 설치한 개인 사용자는 별도 서버나 설정 파일 없이 다음 작업을 일관된 UI에서 수행해야 한다.

1. 홈에서 최근 작업, 문서 수, 첨부 수와 실제 지식 관계를 파악한다.
2. 상단 검색에서 문서 제목과 본문을 검색하고 결과 문서를 즉시 연다.
3. 문서 메뉴로 돌아오면 마지막 작업 문서를 그대로 이어서 편집한다.
4. 문서의 첫 번째 물리적 Markdown 줄을 제목으로 사용하고, 저장 뒤 모든 메뉴에서 같은 제목을 본다.
5. 문서 본문을 작성하고 preview, 링크, 백링크, 첨부, 이력, diff와 복원을 한 문서 작업 공간에서 사용한다.
6. 지식 지도에서 실제 문서 링크, 백링크, 첨부와 Canvas 관계를 탐색한다.
7. Canvas에서 문서, 첨부와 메모를 자유 배치하고 관계를 만든 뒤 재시작 후에도 그대로 확인한다.
8. 첨부 파일 메뉴에서 workspace 파일을 검색, 미리보기, 열기, 문서 연결과 연결 해제한다.
9. 백업 및 복원 메뉴에서 전체 로컬 지식 데이터를 백업하고, 검증과 확인을 거쳐 안전하게 복원한다.
10. 어떤 메뉴에서도 내부 ID, 파일명 기반 문서 제목, 원본 경로나 기술적 오류 문자열을 보지 않는다.

### 1.2 이번 계획의 핵심 결과

- 메뉴마다 하나의 명확한 목적, 대표 작업과 상태 모델을 가진다.
- 메뉴 이동 후 언어, 제목 위치, 상단 도구, 사이드바, 본문 폭과 상태 표현이 임의로 바뀌지 않는다.
- 모든 보이는 액션은 route, view state, query 또는 native command 중 하나의 명시적 경계에 연결된다.
- native command를 실행하는 액션은 진행, 성공 readback, 실패와 복구 상태를 가진다.
- 사용자-facing 식별자는 제목, 유형, 상태, 날짜와 크기이며 내부 identity는 callback과 command payload 안에만 존재한다.
- Home, Document, Graph, Canvas, Assets와 Backup이 같은 current document/version/asset projection을 표시한다.
- 정상 인덱스 상태에서 사용자-facing 검색과 조회는 p95 300ms 이내다.
- 메뉴별 단위 검증과 실제 패키지 앱의 교차 메뉴 검증이 동일한 요구사항 ID를 사용한다.

### 1.3 명시적 제외 범위

- Search를 다시 독립 사이드바 메뉴로 추가하는 작업
- 문서 본문과 별도의 수동 제목 필드
- 첨부 bytes의 binary diff와 앱 내부 파일 편집기
- 여러 Canvas 탭, 협업 Canvas와 실시간 공동 포인터
- 멀티 사용자 댓글, 승인, presence와 공유 링크
- 서버 로그인, 조직 전환, 관리자 메뉴와 과금 메뉴
- 현재 UI에 근거 없이 CRM, 플러그인 마켓, AI 메뉴를 노출하는 작업
- Windows, Linux, Web, iOS와 Android release gate

## 2. Current Development Assessment

### 2.1 확인한 구현 기준선

| 영역       | 현재 구현                                                                                | 확인된 강점                                                                                  | 이번 계획에서 해결할 문제                                                                                         |
| -------- | ------------------------------------------------------------------------------------ | --------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------ |
| 공통 셸     | Home, Document, Graph, Canvas, Assets, Backup route와 공유 사이드바/상단 검색 존재                | Search는 사이드바에서 제외되었고 공통 route 계약이 있다.                                                   | 메뉴별 독자 header와 공통 topbar가 중복되며 페이지 제목, 여백, 액션 위치를 통합 검증해야 한다.                                          |
| Home     | 최근 문서, 작업 계속하기, workspace 요약, 실제 global Graph 요약 존재                                  | 가짜 지식지도 제거와 current projection startup reconciliation이 완료되었다.                           | 모든 숫자와 최근 항목의 source/revision 일치, 빈 상태와 오류 복구, 각 카드 deep-link를 제품 계약으로 고정해야 한다.                        |
| 전역 검색    | 공통 topbar input과 검색 결과 route 존재                                                      | 검색어가 `search_documents`를 통해 내장 검색 인덱스에 연결되며 제목/본문 검색 테스트가 통과한다.                         | 검색 scope와 결과 metadata, 검색 중/빈 결과/인덱스 오류, 키보드 흐름과 query 보존을 강화해야 한다.                                    |
| 문서       | CodeMirror 편집, source/split/preview, 저장, 링크, 첨부, 이력, diff와 복원 존재                     | Phase 014에서 current/history 분리, background diff, restore guard와 package journey가 완료되었다. | 문서 메뉴 재진입, inspector 정보 구조, 저장 상태 일관성, 제목 전파와 문서 없음 흐름을 교차 메뉴 acceptance로 재검증해야 한다.                    |
| Graph    | local/global Graph, Sigma renderer, ForceAtlas2 layout, 필터, 카메라, 선택과 repair 존재       | 실제 durable projection과 safe label을 사용하고 Home/local/global이 연결되어 있다.                     | 메뉴 내 mode와 document context를 더 명확히 하고, 필터/선택/카메라 보존과 빈 상태 원인을 메뉴 이동 후에도 유지해야 한다.                       |
| Canvas   | 생성, 문서/첨부/메모 카드, 연결, 이동/크기, 자동 정렬, 이름 변경, 보관과 복구 존재                                  | focused UI 52개, domain/usecase/adapter/native 테스트와 실제 package UI smoke가 통과했다.           | 단일 `default-canvas` 의존, Canvas 선택/목록 부재, 미니맵의 실제성, toolbar 밀도와 카드 세부 편집을 단계적으로 제품화해야 한다.               |
| Assets   | 파일 선택, drag/drop, import 상태, workspace/document scope, preview/open/link/unlink 존재   | durable association, 공유 asset 보존, restart readback과 real file-dialog acceptance가 완료되었다. | 메뉴 scope 전환과 선택 유지, 검색/필터 source, 고아 asset 정책, 다중 파일 진행과 문서 context를 더 명확하게 표시해야 한다.                   |
| Backup   | backup package, manifest, cancel, restore preview/confirm, rollback/cleanup state 존재 | 전체 local data class와 복구 상태를 명시적으로 다룬다.                                                  | 백업 목록/선택 경험, 최근 백업과 보존 정책, 실제 restore 후 각 메뉴 readback을 사용자 흐름으로 강화해야 한다.                               |
| 공통 오류/로그 | stable error presenter와 Product/Field Debug/Development 정책 존재                        | 원문·경로·credential 비노출 계약이 있다.                                                            | 메뉴마다 다른 오류 문구와 retry 위치를 공통 recovery presentation으로 정렬해야 한다.                                           |
| UI 검증    | action manifest, route tests, responsive tests와 packaged smoke 존재                    | 많은 액션의 controller/native 연결이 자동 검증된다.                                                   | 현재 source 기준 메뉴별 screen inventory, screenshot, focus order와 실제 click readback을 새 evidence로 다시 생성해야 한다. |

### 2.2 최근 실행 증거

- 2026-07-21 재검증에서 제품 소스 fingerprint가 완료 기록과 일치했고 TypeScript 587개와 Rust workspace all-target 전체가 다시 통과했다.
- 같은 재검증에서 Canvas bounded render p95는 129.535ms로 병렬 회귀 부하에서도 300ms 예산을 충족했다.
- 데스크톱 TypeScript 전체 테스트 587/587이 통과했다.
- Rust workspace `--all-targets` 테스트 1,416/1,416이 격리 target에서 통과했다.
- 사용자-facing query benchmark 8/8이 통과했고 가장 느린 local Graph query p95는 4.473083ms로 300ms 예산 이내였다.
- current source로 생성한 macOS `.app`의 clean profile 최초 실행과 기존 profile 업그레이드 실행이 각각 통과했다.
- 실제 packaged UI journey는 135 actions, 61 durable readbacks, 200회 측정 p95 22ms와 오류 0건을 기록했다.
- visual evidence는 route viewport 30건, Graph/Canvas renderer 10건과 artifact 40건을 검증했다.
- accessibility evidence는 6개 route focus, 6개 keyboard journey, 6개 dialog focus restoration, 200% text zoom과 내부 정보 노출 0건을 검증했다.
- clean 및 upgraded profile의 두 번째 프로세스에서 attachment와 Canvas text restart readback을 확인했다.
- current source/app fingerprint에 결합한 final receipt는 requirement 139/139를 `Passed`로 판정했고 missing, stale, duplicate, failed, blocked와 contradictory count는 모두 0이다.

### 2.3 확인된 구조적 위험

1. `desktop_entry`가 여러 route의 orchestration을 한곳에서 담당해 메뉴별 상태가 서로 침범할 위험이 있다.
2. 같은 기능이 공통 shell, 메뉴 header와 inspector에 중복 노출되어 action 위치가 route마다 달라질 수 있다.
3. visible UI는 안전한 제목을 쓰더라도 `data-*` observation attribute에 내부 identity가 남을 수 있다.
4. 메뉴별 controller가 서로 다른 generation/stale response 규칙을 적용하면 늦은 응답이 현재 화면을 덮을 수 있다.
5. Home 요약, Search 결과와 Graph/Canvas label이 서로 다른 projection revision을 읽으면 제목 변경 후 불일치가 발생한다.
6. Canvas와 Assets의 현재 selection이 route 전환 후 무조건 초기화되면 사용자가 작업 맥락을 잃는다.
7. release evidence가 과거 fingerprint에 묶여 있어 현재 변경을 증명하지 못할 수 있다.
8. UI의 작은 글자, toolbar overflow와 keyboard focus는 viewport별로 다시 깨질 수 있다.

### 2.4 재검토에서 보강한 계획 결함

| 기존 결함                                                  | 발생 가능한 오해 또는 실패                                 | 이 계획의 해결 규칙                                                                                                                     |
| ------------------------------------------------------ | ----------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| 단계별 작업은 상세하지만 다음 단계 진입 조건이 분산되어 있었다.                   | 선행 단계의 결함을 남긴 채 후속 메뉴 구현을 시작할 수 있다.             | Section 8의 단계 게이트를 통과하기 전에는 후속 단계 기능 변경을 시작하지 않는다.                                                                              |
| 요구사항 ID와 구현 단계 및 증거의 연결 형식이 없었다.                       | 테스트 수가 많아도 어떤 사용자 요구를 증명하는지 판단할 수 없다.           | Section 8.2의 추적성 계약과 requirement-evidence record를 사용한다.                                                                         |
| 설정 원칙은 있었지만 bootstrap 외부 재조회와 mutation을 찾는 검증 절차가 약했다. | 테스트 중에는 통과하지만 실제 실행에서 숨겨진 환경 접근이 생길 수 있다.       | Section 10의 정적 경계 검사, composition test와 runtime mutation 금지 검사를 release gate에 포함한다.                                             |
| 로그 세 등급의 목적은 있었지만 예시와 등급별 거부 기준이 충분히 대칭적이지 않았다.        | 자유 텍스트 로그, 원문 query 및 path가 운영 결과물에 섞일 수 있다.    | Section 11에서 각 등급의 목적, 허용, 금지, 위치, 예시, 리뷰 기준을 모두 고정한다.                                                                          |
| 상태머신 대상만 나열하고 핵심 이벤트·가드·실패 결과가 표준화되지 않았다.              | controller boolean 조합과 부분 성공이 다시 생길 수 있다.       | Section 12의 공통 전이 계약과 핵심 machine 표를 구현 전 테스트 계약으로 사용한다.                                                                         |
| 과거 성능 명령 중 출력 marker가 불일치해도 프로세스가 성공한 사례가 있었다.         | exit code 0을 검색 성능 충족으로 잘못 해석할 수 있다.            | Phase 0에서 marker, result count, error count와 percentile을 모두 assertion하고 불일치 시 non-zero로 종료하게 한다. 기존 결과는 기준선일 뿐 합격 증거로 사용하지 않는다. |
| Canvas 여러 탭 제외와 Canvas catalog 도입의 경계가 불명확했다.          | 여러 Canvas 문서 관리와 동시에 열린 편집 탭을 같은 기능으로 오해할 수 있다. | 여러 Canvas record의 catalog/선택은 포함하고, 동시 다중 탭 편집과 협업 session은 제외한다.                                                               |
| 현재 구현 기술 이름이 제품 요구와 섞일 수 있었다.                          | 내부 계약이 현재 UI 또는 데스크톱 프레임워크에 종속될 수 있다.           | 기술 이름은 현재 adapter와 검증 대상을 식별할 때만 사용하고 domain/usecase/port 계약은 언어·프레임워크 중립적으로 정의한다.                                              |

## 3. Product Information Architecture

### 3.1 주 메뉴 정의

| 메뉴      | 정체성                                | 기본 진입 결과                                            | 대표 작업                                              | 진입 시 금지 동작                             |
| ------- | ---------------------------------- | --------------------------------------------------- | -------------------------------------------------- | -------------------------------------- |
| 홈       | 현재 개인 workspace의 시작점과 요약           | 최근 작업과 실제 지식 요약 표시                                  | 문서 이어쓰기, 새 문서, Graph/Canvas/Assets/Backup 진입       | fixture 문서/노드 표시, 저장되지 않은 숫자 추정        |
| 문서      | 마지막 작업 문서를 편집·검토하는 중심 workspace    | 마지막 authoring 문서, 그 다음 최근 문서, 없으면 문서 empty state    | 편집, 저장, preview, 링크, 첨부, 이력, diff, 복원              | 검색 route로 강제 이동, 내부 ID/파일명 노출          |
| 지식 지도   | 실제 지식 관계를 탐색하는 공간                  | workspace global Graph 또는 문서에서 진입한 local Graph      | 검색, 필터, 선택, 이웃 탐색, 문서/첨부 열기                        | decorative topology, 제목 대신 identity 표시 |
| 캔버스     | 문서·첨부·메모를 자유롭게 배치하는 작업 공간          | 마지막 사용 Canvas 또는 명확한 empty/create state             | 카드 추가, 이동, 연결, 정렬, 이름 변경, 보관                       | 자동으로 fixture Canvas 생성, 적용 버튼 숨김       |
| 첨부 파일   | workspace asset과 문서 association 관리 | workspace library 또는 문서 context가 명시된 document scope | import, preview, open, link, unlink, 필터            | unlink를 원본 삭제로 처리, path 노출             |
| 백업 및 복원 | 로컬 데이터 보호와 재해 복구                   | 최근 backup 목록과 현재 상태                                 | backup 생성, 검증, 복원 preview, confirm, cancel/recover | 검증 없는 즉시 복원, partial success를 완료로 표시   |

### 3.2 전역 도구 정의

- 검색은 공통 topbar에서 모든 메뉴에 제공한다.
- 검색 제출은 Search 결과 route를 열되 사이드바 active menu를 새로 만들지 않는다.
- Search 결과에서 문서를 열면 Document route로 이동하고 검색 query는 route history에 보존한다.
- 새 문서는 공통 primary command로 제공하되 현재 route의 dirty document guard를 우회하지 않는다.
- 저장 상태는 실제 document mutation이 있는 Document route에서만 상세 상태를 표시한다. 다른 메뉴는 workspace 전체가 저장되었다고 추정하지 않는다.
- 설정, 테마, AI는 현재 scope가 활성화되기 전까지 숨기며 비활성 placeholder로 노출하지 않는다.

### 3.3 공통 레이아웃 계약

- 모든 route는 동일한 sidebar 폭, topbar 높이, focus target와 한국어 message catalog를 사용한다.
- sidebar 순서는 `홈 -> 문서 -> 지식 지도 -> 캔버스 -> 첨부 파일 -> 백업 및 복원`으로 고정한다.
- 메뉴별 H1은 본문 상단의 동일한 baseline과 크기를 사용한다. Document의 문서 제목은 별도 거대 hero가 아니라 편집 문맥에 맞는 크기를 사용한다.
- 메뉴 전환 시 sidebar, topbar, content origin과 keyboard focus가 이동하거나 흔들리지 않는다.
- compact toolbar는 lucide 또는 현재 icon dependency의 표준 아이콘을 사용하고 낯선 아이콘에는 tooltip과 accessible name을 제공한다.
- text button은 생성, 저장, 적용, 복원 등 명확한 command에만 사용한다.
- card 안에 card를 넣지 않는다. Home 반복 항목과 file/document item만 card로 사용한다.
- 760x640부터 1440x900, 200% text zoom까지 버튼 텍스트와 control이 잘리거나 겹치지 않는다.

## 4. Architecture Direction

### 4.1 계층과 의존 방향

```text
React Route/Component
  -> Route Controller / Surface Controller
  -> Typed Client / Presenter
  -> Tauri Adapter
  -> Usecase Input/Output Port
  -> Domain

Infrastructure Adapter
  -> Repository/Search/Version/Asset/Graph/Canvas/Backup Port
```

- Domain은 React, Tauri, filesystem, environment, DB와 logger 구현에 의존하지 않는다.
- Usecase는 UI model이나 Tauri DTO를 받지 않고 명시적 command/query input과 result를 사용한다.
- React는 domain rule, title derivation, version conflict와 asset reference count를 재구현하지 않는다.
- Tauri adapter는 snake_case/camelCase mapping과 safe response validation만 담당한다.
- 파일시스템, native dialog, external open, app-data path는 infrastructure 경계에만 둔다.
- 메뉴별 controller는 stale generation을 거부하고 route dispose 후 응답을 반영하지 않는다.
- cross-menu projection 일관성은 UI에서 값을 복사해 맞추지 않고 current revision을 기준으로 writer/reconcile usecase가 보장한다.

### 4.2 메뉴별 application boundary

| 메뉴/도구    | Query                                                      | Command                                            | 주요 Port                                                     |
| -------- | ---------------------------------------------------------- | -------------------------------------------------- | ----------------------------------------------------------- |
| Home     | workspace summary, recent documents, bounded graph summary | 없음, route command만 사용                              | workspace home projection, graph projection                 |
| Search   | full-text document search                                  | 없음                                                 | search index                                                |
| Document | current document, history page, diff, links, assets        | create/update, restore, asset association mutation | document repository, version store, link/asset projection   |
| Graph    | local/global graph, freshness, preference                  | repair/reindex, preference save                    | graph projection, projection work, preference store         |
| Canvas   | canvas/current viewport, placement options                 | create/mutate/rename/archive/recover               | canvas repository, target resolver, canvas graph projection |
| Assets   | document/workspace asset page, detail, preview             | import/link/unlink/cancel/repair/open              | asset store, metadata, association, native picker/opener    |
| Backup   | backup list/manifest/status/restore preview                | create/cancel/restore/recover                      | backup package, restore store, workspace reopener           |

### 4.3 Current와 history 분리

- Home, Search, Graph와 Canvas의 문서 label은 current projection만 사용한다.
- Document history와 diff만 version history를 조회한다.
- 현재 문서 열기는 history 전체 scan을 수행하지 않는다.
- restore는 preview와 command를 분리하고 expected current version guard를 검증한다.
- restore 완료 후 title, link, search, graph와 attachment projection이 동일한 새 current version을 가리키는지 durable readback한다.

### 4.4 Tidy First 규칙

- 메뉴 공통 shell 추출, action 이름 정리와 component 이동은 동작 변경 전에 별도 review slice로 수행한다.
- route orchestration 분해와 새 기능 연결을 같은 변경에 섞지 않는다.
- CSS token 정리와 visual 변경을 분리한다.
- test fixture 이름 변경과 제품 동작 변경을 분리한다.
- dead UI 삭제는 삭제 전 action manifest와 packaged flow에서 사용되지 않음을 검증한다.

## 5. Shared UI and Navigation Contract

### 5.1 기능 요구사항

- `NAV-001`: sidebar는 Search를 제외한 여섯 주 메뉴만 표시한다.
- `NAV-002`: 활성 메뉴는 정확히 하나이며 text, icon과 accessibility state가 일치한다.
- `NAV-003`: Document 메뉴는 마지막 authoring document를 우선 복원한다.
- `NAV-004`: dirty document에서 다른 메뉴로 이동하면 저장, 버리기, 취소 선택을 제공한다.
- `NAV-005`: 이동이 취소되면 target route의 query를 시작하지 않는다.
- `NAV-006`: 전역 검색 query 제출은 Search 결과 route를 열고 원래 메뉴 상태를 파괴하지 않는다.
- `NAV-007`: Search 결과 문서를 닫거나 뒤로 이동하면 직전 query와 result scroll을 복원한다.
- `NAV-008`: menu change 후 main focus target으로 이동하고 modal focus restoration을 보장한다.
- `NAV-009`: route state에는 사용자 맥락 identity만 유지하고 raw path와 snapshot identity를 넣지 않는다.
- `NAV-010`: route transition 중 이전 route의 늦은 query가 새 route 화면을 덮지 않는다.

### 5.2 공통 상태머신

```text
Stable(route)
  -- Navigate(target, clean) --> Loading(target)
  -- Navigate(target, dirty) --> AwaitingDirtyDecision

AwaitingDirtyDecision
  -- Save --> SavingBeforeNavigate
  -- Discard --> Loading(target)
  -- Cancel --> Stable(origin)

SavingBeforeNavigate
  -- SaveVerified --> Loading(target)
  -- SaveFailed --> NavigationBlocked

Loading(target)
  -- RouteReady --> Stable(target)
  -- RouteFailed --> Failed(target)
  -- NewNavigate --> Loading(newTarget), prior generation invalidated
```

- 상태와 pending target을 boolean 조합으로 표현하지 않는다.
- `RouteReady`는 heading과 required initial query가 모두 준비된 뒤 발생한다.
- route 전이 Product Log는 route kind, outcome, duration만 기록하고 query 원문과 identity를 기록하지 않는다.

### 5.3 공통 검증

- 각 주 메뉴에서 다른 모든 메뉴로 이동하는 route matrix test를 작성한다.
- dirty save 성공/실패/버리기/취소의 전이를 테스트한다.
- 20회 빠른 메뉴 전환에서 stale response가 반영되지 않는지 fake delayed client로 검증한다.
- keyboard-only sidebar와 topbar traversal을 검증한다.
- active menu, H1, document title과 focus target의 조합을 route별 screenshot/DOM contract로 검증한다.

## 6. Menu Feature Specification

## 6.1 홈 메뉴

### 목적

홈은 마케팅 화면이 아니라 현재 local workspace의 사실 기반 시작점이다. 사용자는 마지막 작업을 이어가고, 최근 문서와 현재 지식 규모를 확인하며, 주요 작업 공간으로 한 번에 이동한다.

### 상세 기능

- `HOME-001`: 마지막 작업 문서를 `계속 작업하기`에 표시하고 문서 제목, 마지막 수정 시각과 안전한 위치 label을 제공한다.
- `HOME-002`: 최근 문서는 bounded current projection에서 최신순으로 제공하고 존재하지 않는 문서를 표시하지 않는다.
- `HOME-003`: 최근 문서 제목은 첫 번째 Markdown line 파생 current title을 사용한다.
- `HOME-004`: 문서 수, 첨부 수, Canvas 수와 최근 backup 상태는 서로 다른 store를 UI에서 직접 세지 않고 workspace summary query에서 제공한다.
- `HOME-005`: `내 지식 지도`는 bounded global Graph projection의 실제 node/edge만 표시한다.
- `HOME-006`: Home Graph는 최대 표시 node 수와 edge 수를 제한하고 full Graph 메뉴로 이동하는 명확한 action을 제공한다.
- `HOME-007`: Graph projection이 loading, empty, stale, failed 또는 repairing이면 각각 다른 상태와 action을 표시한다.
- `HOME-008`: 문서가 0개면 새 문서 만들기를 primary action으로 제공하고 가짜 최근 문서와 가짜 node를 생성하지 않는다.
- `HOME-009`: 최근 문서 click은 정확한 document identity callback을 사용하되 identity를 visible text로 표시하지 않는다.
- `HOME-010`: 모든 요약은 같은 workspace와 current revision 관점에서 생성되며 삭제된 문서는 startup reconciliation 후 사라진다.

### UI 구조

- 첫 행: 짧은 인사와 `새 문서` primary command.
- 주 열: 계속 작업하기, 최근 문서, workspace 현황.
- 보조 열: 내 지식 지도 요약, 최근 backup/오늘 상태.
- `문서 모두 보기`, `전체 지식 지도`, `Canvas 열기`, `첨부 파일`, `백업`은 각 메뉴 route action이다.
- Home에 기능 설명용 prose나 제품 홍보 hero를 추가하지 않는다.

### 데이터와 오류 계약

- Home query result는 `workspaceId`, display-safe recent documents, counts, projection freshness와 partial failure를 가진다.
- 일부 projection만 실패하면 전체 Home을 실패시키지 않고 해당 section만 `Degraded`로 표시한다.
- Product Log: `workspace_home.loaded`, `workspace_home.degraded`, `workspace_home.failed`; count와 duration만 기록한다.
- Field Debug Log: 명시적 활성화 시 projection kind, freshness status와 candidate count만 기록한다.

### 완료 기준

- empty/one/many/deleted/corrupt fixture에서 truthful Home을 표시한다.
- Home의 모든 document action이 현재 존재하는 문서만 연다.
- 제목 변경 후 저장하고 Home으로 이동하면 새 제목이 표시된다.
- 10,000 current document profile에서도 bounded query/render 합산 p95가 300ms 이내다.

## 6.2 전역 검색과 검색 결과

### 목적

검색은 어느 메뉴에서든 문서로 빠르게 이동하는 전역 도구다. 독립적인 정보 구조 메뉴가 아니라 command/search surface다.

### 상세 기능

- `SEARCH-001`: topbar search input은 버튼처럼 동작하지 않고 입력, submit, clear가 가능한 form control이어야 한다.
- `SEARCH-002`: 공백 query는 native search를 호출하지 않고 현재 route를 유지한다.
- `SEARCH-003`: 기본 범위는 현재 문서 제목과 본문이다.
- `SEARCH-004`: 태그와 첨부 metadata 검색은 실제 index writer와 contract가 구현된 뒤에만 UI 문구에 포함한다.
- `SEARCH-005`: attachment bytes/OCR 검색은 현재 범위에서 지원한다고 표시하지 않는다.
- `SEARCH-006`: 결과는 relevance 순서, 문서 제목, 짧은 본문 snippet과 안전한 위치 label을 표시한다.
- `SEARCH-007`: 파일명, path, document ID를 문서 제목 대체값으로 표시하지 않는다.
- `SEARCH-008`: loading, no result, index unavailable, corrupt index와 retry 상태를 구분한다.
- `SEARCH-009`: query generation guard로 오래 걸린 이전 검색 결과를 폐기한다.
- `SEARCH-010`: Enter는 검색을 실행하고 Escape는 query 또는 결과 상태를 단계적으로 닫는다.
- `SEARCH-011`: 결과에서 문서를 열고 다시 검색 결과로 돌아오면 query와 선택 위치를 복원한다.
- `SEARCH-012`: 검색 결과 pagination 또는 bounded limit을 적용하며 전체 index를 UI 메모리에 올리지 않는다.

### 검색 상태머신

```text
Idle -> Editing -> Searching -> Ready | Empty | Failed
Ready -- QueryChanged --> Editing
Failed -- Retry --> Searching
Searching -- NewQuery --> Searching(new generation)
Ready -- OpenResult --> NavigatingToDocument
```

### 완료 기준

- 제목에만, 본문에만, 한글/Unicode에만 존재하는 query가 정확히 검색된다.
- 삭제된 문서와 과거 version 본문은 current 검색 결과에 나타나지 않는다.
- 동일 제목 문서는 snippet과 안전한 위치 label로 구분하되 내부 identity를 표시하지 않는다.
- 10,000 document/표준 본문 fixture에서 native+render p95 300ms 이내다.

## 6.3 문서 메뉴

### 목적

문서 메뉴는 Cabinet의 중심 작업 공간이다. 별도의 검색 홈이 아니라 현재 작업 문서를 작성하고 검토하며 파일과 관계, 이력을 관리한다.

### 진입과 문서 선택

- `DOC-001`: 메뉴 click 시 session의 마지막 authoring document를 먼저 연다.
- `DOC-002`: 마지막 문서가 삭제되었으면 recent current document를 연다.
- `DOC-003`: current document가 없으면 새 문서 생성 action을 가진 empty state를 표시한다.
- `DOC-004`: 문서 선택은 내부 identity callback으로 수행하고 사용자에게 identity 또는 Markdown filename을 표시하지 않는다.
- `DOC-005`: sidebar 최근 문서와 Home 최근 문서는 같은 current title projection을 사용한다.

### 작성과 제목

- `DOC-006`: CodeMirror source, split과 preview mode를 제공한다.
- `DOC-007`: 첫 번째 물리적 Markdown line을 제목으로 파생한다. heading marker를 제거하고 빈 첫 줄은 `제목 없는 문서`로 표시한다.
- `DOC-008`: 별도 제목 input을 추가하지 않는다.
- `DOC-009`: 수동 저장, Command+S와 800ms autosave가 동일한 guarded save usecase를 사용한다.
- `DOC-010`: 저장 상태는 `Clean`, `Dirty`, `Saving`, `Saved`, `Failed`, `Conflict`, `RecoveryRequired`로 명시한다.
- `DOC-011`: 저장 성공은 native response가 아니라 current document durable readback이 같은 version/body/title임을 확인한 뒤 표시한다.
- `DOC-012`: 저장 중 새 편집은 하나의 후속 저장으로 합치고 body를 잃지 않는다.

### Markdown preview와 링크

- `DOC-013`: heading, paragraph, list, code, quote, table, task list와 link를 안전한 renderer로 표시한다.
- `DOC-014`: raw HTML/script 실행을 허용하지 않는다.
- `DOC-015`: Wikilink와 Markdown document link는 current title resolver를 사용한다.
- `DOC-016`: link overview는 outgoing, incoming/backlink, unresolved와 external을 구분한다.
- `DOC-017`: linked document click은 exact document를 열고 local Graph는 해당 문서를 center로 연다.
- `DOC-018`: link projection stale/failed 상태와 repair action을 inspector에서 표시한다.

### 첨부 inspector

- `DOC-019`: 문서에서 file picker와 drag/drop으로 첨부한다.
- `DOC-020`: 파일별 validation/staging/storing/associating/readback 상태와 partial success를 표시한다.
- `DOC-021`: 현재 문서 첨부 목록, detail, bounded preview, 외부 앱 열기와 unlink를 제공한다.
- `DOC-022`: 기존 workspace asset을 검색해 현재 문서에 연결한다.
- `DOC-023`: unlink는 association만 제거하고 shared asset 원본을 삭제하지 않는다.
- `DOC-024`: attachment mutation은 문서 revision을 생성하고 history/diff/restore에 포함한다.

### 이력, diff와 복원 inspector

- `DOC-025`: current query와 history page query를 분리한다.
- `DOC-026`: history는 cursor pagination과 windowing을 제공한다.
- `DOC-027`: 사용자는 current 대 version과 version 대 version 비교 대상을 명시적으로 선택한다.
- `DOC-028`: diff는 sequence diff를 사용해 한 줄 삽입 이후의 동일 줄을 변경으로 오인하지 않는다.
- `DOC-029`: 큰 diff는 background operation으로 실행하고 progress, cancel, expiry와 retry를 제공한다.
- `DOC-030`: restore preview는 본문 line diff, 파생 제목 변화와 attachment association summary를 표시한다.
- `DOC-031`: restore command는 preview 당시 expected current version을 검증한다.
- `DOC-032`: restore는 과거 snapshot을 덮어쓰지 않고 새 version을 append한다.
- `DOC-033`: restore 완료는 본문, title, links, search, Graph와 attachments durable readback 후에만 표시한다.
- `DOC-034`: conflict와 `RecoveryRequired`는 일반 실패와 구분하며 재개 가능한 operation identity를 내부적으로 유지한다.

### 문서 UI 구조

- 상단: 안전한 문서 제목, 저장 상태, mode segmented control, 저장 command.
- 중앙: CodeMirror와 preview. split mode에서도 inspector가 중첩 card가 되지 않게 고정 폭을 사용한다.
- inspector tabs: `관계`, `첨부`, `이력`의 순서를 고정한다.
- 내부 filename, current version ID, history version ID와 snapshot path는 표시하지 않는다.
- empty/loading/failure는 editor 위에 겹치는 spinner가 아니라 명확한 surface state로 표시한다.

### 완료 기준

- 생성 -> 첫 줄 변경 -> 저장 -> 메뉴 이동 -> 문서 메뉴 복귀 -> 같은 body/title 재열기가 통과한다.
- 첨부 -> history -> diff -> restore preview -> restore -> restart readback이 통과한다.
- 문서 제목 변경 후 Home/Search/Graph/Canvas/Assets 연결 문서 label이 모두 새 제목으로 수렴한다.
- 내부 identity/path/Git 용어 exposure audit가 0건이다.

## 6.4 지식 지도 메뉴

### 목적

지식 지도는 문서 관계를 실제 current projection으로 탐색하는 공간이다. Obsidian과 유사한 local/global 탐색 감각을 유지하되 Cabinet의 차분하고 업무 중심적인 시각 언어를 사용한다.

### 상세 기능

- `GRAPH-001`: global mode는 workspace의 bounded topology를 표시한다.
- `GRAPH-002`: local mode는 center document와 depth/direction을 명시한다.
- `GRAPH-003`: Graph 메뉴 직접 진입은 global mode, Document에서 진입은 local mode를 사용한다.
- `GRAPH-004`: local/global segmented control은 mode 변경 후 올바른 native query를 호출한다.
- `GRAPH-005`: node kind는 document, attachment, unresolved link와 external link를 구분한다.
- `GRAPH-006`: edge kind는 document link, attachment reference, external reference와 Canvas relation을 구분한다.
- `GRAPH-007`: node label은 current title/file display metadata를 사용하고 내부 identity를 fallback으로 사용하지 않는다.
- `GRAPH-008`: search/filter는 safe label과 breadcrumb만 검색하고 identity를 검색하지 않는다.
- `GRAPH-009`: unresolved/assets/external visibility를 별도 toggle로 제공한다.
- `GRAPH-010`: global Graph는 cursor page를 progressive append하고 session cap을 넘으면 기존 graph를 보존한다.
- `GRAPH-011`: selection은 node summary, 관계 수와 open action을 제공한다.
- `GRAPH-012`: document/attachment node는 정확한 메뉴로 이동하고 unresolved/external은 지원되는 action만 제공한다.
- `GRAPH-013`: pan, wheel zoom, fit, reset layout, pause/resume와 drag pinning을 제공한다.
- `GRAPH-014`: camera와 filter preference는 시작 시 한 번 주입된 local preference store로 저장하고 숨겨진 global state를 사용하지 않는다.
- `GRAPH-015`: stale, repairing, failed와 empty 원인을 마지막 유효 graph 위에 안전하게 표시한다.
- `GRAPH-016`: repair는 projection operation 상태머신과 bounded retry를 사용한다.
- `GRAPH-017`: DOM semantic list와 roving focus로 canvas renderer를 사용하지 못하는 사용자를 지원한다.

### 상태머신

```text
Idle -> Loading -> Ready | Empty | Stale | Failed
Stale -> RepairRequested -> Repairing -> Reloading -> Ready | Failed
Ready -> LoadingNextPage -> Ready | PageLimitReached | FailedWithLastValidData
Ready -> RendererStarting -> RendererReady -> Paused | Disposed
```

### 완료 기준

- real document save로 생성한 Wikilink/Markdown link가 local/global Graph에 표시된다.
- 첨부 link/unlink와 Canvas connect/remove가 Graph edge에 반영된다.
- 문서 첫 줄 제목 변경 후 node label이 새 제목으로 바뀐다.
- 1k/2k, 5k/10k와 10k/20k node/edge profile에서 예산을 측정하고 interactive input을 막지 않는다.
- nonblank canvas pixel, framing, control overlap과 semantic fallback을 viewport별로 검증한다.

## 6.5 캔버스 메뉴

### 목적

Canvas는 문서와 파일을 자유 배치해 생각을 구조화하는 AFFiNE/Obsidian Canvas형 작업 공간이다. Graph와 달리 사용자가 위치와 연결을 직접 편집한다.

### Canvas 선택과 생명주기

- `CANVAS-001`: 단일 hard-coded `default-canvas`를 사용자-facing 개념으로 노출하지 않는다.
- `CANVAS-002`: 첫 단계에서는 마지막 사용 Canvas를 열고, 없으면 create empty state를 표시한다.
- `CANVAS-003`: 후속 review slice에서 bounded Canvas 목록/선택 query를 추가하고 생성, 이름 변경, 보관됨 filter를 제공한다.
- `CANVAS-004`: 생성, rename과 archive는 explicit revision mutation이며 restart 후 유지된다.
- `CANVAS-005`: archived Canvas는 read-only이고 mutation control을 비활성화한다.

### 카드와 연결

- `CANVAS-006`: text, document와 attachment card를 추가한다.
- `CANVAS-007`: document/attachment placement selector는 current safe labels를 사용한다.
- `CANVAS-008`: 존재하지 않는 target은 identity 대신 `대상을 찾을 수 없음` 상태로 표시한다.
- `CANVAS-009`: card click은 최대 두 node를 선택하고 connect command는 두 node가 선택된 경우만 활성화한다.
- `CANVAS-010`: edge 선택과 remove는 node selection과 충돌하지 않는다.
- `CANVAS-011`: node remove는 연결 edge를 cascade 처리하되 usecase에서 검증한다.
- `CANVAS-012`: document/attachment card open은 정확한 Document/Assets route로 이동한다.
- `CANVAS-013`: text card 본문 편집은 별도 bounded edit command와 revision guard를 추가한 뒤에만 활성화한다.
- `CANVAS-014`: edge label/color/group은 domain/schema와 migration을 먼저 정의한 후 별도 후속 slice로 구현한다.

### 공간 조작

- `CANVAS-015`: drag와 resize는 zoom scale을 반영하고 pointer end에서 bounded geometry mutation을 생성한다.
- `CANVAS-016`: rapid geometry mutation은 queue에서 순차 처리하고 conflict 발생 시 후속 mutation을 중단한다.
- `CANVAS-017`: pan/zoom은 debounce한 viewport mutation으로 저장하며 route dispose 뒤 dispatch하지 않는다.
- `CANVAS-018`: auto arrange는 preview에서 durable state를 변경하지 않는다.
- `CANVAS-019`: preview의 `배치 적용`과 `취소` 버튼은 모든 지원 viewport에서 보여야 한다.
- `CANVAS-020`: apply는 preview base revision을 guard로 사용하고 conflict 시 최신 상태 reload를 요구한다.
- `CANVAS-021`: minimap은 실제 viewport/node bounds를 반영하기 전까지 decorative marker를 표시하지 않는다.
- `CANVAS-022`: viewport는 최대 node/edge DOM limit과 overscan을 사용한다.

### 오류와 복구

- `CANVAS-023`: missing canvas, version conflict, corrupt projection, recovery required와 archived를 분리한다.
- `CANVAS-024`: recovery는 latest valid revision을 선택하고 Product Log에 identity와 error code만 기록한다.
- `CANVAS-025`: Canvas relation projection이 손상되면 startup recovery가 text-only edge를 relation budget에 포함하지 않고 재생성한다.

### 완료 기준

- 생성 -> 카드 세 종류 추가 -> 두 카드 연결 -> 이동/resize -> auto arrange preview/apply -> rename -> restart readback을 실제 Tauri UI에서 검증한다.
- connect/remove/archive가 local/global Graph relation과 일치한다.
- 2,000 node/4,000 edge viewport projection과 React preparation p95가 300ms 이내다.
- 760px viewport와 200% text zoom에서 toolbar action clipping이 0건이다.

## 6.6 첨부 파일 메뉴

### 목적

첨부 파일 메뉴는 문서 부속 패널이 아니라 workspace asset의 별도 생명주기를 관리한다. 문서 scope와 전체 보관함 scope를 명확히 구분한다.

### 상세 기능

- `ASSET-001`: 메뉴 직접 진입은 workspace scope를 사용한다.
- `ASSET-002`: Document에서 진입하면 현재 document scope와 `전체 보관함` 전환 action을 표시한다.
- `ASSET-003`: scope, query, media filter와 selection을 명시적 surface state로 관리한다.
- `ASSET-004`: workspace asset page는 cursor pagination과 중복 제거를 사용한다.
- `ASSET-005`: 검색은 현재 loaded page의 UI filter인지 durable metadata query인지 UI 문구와 contract에서 구분한다.
- `ASSET-006`: 제품 검색으로 표시하려면 filename/display metadata index와 pagination을 native query에 구현한다.
- `ASSET-007`: import는 native file picker와 opaque selection handle을 사용한다.
- `ASSET-008`: drag/drop event는 raw path를 webview에 전달하지 않는다.
- `ASSET-009`: 파일별 `Selected -> Validating -> Staging -> Storing -> Associating -> Completed` 상태를 표시한다.
- `ASSET-010`: failed/cancelled/recovery required와 partial success를 구분한다.
- `ASSET-011`: import 완료는 document association과 current attachment projection readback 뒤에 표시한다.
- `ASSET-012`: preview는 bounded text/image/PDF capability에 따라 available/unsupported/failed를 표시한다.
- `ASSET-013`: external open은 native adapter만 사용하고 경로를 UI와 Product Log에 기록하지 않는다.
- `ASSET-014`: detail은 media type, size, availability, reference count와 linked documents의 안전한 제목을 표시한다.
- `ASSET-015`: link existing은 document current revision guard를 사용한다.
- `ASSET-016`: unlink confirmation은 현재 document association만 제거함을 명확히 설명한다.
- `ASSET-017`: 다른 문서나 Canvas 참조가 남은 asset 원본을 삭제하지 않는다.
- `ASSET-018`: 실제 원본 삭제/trash는 reference preflight와 별도 state machine이 정의되기 전까지 UI에 노출하지 않는다.

### 완료 기준

- picker cancel과 operation cancel이 다른 상태로 표시된다.
- 다중 파일에서 한 파일 실패가 다른 완료 파일을 숨기지 않는다.
- import/link/unlink 후 Document, Assets, history/diff와 Graph가 같은 association을 표시한다.
- 앱 재시작 뒤 첨부와 reference count가 유지된다.
- visible markup과 로그에 raw path, object hash와 internal asset ID가 없다.

## 6.7 백업 및 복원 메뉴

### 목적

백업 및 복원은 사용자가 로컬 데이터의 소유권과 복구 가능성을 확인하는 데이터 보호 메뉴다.

### 상세 기능

- `BACKUP-001`: 문서 current/history, assets metadata/object, Canvas와 필요한 projection metadata를 backup manifest에 포함한다.
- `BACKUP-002`: backup 생성은 operation progress와 cancel을 제공한다.
- `BACKUP-003`: backup 완료는 manifest durable readback과 package integrity 검증 후에 표시한다.
- `BACKUP-004`: 최근 backup 목록을 bounded query로 제공하고 생성 시각, 항목 수와 크기를 표시한다.
- `BACKUP-005`: backup 선택과 restore preview를 분리한다.
- `BACKUP-006`: restore preview는 data class, compatibility, required migration, missing/corrupt object와 예상 영향을 표시한다.
- `BACKUP-007`: confirm 전에는 workspace current를 변경하지 않는다.
- `BACKUP-008`: restore는 `Validating -> Staging -> Applying -> Verifying -> Reopening -> Completed` 상태를 사용한다.
- `BACKUP-009`: cancel 가능 상태와 cancel 불가능 commit 상태를 명확히 구분한다.
- `BACKUP-010`: reopen 실패 시 rollback 또는 cleanup required를 표시하고 성공으로 처리하지 않는다.
- `BACKUP-011`: restore 완료 후 Home, Document, Search, Graph, Canvas와 Assets readback을 검증한다.
- `BACKUP-012`: backup package 경로, 내부 manifest path와 원본 파일명은 UI/로그에 표시하지 않는다.
- `BACKUP-013`: install-once 기본 backup directory는 platform path adapter가 정하고 설정 파일 편집을 요구하지 않는다.

### 상태머신

```text
Idle -> Creating -> Ready | Failed | Cancelled
Ready -> Previewing -> AwaitingConfirmation | Failed
AwaitingConfirmation -> Applying | Ready(cancel)
Applying -> Verifying -> Reopening -> Completed
Applying/Verifying/Reopening -> RolledBack | CleanupRequired | Failed
CleanupRequired -> Recovering -> Completed | CleanupRequired
```

### 완료 기준

- clean profile에서 backup 생성, manifest 조회, preview 취소, confirm restore와 restart readback이 통과한다.
- restore 전후 문서 body/title/history, attachment bytes/reference, Canvas revision과 Graph relation이 일치한다.
- 중간 실패 injection에서 partial workspace를 정상으로 열지 않는다.

## 7. Implementation Phases

## Phase 0. 현재 메뉴 기준선과 실패 재현

- Goal: 현재 source와 실제 app의 메뉴별 기능을 사실 기반 inventory로 고정하고 오래된 completion evidence를 재사용하지 않는다.
- Scope: 여섯 메뉴, Search route, 공통 shell, 메뉴 간 왕복, 현재 action manifests.
- Required Changes:
  - 모든 visible `data-action`을 메뉴, callback, controller, boundary, native command와 readback으로 매핑한다.
  - 각 메뉴의 Ready/Empty/Loading/Failed/Recovery 상태 fixture를 생성한다.
  - 사용자 보고 가능성이 높은 재현 흐름을 packaged app failing journey로 고정한다.
  - current source fingerprint와 실제 app build fingerprint를 baseline evidence에 기록한다.
  - 검색 benchmark가 marker/result/error assertion 실패를 non-zero exit로 반환하도록 먼저 검증한다.
- Architecture Notes: audit와 fixture는 제품 domain에 import하지 않고 test/release 경계에 둔다.
- TDD Requirements: missing callback, fake action, stale identity와 hidden internal ID가 검출되는 RED fixture를 먼저 작성한다.
- Configuration Rules: clean profile은 임시 app-data root를 composition root에 한 번 전달한다.
- Logging Rules: Development Log만 사용하며 사용자 원문과 경로를 evidence에 기록하지 않는다.
- State Management: route와 surface state 목록을 고정하고 알 수 없는 상태를 Ready로 fallback하지 않는다.
- Validation: action coverage, route matrix, current UI screenshot, keyboard focus와 exposure audit.
- Done Criteria: 모든 visible control의 실제 target과 durability가 문서화되고 unsupported control은 숨겨진다.
- Risks: static markup이 실제 native command 성공으로 오인될 수 있으므로 packaged journey를 exit gate로 사용한다.

## Phase 1. 공통 셸, 메뉴 정체성과 전역 검색

- Goal: 모든 메뉴가 동일한 shell과 navigation semantics를 사용하고 Search를 전역 도구로 완성한다.
- Scope: sidebar, topbar, route controller, dirty navigation guard, search route/history.
- Required Changes:
  - 공통 page header와 menu context contract를 정의한다.
  - Document resume target과 Search return context를 route state로 분리한다.
  - stale route generation cancellation과 focus handoff를 통합한다.
  - search loading/empty/failure/pagination presentation을 완성한다.
- Architecture Notes: route controller는 surface client를 직접 구현하지 않고 typed navigation intent만 조정한다.
- TDD Requirements: `NAV-001`~`NAV-010`, `SEARCH-001`~`SEARCH-012`를 controller/render/package 순서로 작성한다.
- Configuration Rules: search limit와 debounce는 bootstrap policy object로 전달하고 component 내부 환경 조회를 금지한다.
- Logging Rules: Product Log는 route/search outcome과 duration만 기록하며 query 원문은 금지한다.
- State Management: Section 5.2와 Search 상태머신을 명시적 transition으로 구현한다.
- Validation: 모든 메뉴 왕복, dirty guard, 20회 rapid navigation, keyboard-only search와 result reopen.
- Done Criteria: Search sidebar 항목 없이 어느 메뉴에서나 검색하고 결과 문서를 연 뒤 작업 맥락을 복원한다.
- Risks: shell 리팩터링이 전 route를 동시에 깨뜨릴 수 있으므로 Tidy First와 route별 review slice를 사용한다.

## Phase 2. Home과 Document 진입 경험 정상화

- Goal: Home 요약과 Document resume가 같은 current source를 사용하고 사용자가 시작점을 잃지 않게 한다.
- Scope: Home sections, document menu target, recent/continue actions, document empty state.
- Required Changes:
  - workspace summary DTO와 partial degradation contract를 검증한다.
  - Home recent/continue와 sidebar shortcut의 source를 current projection으로 통일한다.
  - 삭제된 last document fallback을 구현한다.
  - 제목 변경 직후 Home/Document title convergence를 검증한다.
- Architecture Notes: Home은 repository들을 React에서 조합하지 않고 workspace-home usecase output을 소비한다.
- TDD Requirements: zero/one/many/deleted/corrupt document fixture와 current title change를 먼저 실패시킨다.
- Configuration Rules: recent limit와 Graph summary limit는 immutable policy로 주입한다.
- Logging Rules: section partial failure를 안정적 projection kind/error code로 기록한다.
- State Management: Home `Loading/Ready/Empty/Degraded/Failed`, Document target `Resolving/Ready/Empty/Failed`를 분리한다.
- Validation: Home -> Document -> 다른 메뉴 -> Document, Home -> recent document, deleted last target flow.
- Done Criteria: 존재하지 않는 문서가 한 건도 보이지 않고 문서 메뉴가 Search로 이동하지 않는다.
- Risks: old projection과 actual current store가 불일치할 수 있으므로 startup reconcile과 query source를 함께 검증한다.

## Phase 3. 문서 작업 공간 세부 기능 통합

- Goal: 작성, preview, 관계, 첨부, 이력, diff와 복원을 하나의 일관된 document workspace로 완성한다.
- Scope: `DOC-006`~`DOC-034`, inspector tabs, save/readback, attachment/version integration.
- Required Changes:
  - save 상태와 durable readback을 단일 authoring controller contract로 정리한다.
  - inspector tab별 query lifecycle과 stale generation을 분리한다.
  - attachment-only revision과 diff/restore summary를 UI에 연결한다.
  - large diff background operation과 restore recovery presentation을 검증한다.
  - 문서의 filename/internal identity 표시를 전부 제거한다.
- Architecture Notes: title derivation, diff와 restore guard는 usecase/domain에 유지하고 React는 output을 표시한다.
- TDD Requirements: body edit during save, stale metadata, link repair, attachment partial failure, restore conflict/recovery를 먼저 작성한다.
- Configuration Rules: autosave delay, body limit, history page와 diff window limit을 policy로 주입한다.
- Logging Rules: body, title, filename, diff hunk와 asset content를 어떤 log에도 기록하지 않는다.
- State Management: authoring, attachment operation, diff operation과 restore operation을 서로 다른 machine으로 유지한다.
- Validation: 문서 end-to-end journey와 restart, internal exposure, 200% zoom/keyboard workflow.
- Done Criteria: Section 6.3의 모든 사용자 흐름이 package UI와 durable readback에서 통과한다.
- Risks: 여러 operation이 같은 inspector에서 동시에 실행될 수 있으므로 operation identity와 UI busy scope를 분리한다.

## Phase 4. 지식 지도 탐색 경험 완성

- Goal: local/global topology의 의미, 필터, 선택, 카메라와 복구를 일관된 Graph 메뉴로 제공한다.
- Scope: `GRAPH-001`~`GRAPH-017`, document local graph, Home summary deep-link.
- Required Changes:
  - direct Graph entry와 Document-origin local entry의 mode contract를 고정한다.
  - safe display projection과 node action capability를 검증한다.
  - filter/camera preference load/save와 route return 복원을 완성한다.
  - stale/repair/next-page renderer orchestration을 정리한다.
- Architecture Notes: Sigma와 ForceAtlas2는 renderer/layout adapter 뒤에 두고 graph domain에 import하지 않는다.
- TDD Requirements: actual save/link/attachment/Canvas projection fixture와 malformed safe-display response를 먼저 실패시킨다.
- Configuration Rules: node/edge/page/session/layout budget을 bootstrap policy로 전달한다.
- Logging Rules: node label, document title, query text와 URL 원문을 기록하지 않는다.
- State Management: query, repair, pagination과 renderer lifecycle machine을 분리한다.
- Validation: local/global journey, screenshot/canvas pixel, semantic list, scale and input responsiveness.
- Done Criteria: 모든 표시 node/edge가 durable current projection에서 오며 가짜 또는 내부 ID node가 없다.
- Risks: 대규모 graph가 UI thread를 막을 수 있으므로 layout worker와 bounded page를 release gate로 둔다.

## Phase 5. Canvas 작업 공간 제품화

- Goal: 현재 동작하는 Canvas mutation을 사용자가 찾고 이어서 사용할 수 있는 완전한 작업 공간으로 만든다.
- Scope: `CANVAS-001`~`CANVAS-025`, Canvas selection/list, real minimap gate, text edit design gate.
- Required Changes:
  - last Canvas resolution과 bounded Canvas catalog port를 정의한다.
  - placement selector와 current title/asset metadata readback을 정리한다.
  - toolbar를 mode/selection context에 따라 안정적으로 구성한다.
  - real minimap projection을 구현하거나 decorative minimap을 제거한다.
  - text card edit command는 domain/schema/TDD가 준비된 별도 slice로 추가한다.
- Architecture Notes: Canvas selection/catalog는 Canvas mutation aggregate와 분리하며 platform-neutral port를 사용한다.
- TDD Requirements: no canvas, multiple canvas, archived last canvas, stale target, conflict, auto-arrange preview/apply를 먼저 작성한다.
- Configuration Rules: geometry, viewport, catalog page, render limits를 immutable policies로 사용한다.
- Logging Rules: card text, document title, asset filename과 coordinates 전체 dump를 Product Log에 기록하지 않는다.
- State Management: catalog selection, Canvas lifecycle, mutation queue, viewport debounce와 arrange preview를 분리한다.
- Validation: 현재 macOS packaged UI의 create/add/connect/drag/resize/arrange/rename/restart와 Graph convergence.
- Done Criteria: 사용자가 hard-coded Canvas identity 없이 Canvas를 선택하고 모든 핵심 조작을 재시작 후 확인한다.
- Risks: catalog/schema 추가가 backup compatibility에 영향을 주므로 migration과 restore test를 같은 phase exit gate에 포함한다.

## Phase 6. 첨부 파일 메뉴와 문서 연계 완성

- Goal: document attachment와 workspace asset library를 하나의 명확한 생명주기로 연결한다.
- Scope: `ASSET-001`~`ASSET-018`, scope transition, durable metadata search decision, multi-file progress.
- Required Changes:
  - workspace/document scope query와 UI navigation을 명시한다.
  - client-side loaded-page filter와 product-wide metadata search 문구를 분리한다.
  - per-file operation, partial success, retry/cancel/repair presentation을 완성한다.
  - linked document title convergence와 reference integrity를 검증한다.
- Architecture Notes: picker, staging, object storage, metadata와 association port를 분리한다.
- TDD Requirements: cancel, invalid file, storage failure, association conflict, projection failure, shared unlink와 restart를 먼저 작성한다.
- Configuration Rules: file size/type, chunk, preview와 page limits를 bootstrap config object로 전달한다.
- Logging Rules: filename은 Product Log에서 금지하며 media class, byte range, status와 stable error만 허용한다.
- State Management: Section 6.6의 file operation machine과 surface query/mutation state를 분리한다.
- Validation: real dialog, drag/drop, link existing, preview/open/unlink, restart와 cross-menu readback.
- Done Criteria: 문서와 asset library에서 같은 asset association과 safe metadata를 표시한다.
- Risks: multi-file partial success가 문서 revision ordering을 꼬이게 할 수 있어 same-document queue를 검증한다.

## Phase 7. 백업 및 복원 운영 경험 완성

- Goal: 사용자가 전체 로컬 데이터를 신뢰성 있게 보호하고 복구할 수 있게 한다.
- Scope: `BACKUP-001`~`BACKUP-013`, backup catalog, preview, restore/reopen/rollback.
- Required Changes:
  - bounded backup catalog와 선택 state를 추가한다.
  - manifest compatibility와 preflight result를 사용자-facing presentation으로 정의한다.
  - restore 후 모든 메뉴의 current readback을 package journey에 추가한다.
  - cleanup required와 retry/cancel의 의미를 분리한다.
- Architecture Notes: package filesystem은 infrastructure에만 있고 backup/restore usecase는 port에 의존한다.
- TDD Requirements: missing/corrupt/incompatible package, staging failure, reopen failure, rollback failure를 먼저 작성한다.
- Configuration Rules: backup root와 limits는 시작 시 한 번 platform path/config에서 수신한다.
- Logging Rules: package path, document title, filename와 content를 기록하지 않는다.
- State Management: Section 6.7 상태머신을 domain/usecase에서 테스트한다.
- Validation: clean profile create/preview/cancel/confirm/restart와 failure injection.
- Done Criteria: restore 완료가 여섯 주 메뉴의 durable data convergence로 입증된다.
- Risks: restore가 현재 workspace를 교체하므로 rollback backup과 reopen 검증 없이는 release하지 않는다.

## Phase 8. 메뉴 간 통합, 접근성, 성능과 macOS 릴리스 게이트

- Goal: 각 메뉴의 독립 완료를 하나의 일관된 개인 지식 관리 제품으로 검증한다.
- Scope: cross-menu journeys, responsive UI, accessibility, performance, security, package/restart.
- Required Changes:
  - requirement-evidence matrix를 `NAV/HOME/SEARCH/DOC/GRAPH/CANVAS/ASSET/BACKUP` ID로 생성한다.
  - 모든 route의 visible action과 manifest 양방향 coverage를 검증한다.
  - 메뉴별 screenshot baseline과 visual regression을 생성한다.
  - clean profile과 existing upgraded profile을 각각 검증한다.
- Architecture Notes: release harness는 제품 동작을 우회하거나 fixture flag로 성공을 만들어서는 안 된다.
- TDD Requirements: missing evidence, stale fingerprint, failed journey와 internal exposure가 release validator를 실패시키는 테스트를 먼저 작성한다.
- Configuration Rules: development-only smoke mode는 정상 production build에서 비활성화한다.
- Logging Rules: release artifact에 count, status, duration, stable code와 fingerprint만 기록한다.
- State Management: packaged journey 자체를 명시적 state machine으로 실행하고 실패 stage를 안정적으로 보고한다.
- Validation:
  - `1440x900`, `1180x800`, `960x720`, `760x640`과 200% text zoom.
  - keyboard-only 주요 journey와 focus restoration.
  - user-facing query/render p95 300ms.
  - clean install, restart, migration, corruption recovery와 backup restore.
  - screenshot 및 Graph/Canvas pixel nonblank/overlap 검사.
- Done Criteria: 모든 requirement ID가 current source fingerprint와 연결된 Passed evidence를 가지며 실패/누락/중복이 0건이다.
- Risks: 대규모 통합 gate가 원인을 숨길 수 있으므로 메뉴별 focused receipt를 먼저 생성하고 마지막에 합친다.

### 7.1 구현 단계 진입·종료 게이트

| 단계      | 진입 조건                                        | 필수 종료 증거                                                                                                             | 실패 시 처리                                                                    |
| ------- | -------------------------------------------- | -------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------- |
| Phase 0 | 현재 source와 실행 가능한 macOS 개발 환경을 확인한다.         | visible action inventory, route별 screenshot, 실패 acceptance, source/app fingerprint, 검색 benchmark assertion 자체의 실패 검증 | 결함을 숨기는 fixture 또는 validator를 먼저 수정하고 Phase 1에 진입하지 않는다.                   |
| Phase 1 | Phase 0에서 NAV와 shell 결함이 재현된다.               | NAV 요구사항 focused test, route 전환 screenshot, action-manifest 양방향 검사, keyboard focus 결과                                | shell 회귀를 해당 review slice에서 해결하고 메뉴 기능을 동시에 변경하지 않는다.                      |
| Phase 2 | 공통 shell과 route 계약이 안정화된다.                   | HOME 요구사항과 Document resume/empty 흐름의 current-data readback                                                           | summary revision 또는 route resume가 불일치하면 projection/source를 먼저 바로잡는다.       |
| Phase 3 | Home에서 실제 문서를 열고 Document로 복귀할 수 있다.         | DOC 요구사항, save/restart, attachment/history/diff/restore journey와 제목 교차 메뉴 수렴                                         | command 성공만 있고 durable readback이 없으면 미완료로 처리한다.                            |
| Phase 4 | document current/link projection이 안정화된다.     | GRAPH 요구사항, local/global 전환, semantic list, renderer nonblank와 문서 deep-link                                          | projection과 renderer 중 하나만 성공하면 미완료로 처리한다.                                 |
| Phase 5 | Graph가 실제 문서와 asset relation을 제공한다.          | CANVAS 요구사항, catalog 선택, mutation/arrange preview/apply, restart와 Graph convergence                                  | preview가 저장을 변경하거나 toolbar action이 숨으면 단계 실패로 처리한다.                        |
| Phase 6 | Canvas association과 document context가 안정화된다. | ASSET 요구사항, picker/drop, link/unlink, shared reference, restart와 orphan recovery                                     | 부분 association 또는 다른 참조의 원본 삭제가 있으면 release를 중단한다.                         |
| Phase 7 | 문서·Graph·Canvas·Asset 데이터 생명주기가 검증된다.        | BACKUP 요구사항, package preflight, cancel/confirm, rollback/reopen과 여섯 메뉴 readback                                      | rollback/reopen 검증이 없으면 복원 기능을 완료로 표시하지 않는다.                               |
| Phase 8 | Phase 0~7의 현재 fingerprint 증거가 모두 존재한다.       | 전체 requirement-evidence matrix, package/restart, 접근성, viewport, 보안, p95 결과                                           | stale, missing, duplicate 또는 contradictory evidence가 하나라도 있으면 완료 선언을 거부한다. |

### 7.2 요구사항 추적성과 증거 계약

| 요구사항 집합                   | 주 구현 단계   | 필수 증거 종류                                              | 대표 교차 검증                                       |
| ------------------------- | --------- | ----------------------------------------------------- | ---------------------------------------------- |
| `NAV-001`~`NAV-010`       | Phase 0~1 | route/controller test, screenshot, focus receipt      | 모든 메뉴에서 동일 sidebar/topbar와 active item 1개      |
| `HOME-001`~`HOME-010`     | Phase 2   | usecase/controller test, current projection readback  | 문서 제목 변경·삭제 후 Home 즉시 수렴                       |
| `SEARCH-001`~`SEARCH-012` | Phase 0~1 | search contract, native index test, benchmark receipt | title/body query, 결과 열기, query history 복귀      |
| `DOC-001`~`DOC-034`       | Phase 2~3 | domain/usecase/adapter/UI/package/restart             | 첫 줄 제목, save, attachment, history/diff/restore |
| `GRAPH-001`~`GRAPH-017`   | Phase 4   | projection contract, renderer pixel, semantic list    | local/global, 문서·asset deep-link, 삭제 수렴        |
| `CANVAS-001`~`CANVAS-025` | Phase 5   | geometry/state/usecase/UI/package/restart             | preview/apply 분리, catalog, Graph relation 수렴   |
| `ASSET-001`~`ASSET-018`   | Phase 3·6 | storage/association contract, picker/drop UI, restart | 문서/Canvas 연결, unlink와 원본 삭제 분리                 |
| `BACKUP-001`~`BACKUP-013` | Phase 7   | package/manifest/state/failure-injection/restart      | restore 뒤 여섯 메뉴 current data 일치                |

각 evidence record는 다음 필드를 모두 가진다.

```text
EvidenceRecord:
  requirement_id
  source_fingerprint
  app_fingerprint
  test_or_journey_name
  command_or_harness_version
  fixture_profile_and_size
  started_at
  result: Passed | Failed | Blocked
  measured_values
  artifact_paths
  failure_code
```

- `Passed`는 assertion이 사용자-facing 결과와 durable readback을 모두 확인한 경우에만 사용한다.
- exit code 0만으로 `Passed`를 만들지 않는다. 기대 marker, count, revision과 error count를 assertion한다.
- 현재 fingerprint와 다른 과거 증거는 참고 자료로만 보존하고 완료 계산에서 제외한다.
- 하나의 요구사항에 상충하는 증거가 있으면 최신 성공만 선택하지 말고 원인을 해결할 때까지 `Failed`로 유지한다.
- screenshot은 기능 증거를 대체하지 않고 layout/visibility/accessibility 증거로만 사용한다.
- fixture-only 경로는 실제 packaged command와 durable adapter 검증을 대체하지 않는다.

## 8. TDD Strategy

### 8.1 필수 사이클

1. 사용자 흐름 또는 계층 계약을 실패하는 테스트로 작성한다.
2. 실패 원인이 test fixture가 아닌 현재 제품 결함임을 확인한다.
3. 테스트를 통과하는 최소 domain/usecase/controller/adapter 구현을 작성한다.
4. 동작 변경 없이 중복, 이름과 경계를 Tidy First로 정리한다.
5. focused test, 메뉴 test, 전체 desktop/Rust test와 packaged journey를 순서대로 실행한다.

### 8.2 테스트 계층

- Domain: title, revision, Canvas geometry/lifecycle, asset reference와 상태 전이.
- Usecase: 명시적 input/output, stale guard, pagination, projection convergence와 failure mapping.
- Port contract: repository/search/version/asset/graph/canvas/backup의 fake와 durable adapter 교체 가능성.
- Infrastructure: filesystem durability, restart, migration, corruption, native picker/opener boundary.
- Controller: generation guard, operation identity, busy scope, route disposal과 retry.
- Presentation: Korean copy, safe labels, disabled reason, empty/error/recovery state.
- Packaged UI: 실제 React event -> Tauri command -> durable readback -> restart.

### 8.3 필수 교차 메뉴 journey

1. 새 문서 -> 첫 줄 제목/본문 저장 -> Home/검색/Graph 제목 확인 -> Document 복귀.
2. 문서 첨부 -> Assets detail/reference -> Document history/diff -> unlink -> restart.
3. 두 문서 link -> local/global Graph -> linked document open -> Canvas 배치/연결 -> Graph relation 확인.
4. Canvas rename/arrange -> Home/Canvas 재진입 -> restart readback.
5. backup 생성 -> 데이터 변경 -> restore preview/confirm -> 모든 메뉴 readback.
6. dirty document -> 메뉴 이동 save/discard/cancel 각각 검증.

### 8.4 Review Slice Definition of Ready

- [x] 연결할 requirement ID와 사용자 관찰 문제가 명시되어 있다.
- [x] 변경할 기능이 2~3개 이하이며 포함·제외 범위가 적혀 있다.
- [x] 변경 계층, input/output, port와 adapter 책임이 구분되어 있다.
- [x] 먼저 실패시킬 정상·실패·경계 테스트와 실제 관찰값이 정의되어 있다.
- [x] 설정, 세 로그 등급, 상태머신과 durable schema 영향이 각각 `변경`, `검증만`, `해당 없음` 중 하나로 판정되어 있다.
- [x] 외부 결정이나 비밀값 없이 실행할 수 있으며, 그렇지 않으면 시작 전에 blocked 근거를 기록한다.
- [x] 필요한 Tidy First 작업은 동작 변경 task와 분리되어 있다.

### 8.5 Review Slice Definition of Done

- [x] 실패 테스트가 구현 전에 의도한 이유로 실패한 기록이 있다.
- [x] 최소 구현 후 focused test와 영향 범위 전체 test가 통과한다.
- [x] domain/usecase가 현재 UI·프레임워크·파일시스템 타입을 import하지 않는다.
- [x] adapter의 실제 I/O와 fake/test double의 계약 결과가 일치한다.
- [x] 사용자-facing 성공은 durable readback 또는 명시적인 read-only 결과로 검증된다.
- [x] Product Log event와 실패 error code가 안정적이며 원문 데이터가 없다.
- [x] Development Log는 production 기본 build에서 비활성임이 검증된다.
- [x] 상태 전이가 있으면 모든 허용·거부·재시도·취소·종료 경로가 테스트된다.
- [x] 기능 commit과 선행 정리 commit의 목적이 섞이지 않는다.
- [x] requirement-evidence record와 남은 위험이 갱신된다.

## 9. Configuration and Runtime Environment Policy

### 허용

- process entry/composition root에서만 app-data path, limits, logging mode와 platform capability 원천값을 한 번 읽는다.
- 원천값을 즉시 검증하고 불변 `RuntimeConfig`와 bounded policy object로 변환한다.
- 설정이 필요한 component에는 생성자 인자, 함수 인자 또는 명시적 request/application context로 전달한다.
- 설치 후 첫 실행에서 workspace, stores, search index와 migrations를 자동 초기화한다.
- UI에서 변경 가능한 preference는 환경 변수가 아니라 명시적 preference port와 command로 저장한다.
- 테스트는 환경 변수를 수정하지 않고 각 사례에 필요한 config object와 capability fake를 직접 생성한다.
- 운영 중 외부 상수 변경이 필요하면 현재 process를 종료하고 새 bootstrap으로 재구성한다.

### 거부

- component, controller, usecase와 domain에서 환경 변수를 다시 읽는 방식.
- 프로세스 중간 환경 값 삽입/변경.
- config/logger/repository를 mutable singleton으로 숨기는 방식.
- 기본 실행에 외부 DB, 검색 서버, Git CLI, Node.js 또는 설정 파일 편집을 요구하는 방식.
- test가 ambient environment와 실행 순서에 의존하는 방식.

### 최초 수신과 명시적 전달 절차

```text
ProcessEntry
  -> readExternalConstantsOnce()
  -> validateAndNormalize()
  -> ImmutableRuntimeConfig
  -> CompositionRoot(config)
  -> constructor/function/context injection
```

- `readExternalConstantsOnce` 이후 domain, usecase, controller, component와 repository method가 environment 또는 외부 config file을 다시 조회하지 않는다.
- config object를 global/static/singleton registry에 저장하지 않는다.
- request나 UI action으로 process-level config를 삽입·교체·patch하는 API를 만들지 않는다.
- user preference 변경은 별도 usecase로 처리하고 process-level external constant와 같은 객체를 공유하지 않는다.
- file dialog 결과, 현재 route, 선택 문서와 query는 runtime config가 아니라 명시적 usecase input이다.

### 검증 및 리뷰 기준

- [x] 정적 경계 검사로 environment/config file read가 process entry와 composition root 밖에 없음을 확인한다.
- [x] composition test가 raw input의 정상값, 누락, malformed, 범위 초과를 검증한다.
- [x] 생성된 config가 하위 component에 명시적으로 전달되고 mutable global에 보관되지 않음을 검사한다.
- [x] 실행 중 config mutation API가 없고 동일 process에서 외부 원천값을 바꿔도 내부 동작이 변하지 않음을 테스트한다.
- [x] clean profile 최초 실행이 수동 환경 변수, 외부 DB, 검색 서버, Git CLI, Node.js와 설정 파일 편집 없이 workspace를 초기화한다.
- [x] migration 실패는 안정적인 error code와 복구 선택을 제공하며 부분 초기화를 성공으로 표시하지 않는다.
- bootstrap 밖 외부 값 재조회, mutable singleton, process 중간 설정 삽입 또는 ambient environment 의존 test가 하나라도 있으면 변경을 거부한다.

## 10. Logging Strategy

### Product Log

- 목적: 사용자 영향이 있는 핵심 command 결과와 복구 가능한 장애를 추적한다.
- 허용: event name, masked workspace/internal identity, operation kind, stable error code, state transition, duration/count.
- 금지: 문서 본문/제목, query, filename/path, diff hunk, asset bytes, token/credential, 전체 DTO dump.
- 위치: save/restore/attachment/Canvas/backup state transition과 projection repair 결과.
- 예시:

```text
INFO document.save.completed operation_id=masked:... revision=42 duration_ms=31
WARN attachment.import.failed operation_id=masked:... error_code=ASSET_STORAGE_FAILED retryable=true
ERROR backup.restore.recovery_required operation_id=masked:... stage=reopen error_code=WORKSPACE_REOPEN_FAILED
```

- 리뷰 기준:
  - 운영 판단에 필요하지 않은 log는 제거한다.
  - 자유 텍스트만 있고 안정적 event name/error code가 없으면 거부한다.
  - 동일 상태 전이를 controller와 usecase가 중복 기록하면 usecase 경계의 한 event로 합친다.
  - 완료 event가 durable readback 전에 기록되면 거부한다.

### Field Debug Log

- 목적: 특정 local profile의 재현이 어려운 projection, search, migration과 recovery 문제를 제한적으로 조사한다.
- 활성화: 명시적 사용자/관리 승인, component 범위와 만료 시간 지정, 기본 비활성.
- 허용: masked identity, state/event, cache hit, candidate count, non-sensitive config summary.
- 금지: 원문, raw path, 무기한 전체 trace.
- 위치: projection revision 불일치, search candidate/filter 단계, migration/recovery journal과 renderer 진단 경계.
- 보존: 조사 session에 한정하고 만료 시 자동 비활성화·정리한다.
- 마스킹: title/query/filename/URL은 원문 대신 길이, count 또는 session salt 기반 hash를 사용하며 token/path/content는 기록하지 않는다.
- 예시:

```text
DEBUG field.search.retrieval scope=search expires_at=... query_hash=... candidates=18 returned=12
DEBUG field.projection.reconcile scope=graph revision_from=40 revision_to=42 repaired_count=3
```

- 리뷰 기준:
  - scope, 승인 주체와 만료 시간이 없으면 거부한다.
  - Product Log와 중복하거나 원문을 포함하면 거부한다.
  - 기능 성공이 Field Debug 활성화 여부에 달라지면 설계를 거부한다.

### Development Log

- 목적: 로컬 test와 smoke에서 mapper, fake, performance와 transition을 확인한다.
- 허용: synthetic fixture identity, fake port 호출 횟수, parser/mapper 결과 요약, 상태 전이와 측정 구간.
- 금지: 실제 사용자 데이터, secret, production 기본 결과물과 장기 운영 장애 분석 대체.
- 위치: unit/integration test, local development harness와 isolated packaged smoke.
- 예시:

```text
DEV fake.document_repository.saved fixture_id=doc-a call_count=1
DEV canvas.layout.measured fixture_nodes=250 duration_ms=14
```

- 리뷰 기준:
  - production build artifact와 기본 실행에서 Development Log sink가 비활성인지 test한다.
  - 개발 로그가 assertion 또는 durable readback을 대체하면 거부한다.
  - 임시 로그는 task 종료 전 제거하거나 development-only guard를 증명한다.

### 로그 변경 검증

- [x] 새 event마다 등급, 목적, producer, 필드 schema와 민감 정보 판정을 기록한다.
- [x] log sink fake로 허용 event와 금지 field 부재를 검사한다.
- [x] Product Log에는 문서 제목·본문, 검색어, 파일명/path와 diff 원문이 없음을 자동 검사한다.
- [x] Field Debug 활성화와 만료는 명시적 상태 전이이며 활성화 event만 Product Log에 기록한다.
- [x] production package에서 Development Log 기본 비활성을 검사한다.
- [x] logger 구현체는 infrastructure에 두고 domain은 log sink 구현에 의존하지 않는다.

## 11. State Machine Strategy

- route navigation, authoring save, attachment operation, diff operation, restore, Graph repair/renderer, Canvas mutation/arrange와 backup restore를 독립 machine으로 관리한다.
- 한 controller에서 여러 machine을 boolean flag로 결합하지 않는다.
- 각 machine은 state, event, guard, transition, side-effect request, failure/terminal state와 Product Log mapping을 정의한다.
- state transition 함수는 외부 I/O 없이 테스트 가능해야 한다.
- 외부 I/O는 transition이 생성한 side-effect request를 usecase/adapter가 실행한다.
- idempotent operation identity를 attachment, restore, Canvas mutation과 backup command에 사용한다.
- conflict는 자동 silent retry하지 않고 current reload 또는 사용자 결정을 요구한다.

### 11.1 공통 전이 계약

```text
transition(current_state, event, context) -> TransitionResult

TransitionResult:
  next_state
  side_effect_requests[]
  product_log_event?
  stable_error_code?
```

- transition 함수는 filesystem, clock, network, UI와 logger I/O를 수행하지 않는다.
- guard가 거부되면 side effect를 생성하지 않고 안정적인 error code를 반환한다.
- side effect 결과는 별도 success/failure event로 machine에 다시 입력한다.
- state가 3개 이상이거나 취소·실패·재시도 중 하나가 있으면 boolean 조합 대신 독립 machine을 사용한다.

### 11.2 핵심 상태 전이 기준

| Machine          | 핵심 상태                                                                                                                                             | Event와 Guard                                                               | Side Effect                                                     | 실패/종료 및 로그                                                                |
| ---------------- | ------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------- | --------------------------------------------------------------- | ------------------------------------------------------------------------- |
| Route Navigation | `Idle`, `GuardingDirty`, `Loading`, `Ready`, `Failed`, `Cancelled`                                                                                | `NavigateRequested`; dirty면 save/discard/cancel 결정 필요, stale generation 거부 | save request 또는 target route query                              | `Ready/Cancelled` terminal, load 실패는 safe retry; route content 원문은 log 금지 |
| Authoring Save   | `Clean`, `Dirty`, `Saving`, `Saved`, `Conflict`, `Failed`                                                                                         | `SaveRequested`는 current document와 expected revision 필수                    | append version, current 전환, projection update, durable readback | readback 뒤 `document.save.completed`; conflict는 write 없이 종료               |
| Attachment       | `Selected`, `Validating`, `Staging`, `Storing`, `Associating`, `Completed`, `Failed`, `Cancelled`, `RecoveryRequired`                             | size/type/policy와 operation identity 검증                                    | asset bytes 저장 후 association 생성                                 | 부분 association 금지, 재시도 중복 금지, filename/path log 금지                        |
| Document Restore | `Previewing`, `PreviewReady`, `Applying`, `Verifying`, `Completed`, `Conflict`, `Failed`, `Cancelled`, `RecoveryRequired`                         | expected current version 일치 필수                                             | 새 version append, current 전환, projection 요청, readback           | 과거 snapshot 불변, current 전환 실패 시 복구 journal과 `RecoveryRequired`            |
| Canvas Mutation  | `Idle`, `Editing`, `PreviewingLayout`, `Applying`, `Verifying`, `Completed`, `Conflict`, `Failed`, `Cancelled`                                    | selected Canvas/revision/operation identity 필수, preview는 write 금지          | node/edge mutation 또는 layout batch 저장                           | revision conflict는 silent overwrite 금지, readback 뒤 완료 event               |
| Backup Restore   | `Idle`, `Preflighting`, `PreviewReady`, `Staging`, `Applying`, `Reopening`, `Completed`, `RollingBack`, `RecoveryRequired`, `Failed`, `Cancelled` | manifest compatibility와 사용자 confirm 필수                                     | rollback backup, stage/apply/reopen, 메뉴별 readback               | reopen 실패는 rollback, rollback 실패는 `RecoveryRequired`; package path log 금지 |

### 11.3 상태머신 테스트와 리뷰 기준

- [x] 각 state/event 조합의 허용 전이와 거부 error code를 table-driven test로 작성한다.
- [x] guard 실패가 repository/storage 호출을 0회 유지하는지 fake port로 확인한다.
- [x] side effect 실패가 성공 terminal state와 완료 Product Log를 만들지 않는지 확인한다.
- [x] cancel, retry, duplicate operation과 stale revision 경계를 검증한다.
- [x] process restart 뒤 recovery journal에서 재개하거나 안전하게 rollback하는지 검증한다.
- [x] controller boolean 2개 이상이 함께 procedure state를 결정하면 명시적 state enum과 transition으로 교체한다.
- [x] UI는 state를 표시하고 event를 요청할 뿐 transition rule을 재구현하지 않는다.

## 12. Performance Plan

| Query/Render     | 표준 fixture                       | 결과 제한                      | 목표                                  |
| ---------------- | -------------------------------- | -------------------------- | ----------------------------------- |
| Home summary     | 10,000 documents/assets metadata | recent 10, graph summary 6 | combined p95 < 300ms                |
| Search           | 10,000 current documents         | 50/page                    | combined p95 < 300ms                |
| Current document | 10,000 current pointers          | 1                          | combined p95 < 300ms                |
| History          | 1,000 versions/document          | 50/page, virtual window    | combined p95 < 300ms                |
| Link overview    | 50,000 relations                 | 50/page                    | combined p95 < 300ms                |
| Graph            | 1k/2k initial, 10k/20k stress    | bounded pages/session cap  | query p95 < 300ms, responsive input |
| Canvas viewport  | 2,000 nodes/4,000 edges          | 250 nodes/500 edges DOM    | combined p95 < 300ms                |
| Asset metadata   | 10,000 assets                    | 50/page                    | combined p95 < 300ms                |
| Backup catalog   | 1,000 manifests                  | 50/page                    | combined p95 < 300ms                |

- current query에서 history 전체 scan을 금지한다.
- UI spinner만으로 latency 문제를 숨기지 않는다.
- native query, IPC allowance, controller mapping과 React render를 각각 측정하고 합산한다.
- fixture size, warmup, sample count, percentile 계산과 source fingerprint를 evidence에 기록한다.
- 검색 benchmark는 기대 query marker, 최소/정확 result count, `error_count=0`과 p95를 각각 assertion한다.
- marker 또는 result count 불일치가 있는데 exit code 0을 반환하는 harness는 먼저 실패하도록 수정한다.
- 과거 `marker_matched=false`, `result_count_matched=false` 또는 non-zero error count 출력은 합격 증거로 사용하지 않는다.
- cold start와 warm query를 구분하고 UI combined p95에는 route/controller/render 비용을 빠뜨리지 않는다.

## 13. UI and Accessibility Review Checklist

- [x] 모든 visible text가 한국어 catalog 또는 검토된 제품 copy를 사용한다.
- [x] 같은 command가 메뉴마다 다른 이름으로 표시되지 않는다.
- [x] 내부 document/version/asset ID, path, hash와 Git 용어가 visible/accessible text에 없다.
- [x] sidebar active item이 정확히 하나다.
- [x] H1, breadcrumb/context와 topbar가 route마다 같은 위치 체계를 사용한다.
- [x] 모든 icon button에 accessible name과 필요한 tooltip이 있다.
- [x] familiar icon이 있는 command에 임의 문자 glyph를 사용하지 않는다.
- [x] loading/empty/failed/conflict/recovery state가 구분된다.
- [x] disabled control은 상태와 disabled reason이 명확하다.
- [x] destructive command는 확인과 결과 readback을 가진다.
- [x] dialog는 focus trap, Escape, cancel과 focus restoration을 지원한다.
- [x] keyboard만으로 메뉴, 검색, 문서 저장, inspector, Graph semantic list, Canvas toolbar와 restore dialog를 사용할 수 있다.
- [x] 760x640과 200% text zoom에서 overflow, overlap과 clipped action이 없다.
- [x] Graph와 Canvas는 blank canvas가 아니며 node/edge pixel과 framing이 검증된다.
- [x] reduced motion과 forced colors에서 의미가 유지된다.

## 14. Dependency and Boundary Review Checklist

- [x] Domain이 framework, Tauri, filesystem, network와 environment를 import하지 않는다.
- [x] Usecase가 명시적 input/output을 가진다.
- [x] 외부 시스템 접근이 port/adapter 경계에만 있다.
- [x] 테스트 더블로 repository, clock, id, logger와 platform capability를 교체할 수 있다.
- [x] current와 history query가 분리되어 있다.
- [x] UI가 title, permission, reference count와 conflict rule을 재구현하지 않는다.
- [x] 환경 값은 bootstrap 이후 재조회/변경되지 않는다.
- [x] Product/Field Debug/Development Log가 분리되어 있다.
- [x] 복잡한 흐름이 flag 조합이 아니라 상태 전이로 표현된다.
- [x] 정리와 기능 변경이 review slice/commit에서 분리된다.
- [x] 새 durable schema가 migration, backup/restore와 restart test를 가진다.

### 14.1 필수 승인 검증 기준

다음 열 가지는 해당 변경에 직접 영향이 없더라도 전체 단계 종료 시 모두 다시 검증한다.

1. Domain 계층이 외부 framework, UI, DB driver, filesystem, network와 environment에 의존하지 않는다.
2. 각 usecase가 명시적 input command/query와 output result를 가지며 framework request/response를 받지 않는다.
3. 외부 환경 값이 process 시작의 composition root 이후 암묵적으로 재조회되지 않는다.
4. 설정 값이 process 중간에 삽입, 교체 또는 변경되지 않는다.
5. 외부 API, DB, filesystem과 network 접근이 port를 구현하는 경계 계층에만 존재한다.
6. repository, storage, search, clock, ID generator, logger와 platform capability를 test double로 대체할 수 있다.
7. 모든 로그가 Product Log, Field Debug Log, Development Log 중 정확히 하나로 분류된다.
8. Development Log가 production 기본 build와 실행 결과에 포함되지 않는다.
9. 실패·재시도·취소를 포함한 복잡한 흐름이 flag 조합이 아닌 명시적 state/event/guard transition으로 표현된다.
10. 동작을 보존하는 정리와 사용자-facing 기능 변경이 task, review slice와 commit에서 분리된다.

하나라도 검증되지 않았으면 단계 상태를 `Done`으로 변경하지 않는다. `해당 없음`은 검증 생략이 아니며 영향이 없다는 코드 경계와 test 근거를 evidence에 기록한다.

## 15. Risk and Mitigation

| 위험                                 | 영향                   | 완화                                                                                                   |
| ---------------------------------- | -------------------- | ---------------------------------------------------------------------------------------------------- |
| 공통 shell 변경의 전 route 회귀            | 모든 메뉴가 동시에 깨짐        | route contract test와 메뉴별 작은 Tidy First slice                                                         |
| projection revision 불일치            | 제목/관계/첨부가 메뉴마다 다름    | current version 기준 fanout, startup reconcile, cross-menu readback                                    |
| `desktop_entry` 비대화                | 상태 누출과 test 어려움      | route/surface orchestrator를 동작 변경 없이 단계적으로 추출                                                        |
| 내부 ID exposure                     | UX 혼란과 보안 위험         | safe presenter, visible/ARIA/data attribute audit, malformed response rejection                      |
| Canvas catalog schema 변경           | 기존 backup/restart 손상 | additive schema, migration, old profile fixture와 restore test                                        |
| client-side filter를 전체 검색으로 오인     | 사용자가 파일/문서를 찾지 못함    | UI copy와 query boundary 구분, durable search 전에는 bounded-page filter로 명시                               |
| Graph/Canvas 대규모 렌더                | UI freeze            | worker, viewport projection, progressive paging, session cap                                         |
| restore partial failure            | 데이터 손실               | staging, expected guard, rollback backup, durable recovery journal                                   |
| 오래된 release evidence               | 허위 완료                | current fingerprint와 command receipt 강제                                                              |
| 사용자가 확인한 결함과 자동 test 충돌            | test가 현실을 반영하지 못함    | 사용자 재현을 우선해 acceptance criterion을 reopen                                                             |
| packaged 첨부 journey의 일시적 timing 변동 | 동일 build에서 간헐 실패 가능  | clean/upgraded profile을 분리 실행하고 실패 시 Passed를 만들지 않는다. 사용자 재현 시 `ASSET-001`~`ASSET-007`을 즉시 reopen한다. |

## 16. Definition of Done

### 메뉴별 완료

- [x] `NAV-001`~`NAV-010`과 전역 search contract가 통과한다.
- [x] `HOME-001`~`HOME-010`이 current durable data로 검증된다.
- [x] `SEARCH-001`~`SEARCH-012`가 title/body full-text와 오류/복귀 흐름으로 검증된다.
- [x] `DOC-001`~`DOC-034`가 작성, 첨부, 이력, diff, 복원과 restart로 검증된다.
- [x] `GRAPH-001`~`GRAPH-017`이 실제 projection, renderer와 semantic fallback으로 검증된다.
- [x] `CANVAS-001`~`CANVAS-025`가 actual UI mutation/restart/Graph convergence로 검증된다.
- [x] `ASSET-001`~`ASSET-018`이 real picker/drop, association와 shared reference로 검증된다.
- [x] `BACKUP-001`~`BACKUP-013`이 create/preview/restore/reopen으로 검증된다.

### 공통 완료

- [x] 모든 visible action이 action manifest와 실제 callback/command 양쪽에 존재한다.
- [x] 모든 command action이 progress, safe failure, recovery와 durability readback을 가진다.
- [x] desktop TypeScript 전체 test와 Rust workspace all-target test가 통과한다.
- [x] clean profile과 upgraded existing profile의 packaged macOS journey가 통과한다.
- [x] 앱 재시작 후 Document, Search, Graph, Canvas, Assets와 Backup 결과가 유지된다.
- [x] 사용자-facing query/render p95가 모두 300ms 이내다.
- [x] 지원 viewport와 200% text zoom에서 clipping/overlap이 0건이다.
- [x] keyboard-only와 accessibility 검증이 통과한다.
- [x] 사용자 UI, ARIA, clipboard, URL, logs와 release evidence에 내부 ID/path/Git 용어가 없다.
- [x] Product/Field Debug/Development Log 정책 검증이 통과한다.
- [x] current source와 app fingerprint가 completion evidence에 기록된다.
- [x] deferred scope가 현재 UI, task와 release gate에 포함되지 않는다.

## 17. Prohibited Implementation Patterns

- 메뉴 component에서 filesystem, environment, Tauri invoke를 직접 호출하지 않는다.
- Home과 Graph에 decorative fixture document/node를 넣지 않는다.
- 문서 제목을 filename, path 또는 internal ID로 fallback하지 않는다.
- Search를 사이드바 메뉴로 다시 추가하지 않는다.
- 문서 메뉴 click을 Search route로 연결하지 않는다.
- 모든 route를 `desktop_entry`의 더 많은 boolean으로 관리하지 않는다.
- command 성공 response만 보고 저장/복원/첨부 완료로 표시하지 않는다.
- stale generation response를 현재 화면에 적용하지 않는다.
- attachment unlink와 asset object delete를 같은 command로 처리하지 않는다.
- Canvas auto arrange preview 단계에서 durable state를 변경하지 않는다.
- Graph/Canvas performance 문제를 spinner와 숨김으로 덮지 않는다.
- raw stable error code를 사용자 문구로 그대로 표시하지 않는다.
- 미구현 기능을 disabled placeholder로 노출하지 않는다.
- 테스트 없이 durable schema와 migration을 변경하지 않는다.
- 기능 변경과 대규모 리팩터링을 한 review slice에 섞지 않는다.

## 18. Execution Order and Review Slices

1. Phase 0 evidence와 failing acceptance를 먼저 고정한다.
2. Phase 1 공통 shell/route/search를 완료한다.
3. Phase 2 Home과 Document 진입을 완료한다.
4. Phase 3 Document 중심 workflow를 완료한다.
5. Phase 4 Graph를 current document workflow와 연결한다.
6. Phase 5 Canvas를 catalog와 실제 공간 작업으로 완성한다.
7. Phase 6 Assets를 Document/Canvas와 연결한다.
8. Phase 7 Backup/Restore로 전체 데이터 생명주기를 닫는다.
9. Phase 8에서만 전체 package completion을 선언한다.

각 review slice는 기능 2~3개 단위로 제한하고 다음을 포함한다.

- 실패 테스트와 재현 근거
- 변경 계층과 의존 방향
- 명시적 input/output와 port
- 설정/로그/상태머신 영향
- focused test 명령과 결과
- durable readback 또는 해당 없음의 근거
- 남은 위험과 다음 slice 결정

## 19. Next Actions

1. Phase 016의 139개 requirement는 current source/app fingerprint와 결합된 final receipt에서 모두 `Passed`다.
2. clean profile, upgraded existing profile과 동일 profile 재시작 검증이 완료되어 추가 Task066은 생성하지 않는다.
3. 이후 사용자가 실제 앱에서 결함을 재현하면 현재 completion checkbox보다 사용자 관찰을 우선하고 관련 requirement와 acceptance를 즉시 reopen한다.
4. 멀티 사용자, 서버 호스팅, SaaS와 유예 플랫폼 범위는 사용자의 명시적 요구 전까지 다음 계획과 release gate에 추가하지 않는다.
