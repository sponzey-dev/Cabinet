# Task 008. Workbench Default Surface Switch to Milkdown Host

## 1. Task Purpose

- [x] 이 태스크의 목적은 Document workbench 기본 문서 surface를 legacy WYSIWYG renderer에서 React Milkdown host로 전환하는 것이다.
- [x] 이 태스크는 `.tasks/plan.md`의 `Phase 5. Milkdown Unified Surface Integration` 중 default document surface 교체, legacy `data-wysiwyg-block` default markup 제거, plain text modal 유지에 기여한다.
- [x] 완료 후 기본 문서 화면은 `data-editor-surface="milkdown"`을 렌더링하고 CodeMirror 원문 편집 modal은 기존처럼 별도 action으로만 열린다.

## 2. Current Context

- [x] Task 007에서 `ReactMilkdownDocumentSurface` host component를 추가했다.
- [x] `react_document_authoring_workbench.ts`는 `createWysiwygMarkdownPresentationModel`과 `renderWysiwygBlock`을 기본 path에서 사용하고 있었고, 이 태스크에서 default path에서 제거했다.
- [x] 기존 tests는 WYSIWYG marker와 inline patch 동작을 기본 surface로 검증하고 있었고, Milkdown host 기준으로 갱신했다.
- [x] 이번 태스크는 default surface 전환에 맞춰 React tests를 Milkdown host 기준으로 갱신한다.

## 3. Scope

### Included

- [x] Workbench default authoring surface를 `ReactMilkdownDocumentSurface`로 교체한다.
- [x] 기본 markup에서 `data-editor-surface="milkdown"`과 `data-milkdown-host`가 보이는지 테스트한다.
- [x] plain text CodeMirror modal이 `plainTextEditorOpen`일 때만 열리고 canonical body를 유지하는지 테스트한다.

### Excluded

- [x] 실제 Milkdown DOM editor mount와 markdown export listener 구현은 하지 않는다.
- [x] toolbar command bridge 구현은 하지 않는다.
- [x] legacy helper 함수 제거는 Phase 6 Tidy First에서 처리한다.

## 4. Functional Units

### Functional Unit 1

- [x] 구현할 기능: default document surface switch.
- [x] 입력: document snapshot body/revision.
- [x] 출력: Milkdown host surface adapter.
- [x] 성공 조건: default markup에 `data-editor-surface="milkdown"`이 있고 legacy `data-wysiwyg-block`이 없다.
- [x] 실패 조건: Search/Document/Graph/Assets/History context layout이 깨진다.

### Functional Unit 2

- [x] 구현할 기능: Cabinet syntax safe chip rendering through adapter.
- [x] 입력: wikilink, asset reference, callout/raw fallback이 포함된 Markdown body.
- [x] 출력: safe labels and source fallback button.
- [x] 성공 조건: internal IDs/source syntax/file path가 일반 UI에 노출되지 않는다.
- [x] 실패 조건: `asset-id`, `.md`, raw Markdown syntax가 default surface text로 노출된다.

### Functional Unit 3

- [x] 구현할 기능: CodeMirror source modal 유지.
- [x] 입력: `plainTextEditorOpen`.
- [x] 출력: source modal and CodeMirror host.
- [x] 성공 조건: modal이 닫힌 기본 surface에서는 CodeMirror host가 없고, 열린 경우 canonical body를 전달한다.
- [x] 실패 조건: default surface가 source modal과 별도 body owner를 만든다.

## 5. Architecture Notes

- [x] 변경 계층은 desktop React presentation adapter와 tests다.
- [x] 도메인/usecase/storage/Tauri transport는 변경하지 않는다.
- [x] React workbench는 Milkdown concrete type을 직접 조작하지 않고 adapter contract와 React host를 사용한다.
- [x] 외부 시스템 접근은 추가하지 않는다.
- [x] Milkdown adapter dependency는 workbench render에서 명시적으로 구성한다.
- [x] 전역 상태, 숨겨진 I/O, 암묵적 설정 접근을 피한다.

## 6. Configuration Rules

