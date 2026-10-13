# Task 002. Milkdown Dependency Skeleton and Source Session State

## 1. Task Purpose

- [x] 이 태스크의 목적은 Milkdown runtime을 desktop adapter 경계에만 추가하고, 제품 기본 UI에 연결하지 않는 skeleton adapter와 `DocumentMarkdownSession` pure state model을 만드는 것이다.
- [x] 이 태스크는 `.tasks/plan.md`의 `Phase 2. Milkdown Dependency and Adapter Skeleton`에 기여한다.
- [x] 완료 후 프로젝트는 Milkdown import boundary, adapter lifecycle state, CodeMirror source surface sync command를 테스트로 고정한다.

## 2. Current Context

- [x] Task 001에서 desktop-only `DocumentEditorSurfaceAdapter` contract를 추가했고 관련 테스트 65개가 통과했다.
- [x] 현재 제품 기본 surface는 여전히 기존 WYSIWYG이며 Milkdown dependency는 아직 없다.
- [x] 다음 단계로 Milkdown dependency를 desktop package에만 추가하고 제품 UI에는 연결하지 않는 skeleton adapter가 필요하다.
- [x] 현재 확인된 제약 사항은 canonical Markdown source 유지, runtime provider switch 금지, `packages/editor`/Rust 계층에 Milkdown type 누출 금지다.

## 3. Scope

### Included

- [x] Milkdown 관련 package set을 npm metadata로 확인하고 `apps/desktop/package.json`에만 추가한다.
- [x] `apps/desktop/src/milkdown_document_surface.ts` skeleton adapter와 lifecycle state transition을 추가한다.
- [x] `apps/desktop/src/document_markdown_session.ts` pure model로 source/Milkdown Markdown sync command와 revision guard를 추가한다.

### Excluded

- [x] 기본 document surface를 Milkdown으로 바꾸지 않는다.
- [x] Cabinet Wikilink/asset Milkdown plugin은 구현하지 않는다.
- [x] Milkdown DOM mount와 real ProseMirror editor instance 생성은 skeleton contract 뒤 후속 태스크에서 확장한다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: Milkdown dependency를 desktop adapter package에만 추가한다.
- [x] 입력: npm metadata로 확인한 package name, version, license.
- [x] 출력: `apps/desktop/package.json` dependency와 lockfile 갱신.
- [x] 성공 조건: `@milkdown/*` dependency가 root/common packages가 아니라 desktop app에만 선언된다.
- [x] 실패 조건: `packages/editor`, `packages/ui`, Rust crate 또는 root runtime path가 Milkdown runtime에 의존한다.

### Functional Unit 2

- [x] 구현할 기능: `MilkdownDocumentSurfaceAdapter` skeleton과 lifecycle transition을 추가한다.
- [x] 입력: Markdown body, document id, revision, callbacks.
- [x] 출력: adapter lifecycle state, `applyMarkdownBody`, `focus`, `destroy` contract.
- [x] 성공 조건: skeleton은 제품 UI에 연결되지 않고 lifecycle tests로 검증된다.
- [x] 실패 조건: default WYSIWYG path가 Milkdown으로 바뀌거나 hidden provider switch가 생긴다.

### Functional Unit 3

- [x] 구현할 기능: `DocumentMarkdownSession`으로 Milkdown/source surface sync state를 정의한다.
- [x] 입력: initial Markdown body, revision, surface event.
- [x] 출력: next body, next revision, sync command, error code.
- [x] 성공 조건: source modal open 후 Milkdown 변경이 있으면 stale source apply를 silent overwrite하지 않는다.
- [x] 실패 조건: CodeMirror source surface가 저장소에 직접 쓰거나 Milkdown/source가 별도 body를 유지한다.

## 5. Architecture Notes

- [x] 변경되는 계층은 `apps/desktop` package manifest, desktop presentation adapter, desktop tests다.
- [x] 도메인, 유스케이스, 포트, Rust/Tauri 저장 계층은 변경하지 않는다.
- [x] Milkdown imports는 `apps/desktop/src/milkdown_*`와 Milkdown-specific tests에만 허용한다.
- [x] `DocumentMarkdownSession`은 pure TypeScript module이며 React, DOM, Milkdown, CodeMirror type을 import하지 않는다.
- [x] 외부 시스템 접근은 npm install/build-time dependency resolution에만 한정된다.
- [x] 인터페이스는 desktop adapter 가까이에 유지한다.

## 6. Configuration Rules

- [x] 외부 설정 파일을 추가하지 않는다.
- [x] 환경 값을 새로 읽지 않는다.
- [x] editor provider를 환경 변수, localStorage, window global, runtime config로 선택하지 않는다.
- [x] Milkdown plugin set은 skeleton factory construction 인자로 명시한다.
- [x] 프로세스 중간에 editor provider를 변경하는 API를 만들지 않는다.
- [x] 테스트는 명시적 factory/input object를 사용한다.

## 7. Logging Requirements

### Product Log

- [x] Product Log를 추가하지 않는다. 제품 기본 UI에 연결하지 않는 skeleton 작업이다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.

### Development Log

- [x] Development Log를 추가하지 않는다. lifecycle 검증은 테스트 assertion으로 처리한다.

## 8. State Machine Requirements

- [x] `MilkdownAdapterLifecycleState`를 명시한다.
- [x] `DocumentMarkdownSessionState`를 명시한다.
- [x] 상태 목록: `Clean`, `DirtyFromMilkdown`, `DirtyFromSource`, `SourceOpenWithRevision`, `SourceConflict`, `Saving`, `SaveFailed`.
- [x] 이벤트 목록: `MilkdownMarkdownChanged`, `SourceSurfaceOpened`, `SourceMarkdownChanged`, `SaveRequested`, `SaveSucceeded`, `SaveFailed`, `DestroyRequested`.
- [x] 전이 조건은 revision guard를 포함한다.
- [x] 실패 상태는 `SourceConflict`, `SaveFailed`다.
- [x] 상태 전이를 pure function으로 테스트 가능하게 만든다.

