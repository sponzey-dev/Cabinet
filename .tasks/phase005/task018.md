# Task 018. Current Editor Documentation Alignment

## 1. Task Purpose

- [x] 이 태스크의 목적은 주요 문서가 현재 구현된 WYSIWYG 기본 편집, plain text source modal, canonical Markdown storage 상태를 정확히 설명하도록 갱신하는 것이다.
- [x] 이 태스크는 `.tasks/plan.md` Phase 8의 completion evidence와 사용자 확인 기준에 기여한다.
- [x] 이 태스크 완료 후 `PROJECT.md`, `README.md`, `AGENTS.md`는 더 이상 현재 편집기를 source/split/preview 중심 또는 WYSIWYG 후속 목표로만 설명하지 않아야 한다.

## 2. Current Context

- [x] Task 017에서 release evidence catalog를 WYSIWYG/plain text evidence로 갱신했다.
- [x] `PROJECT.md`는 현재 구현 기준선에 아직 `CodeMirror Markdown source 편집, split view, preview mode`를 현재 구현으로 적고 있음을 확인했다.
- [x] `README.md`는 현재 편집기가 Obsidian Live Preview/WYSIWYG 방식이 아니라고 설명함을 확인했다.
- [x] `AGENTS.md`는 현재 문서 편집기를 source/split/preview 구현 범위로 취급하라고 되어 있음을 확인했다.

## 3. Scope

### Included

- [x] `PROJECT.md`의 현재 구현 기준선과 문서 작성/위키 섹션을 WYSIWYG default + plain text modal 기준으로 갱신한다.
- [x] `README.md`의 Current State와 Core Document Experience를 현재 구현 기준으로 갱신한다.
- [x] `AGENTS.md`의 editor guidance를 WYSIWYG active milestone 완료 기준과 canonical Markdown rule로 갱신한다.

### Excluded

- [x] 서버, SaaS, self-host, 멀티 사용자, 타 OS 구현 범위는 활성화하지 않는다.
- [x] 코드 구현은 이번 태스크에서 변경하지 않는다.
- [x] 문서에 WYSIWYG가 완전한 Obsidian 동등 기능이라고 과장하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: product documentation update.
- [x] 입력: current code and evidence status.
- [x] 출력: `PROJECT.md` current implementation text.
- [x] 성공 조건: WYSIWYG default, plain text source entry, title derivation, attachments/diff/restore/projection are described.
- [x] 실패 조건: source/split/preview remains described as the current editor baseline.

### Functional Unit 2

- [x] 구현할 기능: developer/operator documentation update.
- [x] 입력: `README.md`, `AGENTS.md`.
- [x] 출력: current run/state and required agent behavior reflect current editor architecture.
- [x] 성공 조건: canonical Markdown source remains mandatory and UI implementation remains in presentation boundary.
- [x] 실패 조건: docs imply WYSIWYG changes domain/usecase storage model.

## 5. Architecture Notes

- [x] 문서 변경만 수행한다.
- [x] domain/usecase/editor code는 변경하지 않는다.
- [x] WYSIWYG는 React/editor presentation boundary에 있고 storage는 Markdown source라고 명시한다.
- [x] plain text modal은 CodeMirror source editor를 사용하는 source entry로 설명한다.
- [x] 외부 파일시스템, 네트워크, 환경 변수, logger 접근을 추가하지 않는다.
- [x] 서버/SaaS/협업 범위는 사용자의 명시 요구 전까지 유예된다는 문구를 유지한다.

## 6. Configuration Rules

- [x] 외부 설정 파일 의존을 추가하지 않는다.
- [x] 환경 값을 읽지 않는다.
- [x] 문서에 새 runtime flag를 요구하지 않는다.
- [x] local install once 원칙을 유지한다.
- [x] 전역 singleton 또는 hidden config를 문서화하지 않는다.
- [x] 프로세스 중간 설정 변경을 허용하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] Product Log 정책을 변경하지 않는다.

### Field Debug Log

- [x] Field Debug Log 정책을 변경하지 않는다.

### Development Log

- [x] Development Log 정책을 변경하지 않는다.
- [x] 문서 변경은 테스트/grep 검증으로 확인한다.

## 8. State Machine Requirements

- [x] editor/save/restore/attachment state machine은 변경하지 않는다.
- [x] 문서에는 WYSIWYG/plain text stale patch guard가 존재한다는 수준으로만 설명한다.
- [x] boolean flag 조합을 권장하지 않는다.
- [x] route state와 editor dialog state를 섞지 말라는 규칙을 유지한다.
- [x] 복잡한 내부 흐름은 상태머신으로 유지한다고 문서화한다.
- [x] 상태머신 구현 변경은 없다.

