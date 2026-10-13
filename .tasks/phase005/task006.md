# Task 006. WYSIWYG Heading and Paragraph Edit Bridge

## 1. Task Purpose

- [x] 이 태스크의 목적은 WYSIWYG heading/paragraph block 수정이 canonical Markdown body patch로 연결되게 하는 것이다.
- [x] 이 태스크는 `.tasks/plan.md`의 Phase 3, Phase 5, Phase 6 목표에 기여한다.
- [x] 이 태스크 완료 후 사용자는 WYSIWYG surface의 제목과 문단을 직접 수정할 수 있고, 변경은 기존 `onBodyChange` 경로로 전달되어 dirty/autosave/save 흐름을 유지해야 한다.

## 2. Current Context

- [x] Task 003에서 stale-safe `applyWysiwygMarkdownBlockTextEdit`가 추가되었다.
- [x] Task 004에서 WYSIWYG block render가 추가되었다.
- [x] Task 005에서 plain text editor modal shell이 추가되었다.
- [x] 현재 WYSIWYG block은 표시만 가능하며 직접 수정 이벤트가 없다.

## 3. Scope

### Included

- [x] heading block을 `contentEditable`로 표시하고 blur 시 Markdown heading source로 변환한다.
- [x] paragraph block을 `contentEditable`로 표시하고 blur 시 paragraph source로 변환한다.
- [x] stale/invalid range edit 실패 시 body를 변경하지 않고 plain text editor fallback을 열 수 있게 한다.

### Excluded

- [x] checklist/table inline editing은 이번 태스크에서 구현하지 않는다.
- [x] CodeMirror decoration/widget/plugin은 이번 태스크에서 구현하지 않는다.
- [x] 복잡한 동시 편집 conflict UI는 이번 태스크에서 구현하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: heading edit bridge.
- [x] 입력: heading block blur text.
- [x] 출력: `# 새 제목` 형태의 Markdown body patch.
- [x] 성공 조건: `callbacks.onBodyChange(nextBody)`가 호출된다.
- [x] 실패 조건: title metadata를 별도로 저장한다.

### Functional Unit 2

- [x] 구현할 기능: paragraph edit bridge.
- [x] 입력: paragraph block blur text.
- [x] 출력: paragraph source range replacement.
- [x] 성공 조건: 기존 save/autosave 경로를 그대로 사용한다.
- [x] 실패 조건: Tauri save command를 직접 호출한다.

### Functional Unit 3

- [x] 구현할 기능: stale edit fallback.
- [x] 입력: current body와 block expected source mismatch.
- [x] 출력: body 변경 없음, plain text editor open callback 호출 가능.
- [x] 성공 조건: stale range에서 다른 block을 덮어쓰지 않는다.
- [x] 실패 조건: stale error를 무시하고 next body를 만든다.

## 5. Architecture Notes

- [x] 변경되는 계층은 React UI boundary와 UI tests다.
- [x] edit 계산은 `packages/editor`의 pure function을 재사용한다.
- [x] 도메인, 유스케이스, 인프라, Rust/Tauri command는 변경하지 않는다.
- [x] WYSIWYG edit는 `callbacks.onBodyChange`만 호출한다.
- [x] 외부 I/O를 추가하지 않는다.
- [x] 전역 상태, 숨겨진 I/O, 암묵적 설정 접근을 추가하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정 파일 의존을 추가하지 않는다.
- [x] 환경 값을 읽지 않는다.
- [x] runtime feature flag를 추가하지 않는다.
- [x] edit 가능 block 종류는 코드 계약과 테스트로만 정의한다.
- [x] 프로세스 중간 설정 삽입 또는 변경 경로를 만들지 않는다.
- [x] localStorage/sessionStorage를 사용하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] Product Log를 추가하지 않는다.
- [x] 문서 본문 또는 편집 전후 텍스트를 기록하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] stale source 내용을 로그로 남기지 않는다.

### Development Log

- [x] Development Log를 추가하지 않는다.
- [x] 테스트 assertion으로 edit 결과를 검증한다.

## 8. State Machine Requirements

- [x] 이번 태스크는 blur 단위 edit result union만 사용한다.
- [x] `Applied`와 `Rejected`를 명시적으로 분기한다.
- [x] stale reject 시 body 변경을 수행하지 않는다.
- [x] 복잡한 editor session 상태머신은 후속 태스크에서 정의한다.
- [x] boolean flag 조합을 추가하지 않는다.
- [x] 상태 전이는 callback 결과로 테스트한다.

## 9. TDD Plan

