# Task 009. Milkdown Runtime Mount and Markdown Export

## 1. Task Purpose

- [x] Milkdown adapter skeleton을 실제 DOM runtime mount가 가능한 adapter로 전환한다.
- [x] 이 태스크는 `.tasks/plan.md` Phase 5의 `onBodyChange`는 Milkdown markdown export 결과만 전달한다, external `snapshot.body` 변경 시 Milkdown surface를 update한다 항목에 기여한다.
- [x] 완료 후 Milkdown surface는 빈 placeholder가 아니라 실제 Milkdown editor runtime을 mount하고 Markdown source를 export할 수 있어야 한다.

## 2. Current Context

- [x] 현재 workbench default surface는 `data-editor-surface="milkdown"`으로 전환되었다.
- [x] 현재 `ReactMilkdownDocumentSurface`는 host div와 Cabinet syntax action button만 렌더링하며 Milkdown runtime을 mount하지 않는다.
- [x] 현재 `MilkdownDocumentSurfaceAdapter`는 lifecycle, body, revision, Cabinet syntax action만 갖고 실제 editor instance를 생성하지 않는다.
- [x] Milkdown 7.21.3 dependency와 round-trip fixture gate는 이미 추가되어 있다.
- [x] 제약 사항: Milkdown/ProseMirror type은 desktop Milkdown adapter 파일에만 머물러야 하며 `packages/editor`, usecase, Rust/Tauri로 누출되면 안 된다.

## 3. Scope

### Included

- [x] `MilkdownDocumentSurfaceAdapter.mount(root)`를 추가하고 DOM root에 Milkdown runtime을 생성한다.
- [x] `MilkdownDocumentSurfaceAdapter.exportMarkdown()`를 추가하고 현재 Milkdown 문서를 Markdown source로 반환한다.
- [x] `applyMarkdownBody(body, revision)`가 mounted Milkdown runtime에 외부 Markdown을 반영하도록 한다.

### Excluded

- [x] toolbar command bridge 구현은 후속 태스크로 넘긴다.
- [x] CodeMirror source modal conflict UI 구현은 후속 태스크로 넘긴다.
- [x] legacy WYSIWYG dead code 제거는 Phase 6로 넘긴다.

## 4. Functional Units

이번 태스크는 기능 3개 단위로만 구성한다.

### Functional Unit 1

- [x] Milkdown editor runtime을 DOM root에 mount한다.
- [x] 입력은 `HTMLElement root`, 현재 Markdown body, read-only flag다.
- [x] 성공 조건은 lifecycle이 `Ready`가 되고 root에 Milkdown editable DOM이 생성되는 것이다.
- [x] 실패 조건은 Milkdown create 실패 시 lifecycle이 `Failed`가 되고 저장 body를 변경하지 않는 것이다.

### Functional Unit 2

- [x] 현재 Milkdown runtime에서 Markdown source를 export한다.
- [x] 입력은 mounted adapter다.
- [x] 출력은 canonical Markdown source string이다.
- [x] 실패 조건은 destroyed/failed/unmounted 상태에서 마지막 안전한 `currentBody`를 반환하는 것이다.

### Functional Unit 3

- [x] 외부 Markdown body update를 mounted Milkdown runtime에 적용한다.
- [x] 입력은 `body`, `revision`이다.
- [x] 성공 조건은 `currentBody`, `currentRevision`, Milkdown export 결과가 같은 body로 갱신되는 것이다.
- [x] 실패 조건은 destroyed 상태에서 no-op이 되는 것이다.

## 5. Architecture Notes

- [x] 변경 계층은 desktop presentation adapter와 desktop React host다.
- [x] Domain/usecase/storage/Rust/Tauri 계층은 변경하지 않는다.
- [x] Milkdown runtime import는 `apps/desktop/src/milkdown_document_surface.ts`에만 둔다.
- [x] React host는 adapter의 `mount/destroy`만 호출하고 Milkdown concrete type을 import하지 않는다.
- [x] 외부 시스템 접근은 없다. DOM mount는 desktop UI boundary 안에서만 수행한다.
- [x] 전역 상태, 숨겨진 I/O, 암묵적 설정 접근을 추가하지 않는다.

## 6. Configuration Rules

- [x] editor provider 환경 변수나 설정 파일을 추가하지 않는다.
- [x] Milkdown은 user setting 없이 기본 surface다.
- [x] runtime 중간에 provider를 변경하는 API를 만들지 않는다.
- [x] 테스트는 명시적 adapter option과 happy-dom root를 사용한다.

## 7. Logging Requirements

### Product Log

- [x] 이 태스크에서는 Product Log를 추가하지 않는다. export failure UI는 후속 태스크에서 다룬다.

