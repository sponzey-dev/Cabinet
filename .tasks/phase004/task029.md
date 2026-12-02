# Task 029. Canvas toolbar action visibility 보장

## 1. Task Purpose

- [x] 이 태스크의 목적은 Canvas toolbar가 자동 정렬 미리보기 상태에서도 action button을 숨기지 않도록 CSS 계약을 보정하는 것이다.
- [x] 이 태스크는 `.tasks/plan.md`의 Phase 7 `Canvas / Stable Tooling` 중 toolbar persistence와 auto arrange feedback 목표에 기여한다.
- [x] 완료 후 toolbar는 폭이 부족한 환경에서도 primary apply/cancel action을 잘라내지 않고 사용자가 접근할 수 있게 유지한다.

## 2. Current Context

- [x] Canvas toolbar는 `canvas-toolbar` flex container로 구현되어 있다.
- [x] 자동 정렬 미리보기 상태에서는 `apply-canvas-arrange`, `cancel-canvas-arrange` 버튼이 toolbar 안에 나타난다.
- [x] CSS에 `.canvas-toolbar { overflow: hidden; }`이 있어 버튼이 화면 밖으로 밀릴 때 보이지 않을 수 있다.
- [x] 기존 테스트는 apply button의 존재와 색상은 확인하지만 toolbar overflow 정책은 확인하지 않는다.

## 3. Scope

### Included

- [x] Canvas toolbar base CSS에서 action이 잘리지 않도록 horizontal overflow policy를 명시한다.
- [x] 자동 정렬 apply/cancel 버튼이 접근 가능한 위치에 남는 CSS 계약 테스트를 추가한다.
- [x] 모바일 wrap 규칙은 유지한다.

### Excluded

- [x] Canvas auto arrange algorithm은 변경하지 않는다.
- [x] Canvas mutation queue와 durable 저장은 변경하지 않는다.
- [x] Penpot 좌표 기반 pixel visual comparison은 후속 Phase 11에서 다룬다.

## 4. Functional Units

이번 태스크는 기능 2개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: toolbar base overflow를 숨김이 아니라 접근 가능한 horizontal scroll로 변경한다.
- [x] 입력: CSS layout rules.
- [x] 출력: `.canvas-toolbar`가 `overflow-x: auto`, `overflow-y: hidden`을 가진다.
- [x] 성공 조건: base toolbar CSS에 `overflow: hidden` shorthand가 없다.
- [x] 실패 조건: toolbar action이 clipping될 수 있는 shorthand hidden rule이 남아 있다.

### Functional Unit 2

- [x] 구현할 기능: arrange preview action group이 toolbar 안에서 독립적으로 shrink되지 않게 유지한다.
- [x] 입력: ArrangePreview render state.
- [x] 출력: apply/cancel button group이 visible action group으로 남는다.
- [x] 성공 조건: render test와 CSS contract test가 모두 통과한다.
- [x] 실패 조건: action group이 hidden overflow로 잘릴 수 있다.

## 5. Architecture Notes

- [x] 변경 계층은 CSS presentation과 render contract test에 한정한다.
- [x] 도메인/유스케이스/인프라 계층은 변경하지 않는다.
- [x] 외부 I/O 접근은 없다.
- [x] toolbar visibility는 UI CSS contract로 검증한다.

## 6. Configuration Rules

- [x] 새 설정 파일이나 환경 값을 추가하지 않는다.
- [x] toolbar overflow 동작을 runtime setting으로 만들지 않는다.
- [x] 환경 값 재조회 또는 동적 설정 변경을 추가하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] Product Log는 추가하지 않는다.

### Field Debug Log

- [x] Field Debug Log는 추가하지 않는다.

### Development Log

- [x] Development Log는 추가하지 않는다.

## 8. State Machine Requirements

- [x] 새 상태머신은 필요하지 않다.
- [x] 기존 Canvas arrange state render 결과를 CSS로 보장한다.
- [x] 자동 정렬 상태를 flag 조합으로 새로 만들지 않는다.

## 9. TDD Plan

- [x] `.canvas-toolbar`에 `overflow-x: auto`가 있는지 실패 테스트를 먼저 작성한다.
- [x] `.canvas-toolbar` base rule에 `overflow: hidden` shorthand가 없는지 실패 테스트를 먼저 작성한다.
- [x] ArrangePreview render에서 apply/cancel action이 계속 존재하는 기존 테스트를 유지한다.
- [x] 테스트를 통과하는 최소 CSS 변경만 작성한다.

## 10. Implementation Checklist

- [x] 테스트 파일을 먼저 수정한다.
- [x] 실패하는 테스트를 확인한다.
- [x] CSS toolbar overflow rule을 변경한다.
- [x] 모바일 responsive wrap rule과 충돌하지 않는지 확인한다.
- [x] 모든 관련 테스트를 실행한다.

## 11. Validation Checklist

- [x] 기능 요구사항이 충족되었다.
- [x] 테스트가 모두 통과한다.
- [x] 실패 테스트가 먼저 작성되었다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.
- [x] 유스케이스가 명시적 입력과 출력을 가진다.
- [x] 외부 환경 값이 런타임 중간에 재조회되지 않는다.
- [x] 외부 환경 값이 전역 상수처럼 사용되지 않는다.
- [x] 로그 정책과 충돌하는 새 로그가 없다.
- [x] 개발용 로그가 프로덕션 기본 동작에 포함되지 않는다.
- [x] 복잡한 흐름을 flag 조합으로 만들지 않았다.
- [x] 리팩터링과 기능 변경이 CSS visibility 보정 범위로 제한되었다.

## 12. Completion Report

- [x] 수행한 변경 사항: Canvas toolbar base overflow를 hidden clipping에서 horizontal auto scroll로 변경했다.
- [x] 생성하거나 수정한 파일: `.tasks/task029.md`, `.tasks/task028.md`, `apps/desktop/tests/desktop_react_exploration_surfaces_tests.ts`, `apps/desktop/public/styles.css`.
- [x] 실행한 테스트 명령과 결과: `node --test --experimental-strip-types apps/desktop/tests/desktop_react_exploration_surfaces_tests.ts` 통과.
- [x] 검증한 항목: arrange apply/cancel visibility, CSS overflow policy, 모바일 wrap rule 유지.
- [x] 남은 위험 요소: 실제 viewport screenshot에서 horizontal scroll affordance와 Penpot visual fidelity를 추가 확인해야 한다.
- [x] 후속 태스크에서 이어받아야 할 내용: Canvas 실제 mutation/arrange visual evidence와 Attachments route fidelity가 남아 있다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 아직 도달하지 않았다.
- [x] 남은 목표는 Canvas visual evidence, Attachments library/context, Backup guided safety, final visual gate다.
- [x] 다음 우선순위는 Attachments library와 global search asset result의 실제 사용자 흐름 검증이다.
- [x] 다음 태스크는 기능 2~3개 단위를 넘지 않도록 제한한다.
- [x] 다음 태스크는 테스트와 검증을 포함한다.
- [x] 다음 태스크가 `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.

## 14. Stop Conditions

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