- [x] 실패하는 React authoring callback test를 먼저 작성한다.
- [x] 정상 케이스: heading blur가 Markdown heading body로 변환되어 `onBodyChange`를 호출한다.
- [x] 정상 케이스: paragraph blur가 해당 range만 교체한다.
- [x] 실패 케이스: unchanged text는 `onBodyChange`를 호출하지 않는다.
- [x] 경계값: table/checklist는 이번 태스크에서 contentEditable이 아니다.
- [x] 외부 의존성은 fake callbacks로 대체한다.
- [x] 설정 값 전달 방식 테스트는 새 설정 없음으로 확인한다.
- [x] 로그 정책 검증은 새 로그 없음으로 확인한다.
- [x] 상태 전이는 edit result branch로 검증한다.
- [x] 테스트를 통과하는 최소 구현만 작성한다.
- [x] 테스트 통과 후 helper 중복을 정리한다.

## 10. Implementation Checklist

- [x] 테스트 파일을 먼저 수정한다.
- [x] 실패하는 테스트를 확인한다.
- [x] heading/paragraph render에 contentEditable과 onBlur bridge를 추가한다.
- [x] edit bridge에서 `applyWysiwygMarkdownBlockTextEdit`를 사용한다.
- [x] unchanged blur가 callback을 호출하지 않게 한다.
- [x] stale reject fallback을 연결한다.
- [x] 계층 간 의존성을 확인한다.
- [x] 설정 값 전달 방식이 명시적인지 확인한다.
- [x] 로그가 추가되지 않았는지 확인한다.
- [x] 모든 관련 테스트를 실행한다.

## 11. Validation Checklist

- [x] 기능 요구사항이 충족되었다.
- [x] 테스트가 모두 통과한다.
- [x] 실패 테스트가 먼저 작성되었다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.
- [x] 유스케이스가 명시적 입력과 출력을 가진다.
- [x] 외부 환경 값이 런타임 중간에 재조회되지 않는다.
- [x] 외부 환경 값이 전역 상수처럼 사용되지 않는다.
- [x] 로그가 추가되지 않았다.
- [x] 개발용 로그가 프로덕션 기본 동작에 포함되지 않는다.
- [x] 복잡한 흐름이 플래그 조합으로 추가되지 않았다.
- [x] 리팩터링과 기능 변경이 가능한 한 분리되었다.

## 12. Completion Report

태스크 완료 후 다음 내용을 기록한다.

- [x] 수행한 변경 사항을 요약한다.
  - WYSIWYG heading과 paragraph block에 `contentEditable` blur edit bridge를 추가했다.
  - blur edit는 `applyWysiwygMarkdownBlockTextEdit`를 통해 range와 expected source를 검증한 뒤 `callbacks.onBodyChange(nextBody)`만 호출한다.
  - unchanged blur는 body change callback을 호출하지 않으며, stale/invalid reject는 plain text editor fallback callback으로 연결된다.
- [x] 생성하거나 수정한 파일을 기록한다.
  - `apps/desktop/tests/desktop_react_authoring_workbench_tests.ts`
  - `apps/desktop/src/react_document_authoring_workbench.ts`
  - `.tasks/task006.md`
- [x] 실행한 테스트 명령과 결과를 기록한다.
  - `node --test --experimental-strip-types apps/desktop/tests/desktop_react_authoring_workbench_tests.ts`: 38 pass, 0 fail.
  - `node --test --experimental-strip-types apps/desktop/tests/desktop_react_authoring_workbench_tests.ts apps/desktop/tests/desktop_entry_authoring_contract_tests.ts apps/desktop/tests/desktop_attachment_projection_wiring_contract_tests.ts apps/desktop/tests/desktop_graph_controller_tests.ts apps/desktop/tests/desktop_entry_route_integration_tests.ts apps/desktop/tests/packaged_ui_smoke_tests.ts apps/desktop/tests/desktop_codemirror_adapter_contract_tests.ts packages/editor/tests/source_editing_command_tests.ts packages/editor/tests/collaboration_adapter_tests.ts packages/editor/tests/wysiwyg_markdown_presentation_tests.ts packages/ui/tests/document_authoring_preview_model_tests.ts`: 119 pass, 0 fail.
- [x] 검증한 항목을 기록한다.
  - edit는 React UI boundary에서만 발생하며 저장 command나 Tauri command를 직접 호출하지 않는다.
  - domain/usecase/Rust/Tauri transport 변경 없이 canonical Markdown body path를 유지했다.
  - 새 환경 설정, 로그, 외부 I/O를 추가하지 않았다.
- [x] 남은 위험 요소를 기록한다.
  - checklist/table WYSIWYG inline editing은 아직 구현되지 않았다.
  - CodeMirror decoration/widget 기반의 Obsidian 수준 Live Preview는 아직 구현되지 않았다.
  - stale reject 사용자 메시지와 modal focus/keyboard polish는 후속 태스크가 필요하다.
- [x] 후속 태스크에서 이어받아야 할 내용을 기록한다.
  - 다음 태스크는 checklist toggle/text edit와 table cell edit 중 하나를 선택해 2~3개 기능 단위로 구현해야 한다.
  - 이후 기본 화면의 legacy source/split/preview control 제거 또는 격리와 packaged smoke 갱신이 필요하다.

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
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
