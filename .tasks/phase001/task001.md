# Task 001. 문서 메뉴 재진입과 빈 문서 작업 공간 계약 완성

## 1. Task Purpose

- [x] 문서 메뉴가 검색 화면으로 이동하거나 새 문서를 자동 생성하지 않고 마지막 유효 문서 또는 문서 전용 empty state를 여는 계약을 완성한다.
- [x] `.tasks/plan.md`의 Phase 0, U1, `DOC-003`, `UI-002` 목표에 기여한다.
- [x] 완료 후 Home, Search, Graph, Canvas, Assets, Backup의 문서 navigation이 하나의 재진입 함수와 typed 결과를 사용해야 한다.

## 2. Current Context

- [x] 현재 작업 트리에는 `resolveDesktopDocumentMenuTarget`과 document navigation wiring이 미커밋 상태로 존재한다.
- [x] 기존 구현은 마지막 authoring document를 우선하고 없으면 recent document를 사용하지만 결과 이유를 표현하지 않는다.
- [x] 대상이 없으면 `createNewDocument()`를 호출하므로 사용자의 명시적 생성 action 없이 문서가 생성된다.
- [x] `DesktopRoute.Document`는 document ID를 필수로 요구해 문서 전용 empty state를 route로 표현하지 못한다.
- [x] 이 태스크는 기존 사용자 변경을 되돌리지 않고 typed target 결과와 empty route를 추가해 현재 변경을 완성한다.

## 3. Scope

### Included

- [x] 마지막 authoring 문서, 최근 문서, 빈 workspace를 구분하는 typed menu target 결과를 정의한다.
- [x] document ID가 없는 `Document` route와 전용 empty state surface를 연결한다.
- [x] 모든 공통 shell의 문서 action이 자동 생성 없이 같은 resume flow를 사용하도록 검증한다.

### Excluded

- [x] 삭제된 문서를 저장소에서 재검증하는 신규 persistence port는 이 태스크에서 추가하지 않는다.
- [x] 문서 history, diff, restore, attachment inspector는 변경하지 않는다.
- [x] shell token, icon library, 전체 시각 개편은 후속 U0/U1 태스크로 넘긴다.

## 4. Functional Units

이번 태스크는 기능 3개 단위로만 구성한다.

### Functional Unit 1

- [x] `resolveDesktopDocumentMenuTarget(last, recent)`가 `LastDocument`, `RecentDocument`, `EmptyWorkspace`의 discriminated result를 반환하게 한다.
- [x] 입력은 optional last document ID와 recent document ID 목록이고 출력은 normalized target result다.
- [x] 공백 ID를 제거하고 last 문서를 우선하며 없으면 첫 유효 recent 문서를 선택하면 성공이다.
- [x] 유효 ID가 없을 때 `undefined`나 자동 생성 요청 대신 `EmptyWorkspace`를 반환해야 한다.

### Functional Unit 2

- [x] `DesktopRoute.Document`가 document ID 유무를 명시적으로 표현하고 route controller가 빈 document selection을 검증하게 한다.
- [x] 입력은 Document route와 workspace selection이고 출력은 stable route 또는 validation error다.
- [x] document ID가 있으면 route와 selection ID가 같아야 하고, 없으면 selection에도 document ID가 없어야 한다.
- [x] route/selection ID가 한쪽에만 있거나 다르면 `INVALID_ROUTE_SELECTION`으로 실패해야 한다.

### Functional Unit 3

- [x] Desktop entry가 target result를 해석해 문서를 열거나 Document empty state로 이동하게 한다.
- [x] 입력은 현재 authoring snapshot과 recent documents이고 출력은 route request다.
- [x] 빈 workspace에서 문서 메뉴를 눌러도 create command가 실행되지 않고 최근 문서 및 새 문서 action을 가진 empty state가 보여야 한다.
- [x] 명시적인 `새 문서` action만 create command를 실행해야 한다.

## 5. Architecture Notes