- [x] 외부 설정 파일을 추가하지 않는다.
- [x] 환경 값을 읽지 않는다.
- [x] hidden editor provider switch를 만들지 않는다.
- [x] Milkdown surface를 기본값으로 직접 구성한다.
- [x] 프로세스 중간에 설정 값을 삽입하거나 변경하지 않는다.
- [x] 런타임 중간 provider 변경을 만들지 않는다.

## 7. Logging Requirements

### Product Log

- [x] Product Log를 추가하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.

### Development Log

- [x] Development Log를 추가하지 않는다.

## 8. State Machine Requirements

- [x] 새 제품 상태머신을 추가하지 않는다.
- [x] adapter lifecycle state를 React host에 표시한다.
- [x] source modal state는 기존 `plainTextEditorOpen` 명시 상태를 유지한다.
- [x] source conflict/session guard는 기존 `DocumentMarkdownSession` 태스크의 후속 작업으로 남긴다.

## 9. TDD Plan

- [x] 실패하는 테스트를 먼저 수정/작성한다.
- [x] 정상 케이스 테스트: default Milkdown host, no CodeMirror by default, source modal open.
- [x] 실패 케이스 테스트: legacy WYSIWYG data marker not in default markup.
- [x] 경계값 테스트: unsafe source/internal IDs not exposed in default surface.
- [x] 외부 의존성은 React static render and fake callbacks로 대체한다.
- [x] source scan으로 hidden provider/env/log/I/O 금지를 검증한다.
- [x] 테스트를 통과하는 최소 구현만 작성한다.
- [x] 테스트 통과 후 구조를 정리한다.

## 10. Implementation Checklist

- [x] 테스트 파일을 먼저 수정/작성한다.
- [x] 실패하는 테스트를 확인한다.
- [x] 최소 구현을 작성한다.
- [x] 계층 간 의존성을 확인한다.
- [x] 외부 의존성이 경계 계층에만 있는지 확인한다.
- [x] 설정 값 전달 방식이 명시적인지 확인한다.
- [x] 로그를 추가하지 않는다.
- [x] 기존 plain text modal contract를 유지한다.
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

- [x] 수행한 변경 사항: Document workbench 기본 surface를 `ReactMilkdownDocumentSurface`로 전환하고, 관련 tests를 Milkdown host 기준으로 갱신했다.
- [x] 생성하거나 수정한 파일: `apps/desktop/src/react_document_authoring_workbench.ts`, `apps/desktop/src/document_editor_surface_contract.ts`, `apps/desktop/tests/desktop_react_authoring_workbench_tests.ts`, `apps/desktop/tests/desktop_editor_surface_boundary_tests.ts`, `.tasks/task008.md`.
- [x] 실행한 테스트 명령과 결과: authoring 단위 테스트 43개 통과, Milkdown migration 관련 회귀 묶음 89개 통과.
- [x] 검증한 항목: default `data-editor-surface="milkdown"`, no default CodeMirror, no legacy WYSIWYG marker, source modal 유지, unsafe source 비노출.
- [x] 남은 위험 요소: 실제 Milkdown DOM editor mount와 markdown export listener가 아직 없으므로 사용자가 본문을 Milkdown surface에서 직접 수정하는 기능은 다음 태스크 대상이다.
- [x] 후속 태스크에서 이어받아야 할 내용: `ReactMilkdownDocumentSurface`에 실제 adapter mount lifecycle과 Milkdown markdown export listener를 연결한다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 도달했는지 확인한다.
- [x] 도달했다면 추가 태스크를 생성하지 않는다.
- [x] 도달하지 못했다면 남은 목표를 정리한다.
- [x] 남은 목표 중 가장 우선순위가 높은 작업을 선택한다.
- [x] 다음 태스크가 기능 2~3개 단위를 넘지 않도록 범위를 제한한다.
- [x] 다음 태스크가 테스트와 검증을 포함하도록 정의한다.
- [x] 다음 태스크가 `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 태스크 파일명을 결정한다.
- [ ] 다음 태스크를 `taskXXX.md`로 생성한다.
- [ ] 다음 태스크 생성을 완료한 뒤 즉시 실행을 시작한다.

## 14. Stop Conditions

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] 실제 Milkdown DOM editor mount 없이는 더 진행할 수 없는 지점에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