### Field Debug Log

- [x] 이 태스크에서는 Field Debug Log를 추가하지 않는다.

### Development Log

- [x] 이 태스크에서는 Development Log를 추가하지 않는다.

## 8. State Machine Requirements

- [x] 기존 adapter lifecycle state를 사용한다.
- [x] `Idle -> Mounting -> Ready`, `Ready -> Updating -> Ready`, `Any -> Destroyed`, `Mounting -> Failed` 전이를 테스트한다.
- [x] 복잡한 boolean flag 조합을 만들지 않는다.

## 9. TDD Plan

- [x] 실패하는 runtime mount 테스트를 먼저 작성한다.
- [x] mounted adapter가 Markdown을 export하는 정상 케이스를 작성한다.
- [x] mounted adapter가 external Markdown update를 Milkdown runtime에 반영하는 테스트를 작성한다.
- [x] destroyed adapter가 mount/update를 no-op 또는 안전 반환하는 테스트를 작성한다.
- [x] React component가 adapter mount/destroy를 호출하되 Milkdown runtime import를 직접 갖지 않는 source guard를 유지한다.
- [x] 외부 의존성은 happy-dom DOM root와 fake callback으로 대체한다.

## 10. Implementation Checklist

- [x] 테스트 파일을 먼저 작성한다.
- [x] 실패하는 테스트를 확인한다.
- [x] 최소 구현을 작성한다.
- [x] 계층 간 의존성을 확인한다.
- [x] 외부 의존성이 desktop Milkdown adapter 경계에만 있는지 확인한다.
- [x] 설정 값 전달 방식이 명시적인지 확인한다.
- [x] 로그를 추가하지 않아도 되는지 확인한다.
- [x] lifecycle 전이가 명시적인지 확인한다.
- [x] 모든 관련 테스트를 실행한다.

## 11. Validation Checklist

- [x] 기능 요구사항이 충족되었다.
- [x] 테스트가 모두 통과한다.
- [x] 실패 테스트가 먼저 작성되었다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.
- [x] 유스케이스가 변경되지 않았다.
- [x] 외부 환경 값이 런타임 중간에 재조회되지 않는다.
- [x] 외부 환경 값이 전역 상수처럼 사용되지 않는다.
- [x] 로그 정책 위반 로그가 추가되지 않았다.
- [x] 복잡한 흐름이 lifecycle transition으로 표현되었다.
- [x] 기능 변경과 정리 작업이 가능한 한 분리되었다.

## 12. Completion Report

- [x] `MilkdownDocumentSurfaceAdapter`에 `mount`, `exportMarkdown`, mounted `applyMarkdownBody`, async `destroy`를 추가했다.
- [x] `ReactMilkdownDocumentSurface`가 `ref`와 `useEffect`로 adapter mount/destroy를 호출하도록 연결했다.
- [x] Milkdown test DOM helper를 export해서 runtime adapter test에서 재사용했다.
- [x] 생성/수정 파일: `apps/desktop/src/milkdown_document_surface.ts`, `apps/desktop/src/react_milkdown_document_surface.ts`, `apps/desktop/tests/desktop_milkdown_runtime_mount_tests.ts`, `apps/desktop/tests/support/milkdown_roundtrip_support.ts`, `.tasks/task009.md`.
- [x] 실행한 테스트: `node --experimental-strip-types --test apps/desktop/tests/desktop_milkdown_runtime_mount_tests.ts apps/desktop/tests/react_milkdown_document_surface_tests.ts apps/desktop/tests/desktop_milkdown_skeleton_tests.ts apps/desktop/tests/milkdown_markdown_roundtrip_tests.ts apps/desktop/tests/desktop_react_authoring_workbench_tests.ts` 통과.
- [x] 남은 위험 요소: 실제 user edit transaction의 `markdownUpdated` listener 검증, toolbar command bridge, source conflict UI는 후속 태스크가 필요하다.
- [x] 후속 태스크: Milkdown runtime edit callback과 source modal latest body/revision sync를 검증한다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표에는 아직 도달하지 않았다.
- [x] 남은 목표는 Milkdown edit -> `onBodyChange`, source modal sync, toolbar bridge, export failure recovery, legacy cleanup이다.
- [x] 다음 우선순위는 실제 Milkdown edit transaction이 `onBodyChange`로 연결되고 source modal이 최신 body를 여는지 검증하는 것이다.
- [x] 다음 태스크는 기능 2~3개 단위로 제한한다.
- [x] 다음 태스크는 테스트와 검증을 포함한다.
- [x] 다음 태스크는 `AGENTS.md` 원칙과 충돌하지 않는다.
- [x] 다음 파일명은 `.tasks/task010.md`다.

## 14. Stop Conditions

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