- [x] 변경 계층은 desktop presentation/controller adapter로 제한한다.
- [x] target resolver는 외부 I/O가 없는 순수 presentation policy로 둔다.
- [x] route controller는 typed route와 selection invariant만 관리하고 저장소 조회를 수행하지 않는다.
- [x] React empty surface는 callback을 렌더링하고 문서 생성 규칙을 포함하지 않는다.
- [x] Tauri, DB, 파일시스템, 네트워크 접근을 추가하지 않는다.
- [x] document identity는 controller 내부 action 값으로만 사용하고 visible/aria/title/URL/clipboard에 렌더링하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정 파일과 환경 변수를 추가하지 않는다.
- [x] 기존 bootstrap의 workspace context만 명시적 route selection으로 전달한다.
- [x] 환경 값은 프로그램 시작 이후 재조회하지 않는다.
- [x] target resolver에 global 설정이나 singleton을 사용하지 않는다.
- [x] 프로세스 중간 설정 삽입과 변경을 추가하지 않는다.
- [x] UI preference나 hidden storage lookup을 추가하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] 정상적인 문서 메뉴 이동과 empty state 진입에는 Product Log를 추가하지 않는다.
- [x] 사용자 영향 오류가 새로 발생하지 않으므로 새 Product event를 만들지 않는다.
- [x] document ID, 제목, 경로를 기록하지 않는다.

### Field Debug Log

- [x] 이 태스크에는 Field Debug Log가 필요하지 않다고 결정한다.
- [x] target 선택 결과를 debug log로 기록하지 않는다.
- [x] 향후 diagnostic session을 추가해도 raw document ID를 기록하지 않는 제약을 유지한다.
- [x] 기본 비활성 정책을 변경하지 않는다.

### Development Log

- [x] Development Log 대신 순수 resolver 단위 테스트와 route 통합 테스트로 검증한다.
- [x] production bundle에 새 개발 로그를 추가하지 않는다.
- [x] 임시 console 출력을 추가하지 않는다.

## 8. State Machine Requirements

- [x] 새로운 복잡한 비동기 상태머신은 필요하지 않다고 판단한다.
- [x] menu target 결과를 `LastDocument | RecentDocument | EmptyWorkspace`의 명시적 합 타입으로 표현한다.
- [x] route 전이는 기존 `DesktopRouteControllerState`를 재사용한다.
- [x] 암묵적 `undefined`와 boolean flag 조합으로 target 이유를 추론하지 않는다.
- [x] 실패/재시도 상태는 이 태스크에서 새로 만들지 않는다.
- [x] empty route transition을 기존 route controller 단위 테스트로 검증한다.
- [x] 문서 open 실패 후 fallback은 저장소 유효성 port가 필요한 후속 작업으로 기록한다.

## 9. TDD Plan

- [x] typed target 결과를 기대하는 실패 단위 테스트를 먼저 작성한다.
- [x] empty Document route를 기대하는 route controller 실패 테스트를 작성한다.
- [x] 빈 workspace에서 자동 create가 연결되지 않는 entry/source 계약 실패 테스트를 작성한다.
- [x] last/recent/blank ID 정상 및 경계 케이스를 검증한다.
- [x] route/selection mismatch 실패 케이스를 검증한다.
- [x] 외부 의존성은 callback과 source contract test로 대체한다.
- [x] 설정 값 전달 방식은 새 설정이 없음을 정적 검사한다.
- [x] 로그 정책은 console/logger 추가가 없음을 diff로 검증한다.
- [x] 상태 결과와 route 전이를 단위 테스트로 검증한다.
- [x] 테스트를 통과하는 최소 resolver, route, empty surface wiring만 작성한다.
- [x] 통과 후 중복 route callback과 이름을 정리한다.

## 10. Implementation Checklist

- [x] resolver, route controller, render/entry 테스트를 먼저 수정한다.
- [x] 새 테스트가 기존 구현에서 의도한 이유로 실패하는지 확인한다.
- [x] typed target result와 empty Document route를 최소 구현한다.
- [x] presentation에서 usecase/domain 규칙을 새로 만들지 않았는지 확인한다.
- [x] 외부 의존성이 추가되지 않았는지 확인한다.
- [x] 설정 값 전달이 기존 composition root 밖으로 누출되지 않는지 확인한다.
- [x] 로그를 추가하지 않는다.
- [x] 기존 route controller state machine을 재사용한다.
- [x] document action callback 중복을 정리한다.
- [x] 관련 desktop Node 테스트와 전체 route/shell 회귀 테스트를 실행한다.

## 11. Validation Checklist

