# Task 001. Editor Boundary Tidy First

## 1. Task Purpose

- [x] 이 태스크의 목적은 Milkdown 도입 전에 현재 React WYSIWYG surface와 CodeMirror 원문 편집 surface의 경계를 desktop presentation layer에 명시하는 것이다.
- [x] 이 태스크는 `.tasks/plan.md`의 `Phase 1. Editor Boundary Tidy First`에 기여한다.
- [x] 완료 후 프로젝트는 사용자-facing 동작을 바꾸지 않은 상태에서 editor surface contract, source surface naming, runtime import guard를 갖는다.

## 2. Current Context

- [x] 현재 `apps/desktop/src/react_document_authoring_workbench.ts`가 WYSIWYG model 생성, WYSIWYG block rendering, CodeMirror source modal mount를 직접 수행한다.
- [x] 이전 태스크는 없다.
- [x] Milkdown을 바로 연결하기 전에 WYSIWYG와 source editor 경계를 테스트로 고정해야 한다.
- [x] 현재 확인된 제약 사항은 macOS local desktop 범위 유지, Markdown source canonical 유지, 사용자 UI 동작 변경 금지다.

## 3. Scope

### Included

- [x] Desktop presentation layer에 `DocumentEditorSurfaceAdapter` 계약을 추가한다.
- [x] 현재 WYSIWYG surface가 계약의 기본 surface kind를 사용하도록 연결한다.
- [x] CodeMirror source modal을 plain text Markdown source surface로 명명하고 기본 surface와 분리되어 mount되는지 테스트한다.

### Excluded

- [x] Milkdown dependency 추가는 이번 태스크에서 다루지 않는다.
- [x] 제품 기본 editor surface를 Milkdown으로 교체하지 않는다.
- [x] WYSIWYG rendering behavior, Markdown parser, save usecase, Rust/Tauri storage를 변경하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: editor surface contract를 desktop adapter 경계에 추가한다.
- [x] 입력: Markdown body, document id, revision, read-only 여부, callback contract.
- [x] 출력: surface kind와 Markdown change callback contract.
- [x] 성공 조건: contract module이 React, CodeMirror, Milkdown, ProseMirror, DOM runtime type을 import하지 않는다.
- [x] 실패 조건: common package 또는 usecase/Rust 계층에 editor runtime type이 누출된다.

### Functional Unit 2

- [x] 구현할 기능: 현재 WYSIWYG default surface가 contract의 default surface kind를 사용한다.
- [x] 입력: 기존 `DesktopDocumentAuthoringSnapshot`.
- [x] 출력: 기존과 동일한 `data-editor-surface="wysiwyg"` markup.
- [x] 성공 조건: 사용자-facing markup과 기존 WYSIWYG block rendering이 변하지 않는다.
- [x] 실패 조건: 문서 화면이 Milkdown 또는 별도 viewer/editor mode로 바뀐다.

### Functional Unit 3

- [x] 구현할 기능: CodeMirror source modal을 plain text source surface boundary로 분리 명명한다.
- [x] 입력: source modal open 상태, Markdown body.
- [x] 출력: modal open 상태에서만 CodeMirror host가 mount된다.
- [x] 성공 조건: default surface에는 CodeMirror host가 없고, source modal open 시에만 raw Markdown source editor가 존재한다.
- [x] 실패 조건: CodeMirror가 default document surface에 항상 mount되거나 Markdown marker를 숨긴다.

## 5. Architecture Notes

- [x] 변경되는 계층은 `apps/desktop` presentation adapter와 테스트다.
- [x] 도메인, 유스케이스, 어댑터, 인프라 책임을 구분한다. 이번 태스크는 도메인/유스케이스/Rust 인프라를 변경하지 않는다.
- [x] 의존성 방향은 desktop adapter가 editor contract를 소비하는 방향이다.
- [x] 외부 시스템 접근은 추가하지 않는다.
- [x] `DocumentEditorSurfaceAdapter`와 source surface option type을 desktop adapter 가까이에 정의한다.
- [x] 전역 상태, 숨겨진 I/O, 암묵적 설정 접근을 추가하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정 파일 의존을 추가하지 않는다.
- [x] 환경 값을 새로 읽지 않는다.
- [x] 최초 수신 이후 환경 값을 전역 상수처럼 사용하지 않는다.
- [x] editor provider를 환경 변수, localStorage, runtime switch로 바꾸지 않는다.
- [x] 프로세스 중간에 editor provider를 변경하는 설정 API를 만들지 않는다.
- [x] 런타임 중간 재설정, 동적 환경 변경, 숨겨진 설정 조회를 금지한다.

## 7. Logging Requirements

### Product Log

- [x] Product Log를 추가하지 않는다. 이번 태스크는 사용자 영향 기능 변경이 아니다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.

### Development Log

- [x] Development Log를 추가하지 않는다.

## 8. State Machine Requirements

- [x] 이번 태스크에는 새 상태머신이 필요하지 않다.
- [x] 복잡한 내부 흐름을 암묵적 플래그 조합으로 추가하지 않는다.
- [x] 후속 Phase 2에서 `DocumentMarkdownSession` 상태머신을 정의한다.
- [x] 이번 태스크에서는 adapter lifecycle state 이름만 contract에 남긴다.
- [x] 실패 상태와 종료 상태 구현은 후속 Milkdown skeleton 태스크로 넘긴다.
- [x] 상태 전이 테스트는 후속 태스크에서 작성한다.

