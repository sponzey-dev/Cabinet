# Task 017. WYSIWYG Release Evidence Catalog Alignment

## 1. Task Purpose

- [x] 이 태스크의 목적은 release evidence catalog가 현재 WYSIWYG/plain text authoring 목표를 반영하고 오래된 `source preview modes` 증거명을 사용하지 않도록 정렬하는 것이다.
- [x] 이 태스크는 `.tasks/plan.md` Phase 8 Release Evidence and Regression Gate에 기여한다.
- [x] 이 태스크 완료 후 DOC evidence는 WYSIWYG surface, plain text source entry, unsafe source protection, synchronization guard 테스트를 가리켜야 한다.

## 2. Current Context

- [x] Task 016에서 React WYSIWYG edit path가 synchronization session guard를 경유하도록 바꿨다.
- [x] `apps/desktop/src/current_requirement_evidence_catalog.ts`의 `DOC-006`, `DOC-014`는 아직 `React authoring workbench supports source preview modes and escapes unsafe source`라는 오래된 증거명을 사용함을 확인했다.
- [x] 현재 React tests에는 WYSIWYG/plain text contract, unsafe source protection, synchronization guard tests가 존재한다.
- [x] release evidence catalog는 사용자-facing 완료 판단 근거이므로 현재 목표와 불일치하면 안 된다.

## 3. Scope

### Included

- [x] current requirement evidence catalog의 stale `source preview modes` references를 제거한다.
- [x] DOC-006과 DOC-014를 현재 WYSIWYG/plain text evidence test names로 갱신한다.
- [x] evidence mapping tests에 stale source/split/preview wording regression guard를 추가한다.

### Excluded

- [x] requirement id 체계는 이번 태스크에서 변경하지 않는다.
- [x] release evidence mapper와 receipt aggregation logic은 변경하지 않는다.
- [x] packaged smoke runtime behavior는 이번 태스크에서 변경하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: stale evidence wording detection.
- [x] 입력: `createCurrentRequirementEvidenceMappings()` 결과.
- [x] 출력: test name/source에 `source preview modes`, `split source preview`, `source/split/preview`가 있으면 실패.
- [x] 성공 조건: current catalog가 현재 WYSIWYG 목표를 설명한다.
- [x] 실패 조건: old source/split/preview mode evidence wording remains.

### Functional Unit 2

- [x] 구현할 기능: DOC evidence remapping.
- [x] 입력: DOC requirement mappings.
- [x] 출력: DOC-006은 WYSIWYG/plain text action contract, DOC-014는 unsafe source/source modal protection evidence로 연결한다.
- [x] 성공 조건: evidence test names match existing React tests.
- [x] 실패 조건: evidence names point to non-current authoring mode tests.

## 5. Architecture Notes

- [x] 변경 계층은 release evidence catalog와 tests다.
- [x] domain/usecase/editor implementation은 변경하지 않는다.
- [x] React, CodeMirror, Tauri runtime behavior는 변경하지 않는다.
- [x] 외부 파일시스템, 네트워크, 환경 변수, logger 접근을 추가하지 않는다.
- [x] evidence catalog는 사용자-facing completion claim과 연결되므로 현재 구현 상태를 정확히 표현해야 한다.
- [x] WYSIWYG 완료 주장은 Definition of Done을 통과한 evidence에만 연결한다.

## 6. Configuration Rules

- [x] 외부 설정 파일 의존을 추가하지 않는다.
- [x] 환경 값을 읽지 않는다.
- [x] evidence mapping을 runtime 설정으로 분기하지 않는다.
- [x] 전역 mutable state를 추가하지 않는다.
- [x] 런타임 중간 설정 변경 경로를 만들지 않는다.
- [x] 테스트는 명시적 함수 호출로 catalog를 검증한다.

## 7. Logging Requirements

### Product Log

- [x] Product Log를 추가하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.

### Development Log

- [x] Development Log를 추가하지 않는다.
- [x] 테스트 assertion으로 검증한다.

## 8. State Machine Requirements

- [x] 상태머신 변경은 없다.
- [x] editor/save/restore/attachment state machine을 변경하지 않는다.
- [x] evidence mapping audit logic의 기존 error code 정책을 유지한다.
- [x] boolean flag 조합을 추가하지 않는다.
- [x] route state와 editor dialog state를 변경하지 않는다.
- [x] 테스트로 catalog content만 검증한다.

## 9. TDD Plan

- [x] 실패하는 evidence mapping test를 먼저 추가한다.
- [x] 정상 케이스: current evidence catalog contains WYSIWYG/plain text authoring test names.
- [x] 실패 케이스: stale source/split/preview mode evidence wording causes failure.
- [x] 외부 의존성은 사용하지 않는다.
- [x] 설정 값 전달 방식 테스트는 새 설정 없음으로 확인한다.
- [x] 로그 정책 검증은 새 로그 없음으로 확인한다.
- [x] 테스트를 통과하는 최소 catalog update만 수행한다.
- [x] 관련 evidence and authoring tests를 실행한다.

## 10. Implementation Checklist

- [x] evidence mapping test를 먼저 추가한다.
- [x] 실패하는 테스트를 확인한다.
- [x] `current_requirement_evidence_catalog.ts`의 DOC-006, DOC-014 references를 갱신한다.
- [x] stale wording이 사라졌는지 확인한다.
- [x] evidence audit tests를 실행한다.
- [x] authoring tests와 editor tests를 함께 실행한다.
- [x] 로그와 설정 접근이 추가되지 않았는지 확인한다.
- [x] task completion report를 업데이트한다.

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

- [x] 수행한 변경 사항을 요약한다.
  - DOC-006 evidence를 WYSIWYG surface/plain text action contract test로 갱신했다.
  - DOC-014 evidence를 unsafe source protection and source modal test로 갱신했다.
  - evidence mapping test에 stale source/split/preview wording guard를 추가했다.
- [x] 생성하거나 수정한 파일을 기록한다.
  - `.tasks/task017.md`
  - `apps/desktop/src/current_requirement_evidence_catalog.ts`
  - `apps/desktop/tests/current_requirement_evidence_mapping_tests.ts`
- [x] 실행한 테스트 명령과 결과를 기록한다.
  - `node --test --experimental-strip-types apps/desktop/tests/current_requirement_evidence_mapping_tests.ts` -> 4 pass.
  - `node --test --experimental-strip-types apps/desktop/tests/current_requirement_evidence_mapping_tests.ts apps/desktop/tests/desktop_react_authoring_workbench_tests.ts packages/editor/tests/wysiwyg_markdown_presentation_tests.ts apps/desktop/tests/packaged_ui_smoke_tests.ts` -> 92 pass.
- [x] 검증한 항목을 기록한다.
  - current evidence audit now passes with complete immutable coverage.
  - DOC evidence contains WYSIWYG and plain text wording.
  - stale `source preview modes`, `split source preview`, `source/split/preview` wording is rejected.
- [x] 남은 위험 요소를 기록한다.
  - `PROJECT.md` still describes Obsidian Live Preview as a future editor goal; 후속 태스크에서 현재 구현 상태를 반영해야 한다.
- [x] 후속 태스크에서 이어받아야 할 내용을 기록한다.
  - 다음 태스크는 주요 문서의 현재 editor implementation status와 plan completion notes를 업데이트해야 한다.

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
