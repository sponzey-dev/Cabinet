# Task 004. Home Document Lists Hide Path-Derived Labels

## 1. Task Purpose

- [x] Home 화면의 `이어서 작업하기`와 `최근 문서` 목록에서 경로 또는 파일명에서 파생된 표시를 제거한다.
- [x] 이 태스크는 `.tasks/plan.md` Phase 3 `Home / Unified Workspace`의 first-line title, no filename/path exposure, no fixture document 기준에 기여한다.
- [x] 완료 후 Home은 문서 제목과 사용자 친화 상태만 보여주고 `notes`, `projects`, `.md`, 내부 id/path를 설명 텍스트로 표시하지 않는다.

## 2. Current Context

- [x] Task 001은 Penpot `20260721` design contract를 추가했다.
- [x] Task 002는 공통 shell reference, navigation label, topbar search copy를 `20260721`로 전환했다.
- [x] Task 003은 CSS root palette/typography exact gate를 추가하고 통과시켰다.
- [x] 기존 `react_workspace_home.ts`는 `presentDocumentLocation(document.path)`와 `pathCategory(document.path)`를 사용해 `notes` 같은 경로 파생 값을 표시했다.
- [x] `.tasks/plan.md` Phase 3는 `.md` filename, document id, path, version id를 표시하지 말라고 명시한다.

## 3. Scope

### Included

- [x] Home render test에서 `notes`, `projects`, `architecture`, `.md` 경로 파생 표시가 visible text로 나오지 않는 기준을 추가한다.
- [x] `이어서 작업하기` 카드의 path category 표시를 사용자 친화 상태 문구로 바꾼다.
- [x] `최근 문서` row의 location/path 표시를 사용자 친화 상태 문구로 바꾼다.

### Excluded

- [x] Home 전체 레이아웃 재배치는 다루지 않는다.
- [x] document id를 callback payload로 전달하는 내부 event contract는 변경하지 않는다.
- [x] sidebar document shortcut 표시 규칙은 이 태스크에서 변경하지 않는다.

## 4. Functional Units

### Functional Unit 1

- [x] 구현할 기능: Home 문서 목록이 경로 파생 label을 visible text로 표시하지 않는 테스트를 추가한다.
- [x] 입력: recent document `path`가 `notes/source.md`, `projects/cabinet.md`, `architecture/storage.md`인 Home model.
- [x] 출력: rendered static markup.
- [x] 성공 조건: 제목은 표시되고 `notes`, `projects`, `architecture`, `.md` full path는 visible copy에 나타나지 않는다.
- [x] 실패 조건: 문서 설명 영역에 path category 또는 full path가 표시된다.

### Functional Unit 2

- [x] 구현할 기능: path-derived label 대신 user-facing status label을 표시한다.
- [x] 입력: recent document ordering index.
- [x] 출력: `바로 이어서 작업`, `최근에 열었음`, `최근 문서` 같은 path-free label.
- [x] 성공 조건: 사용자에게 의미 있는 상태는 유지하고 저장소 구조는 숨긴다.
- [x] 실패 조건: `presentDocumentLocation` 또는 `pathCategory`가 Home render path에서 계속 사용된다.

## 5. Architecture Notes

- [x] 변경 계층은 desktop React Home presenter/test 계층이다.
- [x] Domain, Usecase, Adapter, Infrastructure는 변경하지 않았다.
- [x] Home component는 path parsing을 표시 목적으로 재구현하지 않는다.
- [x] 외부 시스템 접근은 없다.
- [x] callback에는 기존 document id를 전달하되 visible text와 accessible name에는 노출하지 않는다.
- [x] 전역 상태, 숨겨진 I/O, 암묵적 설정 접근을 추가하지 않았다.

## 6. Configuration Rules

- [x] 외부 설정 파일 의존을 추가하지 않았다.
- [x] 환경 값은 사용하지 않았다.
- [x] 문서 목록 표시 정책은 runtime 중간 설정으로 바꾸지 않았다.
- [x] 프로세스 중간에 환경 설정 값을 삽입하거나 변경하지 않았다.
- [x] 런타임 중간 재설정, 동적 환경 변경, 숨겨진 설정 조회를 추가하지 않았다.

## 7. Logging Requirements

### Product Log

- [x] 이 태스크는 Product Log를 추가하지 않았다.

### Field Debug Log

- [x] 이 태스크는 Field Debug Log를 추가하지 않았다.

### Development Log

- [x] 이 태스크는 Development Log를 추가하지 않았다.
- [x] 테스트 출력은 node test runner 결과로 제한했다.

## 8. State Machine Requirements

- [x] 이 태스크에는 새 상태머신이 필요 없다.
- [x] Home projection state machine은 기존 `Loading -> Ready | Empty | Degraded | Failed` 계약을 유지한다.

## 9. TDD Plan

