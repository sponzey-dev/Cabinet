# Task 014. Update Project Documents for Milkdown Surface

## 1. Task Purpose

- [x] 현재 구현된 Milkdown 기본 문서 surface와 CodeMirror 원문 modal 기준으로 주요 문서를 업데이트한다.
- [x] 이 태스크는 `.tasks/plan.md` Phase 6의 문서와 tests가 새 구조를 반영한다 항목에 기여한다.
- [x] 완료 후 README, PROJECT, AGENTS, MD-RESEARCH가 자체 React WYSIWYG default path를 현재 기준으로 설명하지 않아야 한다.

## 2. Current Context

- [x] Task 009-012에서 Milkdown runtime mount, command bridge, recovery banner가 구현되었다.
- [x] Task 013에서 desktop authoring React source의 legacy WYSIWYG renderer가 제거되었다.
- [x] README/PROJECT/AGENTS에 남아 있던 일반 WYSIWYG 또는 React 기반 WYSIWYG 표현을 현재 구현 기준으로 정리했다.

## 3. Scope

### Included

- [x] README current state와 core document experience를 Milkdown 기준으로 수정한다.
- [x] PROJECT current baseline과 UI/UX 목표를 Milkdown + CodeMirror source modal 기준으로 수정한다.
- [x] AGENTS editor 규칙을 Milkdown presentation adapter와 CodeMirror source modal 기준으로 명확히 수정한다.
- [x] MD-RESEARCH에 Milkdown 채택/구현 상태를 추가한다.

### Excluded

- [x] plan.md 자체 phase rewrite는 하지 않는다.
- [x] package manifest 변경은 하지 않는다.
- [x] 새 기능 구현은 하지 않는다.

## 4. Functional Units

### Functional Unit 1

- [x] 사용자-facing 제품 문서의 editor 설명을 업데이트한다.
- [x] 성공 조건은 사용자가 README/PROJECT만 읽어도 기본 문서 화면이 Milkdown임을 이해하는 것이다.
- [x] 실패 조건은 자체 React WYSIWYG가 현재 default처럼 설명되는 것이다.

### Functional Unit 2

- [x] 개발 규칙 문서의 editor boundary를 업데이트한다.
- [x] 성공 조건은 AGENTS가 Milkdown runtime type 누출 금지와 CodeMirror source modal 유지 규칙을 명확히 표현하는 것이다.
- [x] 실패 조건은 WYSIWYG 구현체가 불명확하게 남는 것이다.

## 5. Architecture Notes

- [x] 문서 변경만 수행한다.
- [x] 코드 동작은 변경하지 않는다.
- [x] Clean Architecture, 설정, 로그 정책은 기존 기준을 유지한다.

## 6. Configuration Rules

- [x] 문서에 hidden editor provider switch를 추가하지 않는다.
- [x] 기본 editor는 설정 없이 Milkdown이라고 명시한다.

## 7. Logging Requirements

### Product Log

- [x] 로그 변경 없음.

### Field Debug Log

- [x] 로그 변경 없음.

### Development Log

- [x] 로그 변경 없음.

## 8. State Machine Requirements

- [x] 문서 변경만 수행하므로 상태머신 변경 없음.

## 9. TDD Plan

- [x] 문서 source scan을 수동 `rg`로 검증한다.
- [x] 관련 Node tests를 실행해 문서 변경이 code tests를 깨지 않는지 확인한다.

## 10. Implementation Checklist

- [x] README를 업데이트한다.
- [x] PROJECT를 업데이트한다.
- [x] AGENTS를 업데이트한다.
- [x] MD-RESEARCH를 업데이트한다.
- [x] 문서 내 충돌 표현을 `rg`로 확인한다.
- [x] 관련 테스트를 실행한다.

## 11. Validation Checklist

- [x] 문서가 Milkdown 기본 surface를 설명한다.
- [x] CodeMirror는 원문 편집 modal 전용으로 설명된다.
- [x] canonical Markdown 저장 원칙이 유지된다.
- [x] 테스트가 통과한다.

## 12. Completion Report

- [x] 수행한 변경 사항: README, PROJECT, AGENTS, MD-RESEARCH의 editor 설명을 Milkdown 기본 surface와 CodeMirror 원문 modal 기준으로 업데이트했다.
- [x] 수정한 파일: `README.md`, `PROJECT.md`, `AGENTS.md`, `MD-RESEARCH.md`, `.tasks/task014.md`.
- [x] 실행한 검증 명령: `rg -n "React 기반 WYSIWYG|기존 React WYSIWYG는 adapter|editor core skeleton|mode-wysiwyg" README.md PROJECT.md AGENTS.md MD-RESEARCH.md apps/desktop/src apps/desktop/tests` no matches. `node --experimental-strip-types --test apps/desktop/tests/desktop_react_authoring_workbench_tests.ts apps/desktop/tests/desktop_editor_surface_boundary_tests.ts apps/desktop/tests/react_milkdown_document_surface_tests.ts apps/desktop/tests/desktop_milkdown_skeleton_tests.ts` 통과, 61 tests pass.
- [x] 남은 위험 요소: packaged `.app` 수준에서 실제 Milkdown editing visual/smoke evidence는 아직 별도 실행하지 않았다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표에 아직 완전히 도달하지 않았다.
- [x] 다음 우선순위 작업은 Phase 7 packaged app verification/readiness 점검이다.

## 14. Stop Conditions

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