## 9. TDD Plan

- [x] 실패하는 테스트를 먼저 작성한다.
- [x] 테스트 대상은 Milkdown import boundary, skeleton lifecycle, `DocumentMarkdownSession` revision guard다.
- [x] 정상 케이스 테스트: source change가 `ApplyToMilkdown` command와 incremented revision을 반환한다.
- [x] 실패 케이스 테스트: source open 후 Milkdown 변경이 있으면 stale source apply가 `SourceConflict`를 반환한다.
- [x] 경계값 테스트: same body update는 revision을 증가시키지 않고 `Noop`을 반환한다.
- [x] 외부 의존성은 fake mount handle과 pure state tests로 대체한다.
- [x] 설정 값 전달 방식 테스트: env/localStorage/window switch가 없는지 source scan한다.
- [x] 로그 정책 검증 테스트: skeleton이 로그를 추가하지 않음을 source review로 확인한다.
- [x] 상태 전이 테스트를 작성한다.
- [x] 테스트를 통과하는 최소 구현만 작성한다.
- [x] 테스트 통과 후 구조를 정리한다.

## 10. Implementation Checklist

- [x] 테스트 파일을 먼저 작성한다.
- [x] 실패하는 테스트를 확인한다.
- [x] Milkdown package metadata를 확인한다.
- [x] desktop package dependency와 lockfile을 갱신한다.
- [x] 최소 skeleton adapter를 작성한다.
- [x] `DocumentMarkdownSession` pure transition을 작성한다.
- [x] import boundary를 확인한다.
- [x] 설정 값 전달 방식이 명시적인지 확인한다.
- [x] 로그를 추가하지 않는다.
- [x] 모든 관련 테스트를 실행한다.

## 11. Validation Checklist

- [x] 기능 요구사항이 충족되었다.
- [x] 테스트가 모두 통과한다.
- [x] 실패 테스트가 먼저 작성되었다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.
- [x] 유스케이스가 명시적 입력과 출력을 가진다.
- [x] 외부 환경 값이 런타임 중간에 재조회되지 않는다.
- [x] 외부 환경 값이 전역 상수처럼 사용되지 않는다.
- [x] Product Log, Field Debug Log, Development Log 정책과 충돌하지 않는다.
- [x] 개발용 로그가 프로덕션 기본 동작에 포함되지 않는다.
- [x] 복잡한 흐름이 명시적 상태로 표현되었다.
- [x] 리팩터링과 기능 변경이 가능한 한 분리되었다.

## 12. Completion Report

- [x] 수행한 변경 사항을 요약한다.
  - npm metadata로 Milkdown package set `7.21.3`, MIT license를 확인했다.
  - `@milkdown/*` dependencies를 `apps/desktop/package.json`에만 exact version으로 추가했다.
  - `apps/desktop/src/milkdown_document_surface.ts` skeleton adapter와 lifecycle transition을 추가했다.
  - `apps/desktop/src/document_markdown_session.ts` pure session state model과 revision guard를 추가했다.
  - README의 third-party license 목록에 Milkdown packages를 추가했다.
- [x] 생성하거나 수정한 파일을 기록한다.
  - 생성: `apps/desktop/src/document_markdown_session.ts`
  - 생성: `apps/desktop/src/milkdown_document_surface.ts`
  - 생성: `apps/desktop/tests/desktop_milkdown_skeleton_tests.ts`
  - 수정: `apps/desktop/package.json`
  - 수정: `package-lock.json`
  - 수정: `README.md`
- [x] 실행한 테스트 명령과 결과를 기록한다.
  - `node --experimental-strip-types --test apps/desktop/tests/desktop_milkdown_skeleton_tests.ts`: 6 pass.
  - `node --experimental-strip-types --test apps/desktop/tests/desktop_editor_surface_boundary_tests.ts apps/desktop/tests/desktop_milkdown_skeleton_tests.ts apps/desktop/tests/desktop_react_authoring_workbench_tests.ts apps/desktop/tests/desktop_codemirror_adapter_contract_tests.ts packages/editor/tests/wysiwyg_markdown_presentation_tests.ts`: 71 pass.
- [x] 검증한 항목을 기록한다.
  - Milkdown dependency는 desktop app package에만 있다.
  - Milkdown import는 `apps/desktop/src/milkdown_document_surface.ts`에만 존재한다.
  - `DocumentMarkdownSession`은 React, DOM, CodeMirror, Milkdown, ProseMirror를 import하지 않는다.
  - stale source overwrite는 `DOCUMENT_SOURCE_REVISION_CONFLICT`로 차단된다.
- [x] 남은 위험 요소를 기록한다.
  - 아직 실제 Milkdown editor instance를 mount/import/export하지 않는다.
  - Cabinet Markdown fixture round-trip은 후속 태스크에서 검증해야 한다.
  - Wikilink/asset plugin은 아직 없다.
- [x] 후속 태스크에서 이어받아야 할 내용을 기록한다.
  - Phase 3에서 Markdown round-trip fixture gate를 만들고, Milkdown import/export path 또는 unsupported syntax policy를 테스트로 고정한다.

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
- [x] 다음 태스크 생성을 완료한 뒤 즉시 실행을 시작한다.

## 14. Stop Conditions

- [x] `plan.md`의 최종 목표에 도달했다.
- [x] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [x] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [x] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [x] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [x] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [x] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
