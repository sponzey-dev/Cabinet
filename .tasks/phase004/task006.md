# Task 006. Document Header Breadcrumb Matches Penpot 20260721

## 1. Task Purpose

- [x] Document route top area의 breadcrumb를 Penpot `02 Document / Focused Authoring` 기준인 `프로젝트 / Cabinet`으로 정렬한다.
- [x] 이 태스크는 `.tasks/plan.md` Phase 4 `Document / Focused Authoring`의 header/title/path/internal exposure 기준에 기여한다.
- [x] 완료 후 문서 화면은 불필요한 상위 위치 문구를 추가하지 않고, first-line title display와 저장 상태를 유지한다.

## 2. Current Context

- [x] Task 005에서 Home continue section을 한 개 강조 카드로 제한했다.
- [x] 기존 `react_document_authoring_workbench.ts`의 topbar breadcrumb는 `내 캐비닛 / 프로젝트 / Cabinet`으로 하드코딩되어 있었다.
- [x] `.tasks/plan.md` Phase 4는 Document route top area를 `프로젝트 / Cabinet`, first-line title, save status 중심으로 구성하라고 명시한다.
- [x] 기존 authoring tests는 `notes/source.md`와 version id 노출은 막고 있지만 breadcrumb exact copy는 고정하지 않았다.

## 3. Scope

### Included

- [x] Authoring render test에서 breadcrumb visible copy가 `프로젝트 / Cabinet`인지 검증한다.
- [x] Authoring render test에서 `내 캐비닛 / 프로젝트 / Cabinet`이 남지 않는지 검증한다.
- [x] `react_document_authoring_workbench.ts` topbar breadcrumb hardcoded copy를 수정한다.

### Excluded

- [x] Document 전체 레이아웃 재배치는 다루지 않는다.
- [x] breadcrumb를 실제 folder/path 데이터와 연결하는 기능은 다루지 않는다.
- [x] document id data attribute와 packaged smoke selector contract는 이 태스크에서 변경하지 않는다.

## 4. Functional Units

### Functional Unit 1

- [x] 구현할 기능: Document topbar breadcrumb exact copy test를 추가한다.
- [x] 입력: 기본 authoring snapshot.
- [x] 출력: rendered authoring markup.
- [x] 성공 조건: `프로젝트 / Cabinet`이 표시되고 `내 캐비닛 / 프로젝트 / Cabinet`은 표시되지 않는다.
- [x] 실패 조건: 기존 hardcoded breadcrumb가 그대로 남는다.

### Functional Unit 2

- [x] 구현할 기능: breadcrumb copy를 Penpot 기준으로 변경한다.
- [x] 입력: 없음. static visible copy.
- [x] 출력: breadcrumb button visible text.
- [x] 성공 조건: 문서 title display, search input, save action은 유지된다.
- [x] 실패 조건: title display나 save button이 사라진다.

## 5. Architecture Notes

- [x] 변경 계층은 desktop React Document presenter/test 계층이다.
- [x] Domain, Usecase, Adapter, Infrastructure는 변경하지 않았다.
- [x] UI component가 문서 path를 직접 표시하기 시작하지 않는다.
- [x] 외부 시스템 접근은 없다.
- [x] 전역 상태, 숨겨진 I/O, 암묵적 설정 접근을 추가하지 않았다.

## 6. Configuration Rules

- [x] 외부 설정 파일 의존을 추가하지 않았다.
- [x] 환경 값은 사용하지 않았다.
- [x] breadcrumb copy는 runtime 중간 설정으로 바꾸지 않았다.
- [x] 프로세스 중간 환경 설정 값 삽입 또는 변경을 하지 않았다.

## 7. Logging Requirements

### Product Log

- [x] 이 태스크는 Product Log를 추가하지 않았다.

### Field Debug Log

- [x] 이 태스크는 Field Debug Log를 추가하지 않았다.

### Development Log

- [x] 이 태스크는 Development Log를 추가하지 않았다.

## 8. State Machine Requirements

- [x] 이 태스크에는 새 상태머신이 필요 없다.
- [x] Document save state와 restore state는 변경하지 않았다.

## 9. TDD Plan

- [x] 실패하는 authoring render test를 먼저 작성했다.
- [x] 테스트 대상은 topbar breadcrumb visible copy다.
- [x] 정상 케이스는 `프로젝트 / Cabinet`과 title/save controls 유지다.
- [x] 실패 케이스는 `내 캐비닛 / 프로젝트 / Cabinet` 잔존으로 확인했다.
- [x] 외부 의존성은 없다.
- [x] 로그/설정/상태 전이 변경이 없음을 기록했다.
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
  - authoring render test에서 breadcrumb exact copy를 `프로젝트 / Cabinet`으로 고정했다.
  - `react_document_authoring_workbench.ts`의 breadcrumb visible copy를 `내 캐비닛 / 프로젝트 / Cabinet`에서 `프로젝트 / Cabinet`으로 변경했다.
- [x] 생성하거나 수정한 파일:
  - `apps/desktop/src/react_document_authoring_workbench.ts`
  - `apps/desktop/tests/desktop_react_authoring_workbench_tests.ts`
  - `.tasks/task006.md`
- [x] 실행한 테스트 명령과 결과:
  - `node --test --experimental-strip-types apps/desktop/tests/desktop_react_authoring_workbench_tests.ts`
  - 첫 실행 결과: 31개 중 1개 실패. 실패 원인: 기존 breadcrumb `내 캐비닛 / 프로젝트 / Cabinet`.
  - `node --test --experimental-strip-types apps/desktop/tests/desktop_react_authoring_workbench_tests.ts apps/desktop/tests/desktop_react_home_render_tests.ts apps/desktop/tests/workspace_shell_contract_tests.ts apps/desktop/tests/react_workspace_shell_tests.ts apps/desktop/tests/shared_shell_visual_contract_tests.ts apps/desktop/tests/penpot_20260721_design_contract_tests.ts`
  - 최종 결과: 64개 테스트 통과, 실패 0.
- [x] 검증한 항목:
  - 문서 breadcrumb는 Penpot Phase 4 기준과 일치한다.
  - 문서 제목 display, 저장 상태, 저장 버튼은 유지된다.
  - 외부 설정, 로그, 상태머신 변경이 없다.
- [x] 남은 위험 요소:
  - Phase 4 전체 완료에는 editor toolbar icon order, attachment/history inspector visual alignment, screenshot comparison이 아직 남아 있다.
- [x] 후속 태스크에서 이어받아야 할 내용:
  - 다음 태스크는 Document toolbar의 Penpot icon order와 44px hit target 또는 Global Search overlay lifecycle 중 하나를 독립 범위로 선택해야 한다.

## 13. Next Task Decision Hook

- [x] `.tasks/plan.md`의 최종 목표에 아직 도달하지 못했다.
- [x] Phase 4는 부분 진행 상태다.
- [x] 남은 목표 중 다음 우선순위는 Document toolbar icon order와 44px target 검증이다.
- [x] 다음 태스크는 기능 2~3개 단위로 제한해야 한다.
- [x] 다음 태스크는 테스트와 검증을 포함해야 한다.
- [x] 다음 태스크는 `AGENTS.md` 원칙과 충돌하지 않는다.
- [x] 다음 태스크 파일명은 `.tasks/task007.md`다.
- [ ] 다음 태스크를 생성하고 즉시 실행한다.

## 14. Stop Conditions

- [ ] `.tasks/plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