- [x] last document가 있으면 해당 document route를 요청한다.
- [x] last document가 없고 recent document가 있으면 첫 recent document route를 요청한다.
- [x] 유효 document가 없으면 Document empty route를 요청하고 자동 생성하지 않는다.
- [x] 실패 테스트가 먼저 작성되고 의도한 이유로 실패했다.
- [x] 도메인 계층에 UI framework 의존성이 추가되지 않았다.
- [x] route와 resolver가 명시적 입력과 출력을 가진다.
- [x] 외부 환경 값 재조회와 global 설정이 없다.
- [x] Product, Field Debug, Development Log를 추가하지 않은 결정이 기록되었다.
- [x] 결과 상태가 합 타입으로 표현되고 boolean flag 조합이 없다.
- [x] 기존 사용자 변경을 되돌리지 않고 그 위에서 완성했다.

## 12. Completion Report

태스크 완료 후 다음 내용을 기록한다.

- [x] `DesktopDocumentMenuTarget`을 `LastDocument | RecentDocument | EmptyWorkspace` 합 타입으로 변경하고 공백 identity 정규화를 유지했다.
- [x] ID 없는 `Document` route, 공통 shell 기반 empty state, typed 한국어 catalog 문구와 명시적 새 문서 action을 추가했다.
- [x] `desktop_entry.ts`가 빈 workspace에서 자동 생성하지 않고 Document empty route를 요청하며 모든 shell 문서 action이 같은 resume callback을 사용하게 했다.
- [x] 수정/생성 범위는 `desktop_document_menu_target.ts`, `desktop_route_controller.ts`, `react_document_empty_state.ts`, `desktop_entry.ts`, `ko_kr_catalog.ts`, `styles.css`와 관련 테스트다.
- [x] 첫 실행 `node --test ...`은 20개 중 15개 통과, 5개 실패로 resolver 계약, empty component 부재, entry fallback 결손을 재현했다.
- [x] 최소 구현 후 focused test 25개가 모두 통과했다.
- [x] remote server smoke를 제외한 현재 macOS 로컬 desktop test 262개가 모두 통과했다. 전체 wildcard 실행의 유일한 실패는 필수 `--server-base-url` 없이 실행된 범위 밖 remote smoke였다.
- [x] `phase011_desktop_asset_builder.mjs`를 통한 실제 desktop esbuild bundle 생성이 성공했다.
- [x] `git diff --check`가 통과했고 검증 시 source fingerprint는 `66e54cd63a7b646719d07151a537d29cee7add6b8492ad67d977095d309d197d`다.
- [x] rendered empty state에 내부 ID와 경로가 없고 render만으로 create callback이 호출되지 않음을 검증했다.
- [x] 삭제된 last document를 저장소에서 확인하는 availability port는 아직 없으며, open 실패 시 safe fallback과 함께 후속 위험으로 남긴다.
- [x] 다음 태스크는 Phase 0/U0의 shell visual foundation inventory와 계약 고정을 우선한다.

## 13. Next Task Decision Hook

- [x] `.tasks/plan.md`의 최종 목표에 도달했는지 확인했다. 결과는 미달성이다.
- [ ] 도달했다면 추가 태스크를 생성하지 않는다.
- [x] Phase 0의 남은 baseline과 U0 foundation 결손을 정리했다.
- [x] 다음 우선순위로 U0 shell visual foundation 계약을 선택했다.
- [x] 다음 태스크를 기능 2~3개로 제한했다.
- [x] 다음 태스크에 실패 테스트와 검증을 포함하도록 결정했다.
- [x] 다음 태스크가 `AGENTS.md`와 충돌하지 않는지 확인했다.
- [x] 다음 파일명을 `task002.md`로 결정했다.
- [x] task001 실제 결과를 근거로 task002를 생성했다.
- [x] task002 생성 후 즉시 실행을 시작했다.

## 14. Stop Conditions

- [ ] `.tasks/plan.md`의 최종 목표에 도달하면 중지한다.
- [ ] empty Document route가 현재 route architecture와 안전하게 양립하지 못하면 사용자에게 보고한다.
- [ ] 필요한 외부 권한이나 비밀값이 생기면 중지한다.
- [ ] `AGENTS.md`와 충돌하는 구현이 필요하면 중지한다.
- [ ] 관련 테스트를 실행할 수 없으면 중지한다.
- [ ] 기존 미커밋 변경과 충돌해 사용자 작업을 보존할 수 없으면 중지한다.
- [ ] 사용자 결정이 필요한 제품 UX 선택이 새로 발생하면 중지한다.