- [x] 실패하는 Home render test를 먼저 작성했다.
- [x] 테스트 대상은 `createDesktopWorkspaceHomeElement` rendered markup이다.
- [x] 정상 케이스는 제목, section heading, action이 유지되는지 검증했다.
- [x] 실패 케이스는 path-derived visible copy가 남는지 검증했다.
- [x] 외부 의존성은 없다.
- [x] 설정 값 전달 방식 테스트는 환경 값을 사용하지 않는 source-level 검증으로 대체했다.
- [x] 로그 정책 검증은 Product/Field/Development Log 미추가로 기록했다.
- [x] 상태 전이가 없으므로 상태 전이 테스트는 작성하지 않았다.
- [x] 테스트를 통과하는 최소 구현만 작성했다.
- [x] 테스트 통과 후 구조를 정리했다.

## 10. Implementation Checklist

- [x] 테스트 파일을 먼저 수정했다.
- [x] 실패하는 테스트를 확인했다.
- [x] 최소 구현을 작성했다.
- [x] 계층 간 의존성을 확인했다.
- [x] 외부 의존성이 경계 계층에만 있는지 확인했다.
- [x] 설정 값 전달 방식이 명시적인지 확인했다.
- [x] 로그를 추가하지 않았는지 확인했다.
- [x] 상태 관리가 필요 없는지 확인했다.
- [x] 중복과 구조 문제를 정리했다.
- [x] 모든 관련 테스트를 실행했다.

## 11. Validation Checklist

- [x] 기능 요구사항이 충족되었다.
- [x] 테스트가 모두 통과한다.
- [x] 실패 테스트가 먼저 작성되었다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.
- [x] 유스케이스가 명시적 입력과 출력을 가진다.
- [x] 외부 환경 값이 런타임 중간에 재조회되지 않는다.
- [x] 외부 환경 값이 전역 상수처럼 사용되지 않는다.
- [x] 로그가 Product Log, Field Debug Log, Development Log 기준에 맞게 분리되었다.
- [x] 개발용 로그가 프로덕션 기본 동작에 포함되지 않는다.
- [x] 복잡한 흐름이 플래그 조합이 아니라 명시적 상태로 표현되었다.
- [x] 리팩터링과 기능 변경이 가능한 한 분리되었다.

## 12. Completion Report

- [x] 수행한 변경 사항:
  - Home render test가 visible 경로 파생 문자열을 거부하도록 강화했다.
  - `react_workspace_home.ts`에서 `presentDocumentLocation` import와 `pathCategory` 사용을 제거했다.
  - continue/recent document 설명을 `바로 이어서 작업`, `최근에 열었음`, `최근 문서`로 대체했다.
- [x] 생성하거나 수정한 파일:
  - `apps/desktop/src/react_workspace_home.ts`
  - `apps/desktop/tests/desktop_react_home_render_tests.ts`
  - `.tasks/task004.md`
- [x] 실행한 테스트 명령과 결과:
  - `node --test --experimental-strip-types apps/desktop/tests/desktop_react_home_render_tests.ts`
  - 첫 실행 결과: 5개 중 2개 실패. 실패 원인: `notes`, `projects`, `architecture` visible text 노출.
  - `node --test --experimental-strip-types apps/desktop/tests/desktop_react_home_render_tests.ts apps/desktop/tests/desktop_personal_workspace_home_tests.ts apps/desktop/tests/desktop_tauri_home_transport_tests.ts apps/desktop/tests/workspace_shell_contract_tests.ts apps/desktop/tests/react_workspace_shell_tests.ts apps/desktop/tests/shared_shell_visual_contract_tests.ts apps/desktop/tests/penpot_20260721_design_contract_tests.ts`
  - 최종 결과: 40개 테스트 통과, 실패 0.
- [x] 검증한 항목:
  - Home 문서 목록 visible text에 `notes`, `projects`, `architecture`, `.md` 경로 파생 값이 없다.
  - 문서 제목과 open action은 유지된다.
  - 외부 설정, 로그, 상태머신 변경이 없다.
- [x] 남은 위험 요소:
  - Home `이어서 작업하기`는 아직 최대 3개 카드를 보여주며, plan의 "최근 편집 문서 한 개 강조" 기준과 차이가 있다.
- [x] 후속 태스크에서 이어받아야 할 내용:
  - Task 005는 Home `이어서 작업하기`를 한 개 강조 카드로 제한하고 `최근 문서` list와 역할을 분리해야 한다.

## 13. Next Task Decision Hook

- [x] `.tasks/plan.md`의 최종 목표에 아직 도달하지 못했다.
- [x] 다음 우선순위는 Phase 3의 `이어서 작업하기` 강조 카드 규칙이다.
- [x] 다음 태스크는 Home continue section의 카드 개수와 action contract로 제한한다.
- [x] 다음 태스크는 테스트와 검증을 포함한다.
- [x] 다음 태스크는 `AGENTS.md` 원칙과 충돌하지 않는다.
- [x] 다음 태스크 파일명은 `.tasks/task005.md`다.
- [x] 다음 태스크를 생성하고 즉시 실행한다.

## 14. Stop Conditions

- [ ] `.tasks/plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
