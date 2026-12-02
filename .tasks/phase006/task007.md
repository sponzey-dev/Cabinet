# Task 007. React Milkdown Document Surface Host

## 1. Task Purpose

- [x] 이 태스크의 목적은 desktop React 계층에 Milkdown document surface host component를 추가하는 것이다.
- [x] 이 태스크는 `.tasks/plan.md`의 `Phase 5. Milkdown Unified Surface Integration` 중 `MilkdownDocumentSurface` React component 추가에 기여한다.
- [x] 완료 후 React UI는 실제 Milkdown DOM editor mount 전에도 adapter contract를 통해 surface, syntax chip, fallback action을 렌더링할 수 있다.

## 2. Current Context

- [x] Task 006에서 Milkdown adapter가 Cabinet syntax presentation과 action bridge를 명시 dependency로 받게 되었다.
- [x] 현재 React workbench default path는 아직 custom WYSIWYG renderer를 사용한다.
- [x] 이번 태스크는 default path 교체 전에 React host boundary를 별도 파일로 추가한다.
- [x] 현재 확인된 제약 사항은 제품 기본 surface를 아직 바꾸지 않고, Milkdown runtime 직접 조작을 React component에 넣지 않는 것이다.

## 3. Scope

### Included

- [x] `ReactMilkdownDocumentSurface` component를 추가한다.
- [x] component가 adapter의 surface kind, lifecycle, syntax tokens, fallback actions를 렌더링한다.
- [x] component action이 adapter `handleCabinetSyntaxAction`으로만 전달되는지 테스트한다.

### Excluded

- [x] `react_document_authoring_workbench.ts` default path 교체는 하지 않는다.
- [x] 실제 Milkdown DOM editor mount, ProseMirror schema/node view 구현은 하지 않는다.
- [x] Tauri command, filesystem, DB, network, environment 접근을 추가하지 않는다.

## 4. Functional Units

### Functional Unit 1

- [x] 구현할 기능: React Milkdown surface host 렌더링.
- [x] 입력: `MilkdownDocumentSurfaceAdapter`.
- [x] 출력: `data-editor-surface="milkdown"` host markup.
- [x] 성공 조건: lifecycle과 current body revision이 표시용 data attribute로만 제공된다.
- [x] 실패 조건: 내부 document ID, asset ID, file path, Markdown source가 일반 UI에 노출된다.

### Functional Unit 2

- [x] 구현할 기능: Cabinet syntax token/fallback rendering.
- [x] 입력: adapter `cabinetSyntaxPresentation`.
- [x] 출력: safe chip button과 source fallback button.
- [x] 성공 조건: chip label은 safe display label만 사용하고 action은 adapter bridge로 위임된다.
- [x] 실패 조건: asset ID 또는 Markdown source syntax가 button text로 노출된다.

### Functional Unit 3

- [x] 구현할 기능: read-only/editable host state.
- [x] 입력: readOnly flag와 adapter lifecycle.
- [x] 출력: `aria-readonly`, `data-editor-lifecycle`.
- [x] 성공 조건: host가 mode 정보를 명시적으로 드러낸다.
- [x] 실패 조건: hidden config나 runtime switch로 editor mode를 판단한다.

## 5. Architecture Notes

- [x] 변경 계층은 desktop React presentation adapter와 tests다.
- [x] 도메인/usecase/인프라 계층은 변경하지 않는다.
- [x] React component는 Milkdown concrete type을 직접 조작하지 않고 adapter contract만 소비한다.
- [x] 외부 시스템 접근은 추가하지 않는다.
- [x] action callback은 adapter의 `handleCabinetSyntaxAction`으로만 전달한다.
- [x] 전역 상태, 숨겨진 I/O, 암묵적 설정 접근을 피한다.

## 6. Configuration Rules

- [x] 외부 설정 파일을 추가하지 않는다.
- [x] 환경 값을 읽지 않는다.
- [x] hidden editor provider switch를 만들지 않는다.
- [x] adapter는 props로 명시 전달한다.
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
- [x] component는 adapter lifecycle state를 표시만 한다.
- [x] action result는 adapter bridge 결과를 그대로 반환한다.
- [x] source fallback은 explicit button action으로만 표현한다.

## 9. TDD Plan

- [x] 실패하는 테스트를 먼저 작성한다.
- [x] 정상 케이스 테스트: host renders milkdown surface, safe chips, fallback action.
- [x] 실패 케이스 테스트: internal IDs/source syntax not exposed in markup.
- [x] 경계값 테스트: destroyed/read-only lifecycle data.
- [x] 외부 의존성은 fake adapter object로 대체한다.
- [x] 설정 값 전달 방식 테스트를 source scan으로 검증한다.
- [x] 로그 정책 검증 테스트를 source scan으로 검증한다.
- [x] 테스트를 통과하는 최소 구현만 작성한다.
- [x] 테스트 통과 후 구조를 정리한다.

## 10. Implementation Checklist

- [x] 테스트 파일을 먼저 작성한다.
- [x] 실패하는 테스트를 확인한다.
- [x] 최소 구현을 작성한다.
- [x] 계층 간 의존성을 확인한다.
- [x] 외부 의존성이 경계 계층에만 있는지 확인한다.
- [x] 설정 값 전달 방식이 명시적인지 확인한다.
- [x] 로그를 추가하지 않는다.
- [x] lifecycle state를 명시 data attribute로 표현한다.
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

- [x] 수행한 변경 사항: React Milkdown document surface host component를 추가하고 adapter state, safe reference chips, source fallback button, read-only/lifecycle 표시를 구현했다.
- [x] 생성하거나 수정한 파일: `apps/desktop/src/react_milkdown_document_surface.ts`, `apps/desktop/tests/react_milkdown_document_surface_tests.ts`, `.tasks/task007.md`.
- [x] 실행한 테스트 명령과 결과: task007 단위 테스트 4개 통과, 관련 회귀 묶음 92개 통과.
- [x] 검증한 항목: source/internal ID/file path 비노출, adapter bridge action 위임, hidden provider/env/log/I/O 금지.
- [x] 남은 위험 요소: 실제 workbench default path는 아직 legacy WYSIWYG renderer이며, 실제 Milkdown DOM runtime mount는 아직 없다.
- [x] 후속 태스크에서 이어받아야 할 내용: workbench default path를 ReactMilkdownDocumentSurface로 교체하고 기존 legacy WYSIWYG markup 노출을 제거한다.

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
- [ ] React host가 실제 Milkdown DOM mount 없이는 검증 불가능한 범위로 넘어간다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