## 9. TDD Plan

- [x] 문서 stale wording 검증을 `rg`로 수행한다.
- [x] 정상 케이스: docs mention WYSIWYG default and plain text editor.
- [x] 실패 케이스: docs no longer claim current editor is not WYSIWYG.
- [x] 외부 의존성은 사용하지 않는다.
- [x] 설정 값 전달 방식 테스트는 새 설정 없음으로 확인한다.
- [x] 로그 정책 검증은 새 로그 없음으로 확인한다.
- [x] 문서 변경 후 관련 Node evidence tests를 실행한다.
- [x] 테스트를 통과하는 최소 문서 갱신만 수행한다.

## 10. Implementation Checklist

- [x] stale documentation locations를 확인한다.
- [x] `PROJECT.md` current implementation text를 갱신한다.
- [x] `README.md` Current State/Core Document Experience를 갱신한다.
- [x] `AGENTS.md` editor behavior rules를 갱신한다.
- [x] `rg`로 stale statements를 확인한다.
- [x] 관련 tests를 실행한다.
- [x] 로그와 설정 접근이 추가되지 않았는지 확인한다.
- [x] task completion report를 업데이트한다.

## 11. Validation Checklist

- [x] 기능 요구사항이 충족되었다.
- [x] 테스트 또는 grep 검증이 통과한다.
- [x] 실패 검증이 먼저 확인되었다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.
- [x] 유스케이스가 명시적 입력과 출력을 가진다.
- [x] 외부 환경 값이 런타임 중간에 재조회되지 않는다.
- [x] 외부 환경 값이 전역 상수처럼 사용되지 않는다.
- [x] 로그 정책이 변경되지 않았다.
- [x] 개발용 로그가 프로덕션 기본 동작에 포함되지 않는다.
- [x] 복잡한 흐름은 명시적 상태로 문서화된다.
- [x] 문서 변경과 기능 변경이 분리되었다.

## 12. Completion Report

- [x] 수행한 변경 사항을 요약한다.
  - `PROJECT.md` 현재 구현 기준선과 UI/UX 설명을 WYSIWYG default + CodeMirror `원문 편집` modal 기준으로 갱신했다.
  - `README.md` Current State/Core Document Experience에서 오래된 source/split/preview 설명을 제거했다.
  - `AGENTS.md` editor guidance를 현재 WYSIWYG active implementation과 canonical Markdown source 규칙으로 갱신했다.
- [x] 생성하거나 수정한 파일을 기록한다.
  - `.tasks/task018.md`
  - `PROJECT.md`
  - `README.md`
  - `AGENTS.md`
- [x] 실행한 테스트 명령과 결과를 기록한다.
  - `rg -n "현재 편집기는 Obsidian의 Live Preview/WYSIWYG 방식이 아니라|현재 구현: CodeMirror Markdown source 편집, split view, preview mode|현재 문서 편집기는 CodeMirror Markdown source 편집, split view, preview mode|Obsidian Live Preview 또는 WYSIWYG형 inline block/widget 편집은 후속 editor milestone" README.md PROJECT.md AGENTS.md` -> no matches.
  - `node --test --experimental-strip-types apps/desktop/tests/current_requirement_evidence_mapping_tests.ts apps/desktop/tests/desktop_document_authoring_smoke_tests.ts apps/desktop/tests/desktop_react_authoring_workbench_tests.ts packages/ui/tests/document_authoring_preview_model_tests.ts packages/editor/tests/wysiwyg_markdown_presentation_tests.ts` -> 69 pass.
- [x] 검증한 항목을 기록한다.
  - 주요 문서는 WYSIWYG default, plain text source modal, canonical Markdown source, stale patch fallback을 설명한다.
  - 서버/SaaS/협업/타 OS 범위는 활성화하지 않았다.
  - code implementation은 변경하지 않았다.
- [x] 남은 위험 요소를 기록한다.
  - 일부 test name에는 `renders split source preview table` 같은 오래된 표현이 남아 있지만, assertions는 WYSIWYG table behavior를 검증한다. 후속 Tidy First에서 이름만 정리할 수 있다.
- [x] 후속 태스크에서 이어받아야 할 내용을 기록한다.
  - 다음 태스크는 최종 전체 관련 테스트와 plan completion audit를 수행해야 한다.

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