## 9. TDD Plan

- [x] 실패하는 테스트를 먼저 작성한다.
- [x] 테스트 대상은 desktop editor surface boundary와 runtime import guard다.
- [x] 정상 케이스 테스트: default WYSIWYG surface가 contract kind를 사용한다.
- [x] 실패 케이스 테스트: contract와 common editor package에 runtime imports가 있으면 실패한다.
- [x] 경계값 테스트: source modal closed/open 상태에서 CodeMirror host mount 여부를 검증한다.
- [x] 외부 의존성은 테스트 더블로 대체한다. DOM runtime mount는 render-to-static-markup 기반으로만 확인한다.
- [x] 설정 값 전달 방식 테스트: editor provider가 env/localStorage/window runtime switch로 선택되지 않는지 source scan으로 검증한다.
- [x] 로그 정책 검증 테스트: Product/Field/Development log 추가가 없음을 변경 검토로 확인한다.
- [x] 상태 전이 테스트는 이번 태스크 범위 밖으로 기록한다.
- [x] 테스트를 통과하는 최소 구현만 작성한다.
- [x] 테스트 통과 후 구조를 정리한다.

## 10. Implementation Checklist

- [x] 테스트 파일을 먼저 작성한다.
- [x] 실패하는 테스트를 확인한다.
- [x] 최소 구현을 작성한다.
- [x] 계층 간 의존성을 확인한다.
- [x] 외부 의존성이 경계 계층에만 있는지 확인한다.
- [x] 설정 값 전달 방식이 명시적인지 확인한다.
- [x] 필요한 로그를 정책에 맞게 추가한다.
- [x] 상태 관리가 필요한 경우 명시적 상태 전이로 구현한다.
- [x] 중복과 구조 문제를 정리한다.
- [x] 모든 관련 테스트를 실행한다.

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

- [x] 수행한 변경 사항을 요약한다.
  - `apps/desktop/src/document_editor_surface_contract.ts`를 추가해 desktop-only editor surface 계약을 정의했다.
  - 현재 WYSIWYG surface가 `DEFAULT_DOCUMENT_EDITOR_SURFACE_KIND`를 사용하도록 연결했다.
  - CodeMirror source modal prop contract를 `onMarkdownChange`로 명명하고 `data-source-surface="plain-text-markdown"`를 추가했다.
- [x] 생성하거나 수정한 파일을 기록한다.
  - 생성: `apps/desktop/src/document_editor_surface_contract.ts`
  - 생성: `apps/desktop/tests/desktop_editor_surface_boundary_tests.ts`
  - 수정: `apps/desktop/src/react_document_authoring_workbench.ts`
  - 수정: `apps/desktop/tests/desktop_react_authoring_workbench_tests.ts`
  - 수정: `README.md`에는 이전 사용자 요청의 라이브러리 라이선스 표가 남아 있다.
- [x] 실행한 테스트 명령과 결과를 기록한다.
  - `node --experimental-strip-types --test apps/desktop/tests/desktop_editor_surface_boundary_tests.ts`: 5 pass.
  - `node --experimental-strip-types --test apps/desktop/tests/desktop_editor_surface_boundary_tests.ts apps/desktop/tests/desktop_react_authoring_workbench_tests.ts apps/desktop/tests/desktop_codemirror_adapter_contract_tests.ts packages/editor/tests/wysiwyg_markdown_presentation_tests.ts`: 65 pass.
- [x] 검증한 항목을 기록한다.
  - Contract module에 React, CodeMirror, Milkdown, ProseMirror, DOM runtime import가 없다.
  - Default surface는 기존처럼 `wysiwyg`다.
  - Source surface는 explicit modal open 상태에서만 렌더링된다.
  - `packages/editor`는 editor runtime dependency 없이 유지된다.
- [x] 남은 위험 요소를 기록한다.
  - 아직 Milkdown dependency와 skeleton adapter는 없다.
  - `DocumentMarkdownSession` revision guard는 후속 태스크에서 구현해야 한다.
- [x] 후속 태스크에서 이어받아야 할 내용을 기록한다.
  - Phase 2에서 Milkdown dependency를 desktop adapter에만 추가하고 skeleton lifecycle/state tests를 작성한다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 도달했는지 확인한다.
- [x] 도달했다면 추가 태스크를 생성하지 않는다.
- [x] 도달하지 못했다면 남은 목표를 정리한다.
- [x] 남은 목표 중 가장 우선순위가 높은 작업을 선택한다.
- [x] 다음 태스크가 기능 2~3개 단위를 넘지 않도록 범위를 제한한다.
- [x] 다음 태스크가 테스트와 검증을 포함하도록 정의한다.
- [x] 다음 태스크가 `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 태스크 파일명을 결정한다.
- [x] 다음 태스크를 `taskXXX.md`로 생성한다.
- [ ] 다음 태스크 생성을 완료한 뒤 즉시 실행을 시작한다.

## 14. Stop Conditions

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
