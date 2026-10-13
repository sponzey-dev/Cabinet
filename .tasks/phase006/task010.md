# Task 010. Milkdown and Source Modal Sync Guard

## 1. Task Purpose

- [x] 외부 Markdown 적용이 Milkdown listener를 통해 다시 `onBodyChange`로 echo되지 않게 한다.
- [x] `원문 편집` modal이 열릴 때 항상 현재 canonical Markdown body를 표시하도록 고정한다.
- [x] 이 태스크 완료 후 source modal과 Milkdown surface는 독립 body owner가 아니라 같은 Markdown body를 공유한다.

## 2. Current Context

- [x] Task 009에서 Milkdown runtime mount, export, external body apply가 추가되었다.
- [x] 현재 listener가 programmatic `replaceAll` 변경을 user edit처럼 callback할 위험이 있다.
- [x] 현재 source modal은 `snapshot.body`를 받으며, Milkdown change callback이 부모 body update로 이어져야 최신 원문이 보장된다.
- [x] toolbar bridge, export failure recovery, legacy cleanup은 아직 남아 있다.

## 3. Scope

### Included

- [x] mounted adapter external update가 `onMarkdownChange`를 호출하지 않는 suppression guard를 추가한다.
- [x] source modal open path가 최신 `snapshot.body`를 CodeMirror source region에 전달하는 회귀 테스트를 보강한다.
- [x] Milkdown runtime listener와 source modal sync가 환경 설정, 로그, 저장소 접근 없이 adapter/UI boundary 안에서만 동작하는지 검증한다.

### Excluded

- [x] toolbar command bridge 구현은 후속 태스크로 넘긴다.
- [x] source conflict user-facing banner는 후속 태스크로 넘긴다.
- [x] legacy WYSIWYG 제거는 Phase 6로 넘긴다.

## 4. Functional Units

### Functional Unit 1

- [x] 외부 Markdown update echo suppression을 구현한다.
- [x] 입력은 `applyMarkdownBody(body, revision)`이다.
- [x] 성공 조건은 Milkdown runtime export는 바뀌지만 `onMarkdownChange` callback은 호출되지 않는 것이다.
- [x] 실패 조건은 external update가 user edit처럼 dirty callback을 발생시키는 것이다.

### Functional Unit 2

- [x] source modal이 최신 Markdown body를 표시하는 contract를 테스트한다.
- [x] 입력은 `plainTextEditorOpen=true`인 workbench snapshot이다.
- [x] 성공 조건은 default Milkdown surface에는 raw source가 노출되지 않고 source modal에는 최신 Markdown이 전달되는 것이다.
- [x] 실패 조건은 source modal이 오래된 body 또는 별도 body owner를 사용하는 것이다.

## 5. Architecture Notes

- [x] 변경 계층은 desktop Milkdown adapter와 desktop React tests다.
- [x] Domain/usecase/storage/Rust/Tauri는 변경하지 않는다.
- [x] Milkdown runtime type은 `milkdown_document_surface.ts` 밖으로 노출하지 않는다.
- [x] CodeMirror source modal은 plain text adapter로 유지한다.
- [x] 전역 상태, 숨겨진 I/O, 암묵적 설정 접근을 추가하지 않는다.

## 6. Configuration Rules

- [x] editor sync 동작을 환경 변수나 외부 설정으로 전환하지 않는다.
- [x] 테스트는 명시적 adapter option과 snapshot input을 사용한다.
- [x] 런타임 중간 설정 변경 API를 만들지 않는다.

## 7. Logging Requirements

### Product Log

- [x] 이 태스크에서는 Product Log를 추가하지 않는다.

### Field Debug Log

- [x] 이 태스크에서는 Field Debug Log를 추가하지 않는다.

### Development Log

- [x] 이 태스크에서는 Development Log를 추가하지 않는다.

## 8. State Machine Requirements

- [x] external apply는 `Ready -> Updating -> Ready` lifecycle로 표현한다.
- [x] source modal revision conflict state는 기존 `DocumentMarkdownSession` 정책을 유지한다.
- [x] boolean flag는 external update listener suppression에만 adapter 내부 일시 guard로 사용하고, 사용자-facing 절차 상태를 대체하지 않는다.

## 9. TDD Plan

- [x] external update echo failure test를 먼저 작성한다.
- [x] source modal latest body regression test를 작성한다.
- [x] 테스트를 통과하는 최소 구현을 작성한다.
- [x] 관련 테스트 묶음을 실행한다.

## 10. Implementation Checklist

- [x] 테스트 파일을 먼저 작성한다.
- [x] 실패하는 테스트를 확인한다.
- [x] 최소 구현을 작성한다.
- [x] adapter boundary에 Milkdown import가 갇혀 있는지 확인한다.
- [x] source modal이 CodeMirror 전용 boundary인지 확인한다.
- [x] 모든 관련 테스트를 실행한다.

## 11. Validation Checklist

- [x] external Markdown update가 callback echo를 만들지 않는다.
- [x] source modal은 최신 canonical body를 받는다.
- [x] 테스트가 모두 통과한다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.
- [x] 유스케이스가 변경되지 않았다.
- [x] 외부 환경 값이 런타임 중간에 재조회되지 않는다.
- [x] 로그 정책 위반 로그가 추가되지 않았다.

## 12. Completion Report

- [x] 수행한 변경 사항: React Milkdown host가 adapter 변경 시 이전 adapter destroy 후 새 adapter를 mount하도록 했다. mounted external Markdown update가 callback echo를 만들지 않는 회귀 테스트를 추가했다.
- [x] 수정한 파일: `apps/desktop/src/react_milkdown_document_surface.ts`, `apps/desktop/tests/react_milkdown_document_surface_tests.ts`, `apps/desktop/tests/desktop_milkdown_runtime_mount_tests.ts`, `.tasks/task010.md`.
- [x] 실행한 테스트: `node --experimental-strip-types --test apps/desktop/tests/desktop_milkdown_runtime_mount_tests.ts apps/desktop/tests/react_milkdown_document_surface_tests.ts apps/desktop/tests/desktop_milkdown_skeleton_tests.ts apps/desktop/tests/milkdown_markdown_roundtrip_tests.ts apps/desktop/tests/desktop_react_authoring_workbench_tests.ts apps/desktop/tests/desktop_editor_surface_boundary_tests.ts` 통과, 67 tests pass.
- [x] 남은 위험 요소: 실제 사용자 입력 transaction의 `markdownUpdated` callback 검증과 toolbar command bridge는 아직 구현되지 않았다.
- [x] 후속 태스크: Milkdown edit callback 테스트 경로와 formatting command bridge를 구현한다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표에 아직 도달하지 않았다.
- [x] 남은 목표 중 가장 우선순위가 높은 작업은 toolbar command bridge와 user edit callback 경로다.
- [x] 다음 태스크가 기능 2~3개 단위를 넘지 않도록 범위를 제한한다.
- [x] 다음 태스크가 테스트와 검증을 포함하도록 정의한다.

## 14. Stop Conditions

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
