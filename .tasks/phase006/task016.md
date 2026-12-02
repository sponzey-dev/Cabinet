# Task 016. Crepe Dependency and Boundary Contract

## 1. Task Purpose

- [x] `@milkdown/crepe`를 desktop app 전용 의존성으로 도입한다.
- [x] 이 태스크는 `.tasks/plan.md`의 Phase 8 `Crepe Dependency and Boundary Contract`에 기여한다.
- [x] 완료 후 프로젝트는 Milkdown playground-like surface를 구현하기 위한 Crepe dependency, license 문서, boundary regression test를 가진다.

## 2. Current Context

- [x] task001-task015는 Milkdown core/preset 기반 단일 editor surface와 CodeMirror raw source modal을 구현했다.
- [x] 사용자 검증 결과 현재 editor는 `https://milkdown.dev/playground`의 Crepe 기반 authoring UI와 다르다.
- [x] 현재 desktop app package에는 `@milkdown/core`, preset, plugin, utils dependencies가 있으나 `@milkdown/crepe`는 없다.
- [x] 이번 태스크는 user-visible editor switch를 수행하지 않고 Crepe를 도입할 수 있는 안전한 dependency boundary를 먼저 만든다.

## 3. Scope

### Included

- [x] `apps/desktop/package.json`에 `@milkdown/crepe`를 Milkdown과 같은 `7.21.3` 버전으로 추가한다.
- [x] `package-lock.json`을 dependency graph와 일치시킨다.
- [x] desktop Milkdown skeleton test에 Crepe dependency placement 검증을 추가한다.
- [x] README third-party library table에 Crepe 라이선스와 사용 목적을 추가한다.

### Excluded

- [x] Crepe runtime adapter 구현은 이번 태스크에서 다루지 않는다.
- [x] default document surface를 Crepe로 전환하지 않는다.
- [x] Crepe CSS/theme 적용은 후속 태스크로 넘긴다.

## 4. Functional Units

### Functional Unit 1

- [x] 기능: Crepe dependency를 desktop package에만 추가한다.
- [x] 입력: existing workspace package manifests.
- [x] 출력: desktop package and root lockfile updated.
- [x] 성공 조건: desktop package has `@milkdown/crepe: 7.21.3`; root/editor/ui packages do not depend on Crepe.
- [x] 실패 조건: Crepe dependency leaks into root devDependencies, `packages/editor`, `packages/ui`, Rust crates or usecase/domain packages.

### Functional Unit 2

- [x] 기능: dependency boundary를 자동 테스트로 고정한다.
- [x] 입력: package manifests and target test file.
- [x] 출력: failing-then-passing Node test assertion.
- [x] 성공 조건: skeleton test fails before dependency install and passes after install.
- [x] 실패 조건: test does not detect missing Crepe dependency or allows Crepe outside desktop.

### Functional Unit 3

- [x] 기능: README library/license inventory를 갱신한다.
- [x] 입력: npm package license result and README license table.
- [x] 출력: README includes `@milkdown/crepe`, version, MIT license, usage.
- [x] 성공 조건: README accurately states Crepe is used for playground-like Milkdown authoring UI.
- [x] 실패 조건: README says Crepe is active default runtime before the adapter switch task.

## 5. Architecture Notes

- [x] 변경 계층은 desktop presentation dependency boundary와 documentation only다.
- [x] Domain, usecase, Rust, `packages/editor`, `packages/ui`는 변경하지 않는다.
- [x] 의존성 방향은 desktop adapter boundary에서 Milkdown/Crepe runtime으로만 향한다.
- [x] 외부 시스템 접근은 npm install command와 package metadata verification only다.
- [x] Crepe runtime implementation port는 후속 task에서 `DocumentEditorSurfaceAdapter` 뒤에 둔다.
- [x] 전역 상태, 숨겨진 I/O, 암묵적 설정 접근을 추가하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정 파일을 추가하지 않는다.
- [x] 환경 값을 추가하거나 런타임 중간에 변경하지 않는다.
- [x] Crepe 활성화는 환경 변수나 hidden feature flag로 제어하지 않는다.
- [x] 앱 설치 후 수동 설정 없이 dependency가 bundled asset build에 포함될 수 있어야 한다.

## 7. Logging Requirements

### Product Log

- [x] Product Log 변경은 필요하지 않다.

### Field Debug Log

- [x] Field Debug Log 변경은 필요하지 않다.

### Development Log

- [x] Development Log 변경은 필요하지 않다.
- [x] dependency verification은 test output으로만 확인한다.

## 8. State Machine Requirements

- [x] 이번 태스크에는 runtime lifecycle state machine 변경이 필요하지 않다.
- [x] Crepe lifecycle state machine은 후속 adapter skeleton task에서 정의한다.

## 9. TDD Plan

- [x] 실패하는 dependency boundary assertion을 먼저 작성한다.
- [x] `@milkdown/crepe` dependency를 설치해 테스트를 통과시킨다.
- [x] root/editor/ui package에 Crepe가 없는지 테스트한다.
- [x] README license inventory를 갱신한다.
- [x] targeted Node test와 desktop asset build를 실행한다.

## 10. Implementation Checklist

- [x] `desktop_milkdown_skeleton_tests.ts`에 Crepe dependency assertion을 추가한다.
- [x] 테스트 실패를 확인한다.
- [x] `@milkdown/crepe@7.21.3`을 desktop workspace dependency로 설치한다.
- [x] README license table에 Crepe를 추가한다.
- [x] 계층 간 의존성을 확인한다.
- [x] 외부 의존성이 desktop package 경계에만 있는지 확인한다.
- [x] 모든 targeted 테스트를 실행한다.

## 11. Validation Checklist

- [x] 기능 요구사항이 충족되었다.
- [x] 테스트가 모두 통과한다.
- [x] 실패 테스트가 먼저 작성되었다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.
- [x] 유스케이스가 명시적 입력과 출력을 가진다.
- [x] 외부 환경 값이 런타임 중간에 재조회되지 않는다.
- [x] 외부 환경 값이 전역 상수처럼 사용되지 않는다.
- [x] 로그 정책 변경이 없으며 로그 분리 원칙을 위반하지 않는다.
- [x] 개발용 로그가 프로덕션 기본 동작에 포함되지 않는다.
- [x] 복잡한 흐름이 추가되지 않았다.
- [x] 리팩터링과 기능 변경이 작고 리뷰 가능한 단위로 유지되었다.

## 12. Completion Report

- [x] 수행한 변경 사항을 요약한다.
  - `@milkdown/crepe@7.21.3`을 desktop workspace dependency로 추가했다.
  - Crepe dependency boundary test를 추가했고, 설치 전 실패와 설치 후 성공을 확인했다.
  - README license inventory에 `@milkdown/crepe` MIT 항목을 추가했다.
- [x] 생성하거나 수정한 파일을 기록한다.
  - `.tasks/plan.md`
  - `.tasks/task016.md`
  - `apps/desktop/package.json`
  - `package-lock.json`
  - `apps/desktop/tests/desktop_milkdown_skeleton_tests.ts`
  - `README.md`
- [x] 실행한 테스트 명령과 결과를 기록한다.
  - `node --experimental-strip-types --test apps/desktop/tests/desktop_milkdown_skeleton_tests.ts`
    - dependency 추가 전: 5 pass, 1 fail. `@milkdown/crepe` missing assertion 실패 확인.
    - dependency 추가 후: 6 pass, 0 fail.
  - `node scripts/build_desktop_assets.mjs`
    - pass. `apps/desktop/dist` built.
- [x] 검증한 항목을 기록한다.
  - Crepe is declared only in the desktop app package.
  - Root, `packages/editor`, `packages/ui` do not declare Crepe.
  - No runtime config, env or logging behavior was added.
- [x] 남은 위험 요소를 기록한다.
  - Crepe runtime adapter, CSS/theme, command mapping and user-visible default switch are not implemented yet.
  - Crepe export normalization risk remains for follow-up round-trip tests.
- [x] 후속 태스크에서 이어받아야 할 내용을 기록한다.
  - Next task must inspect installed Crepe API and implement a desktop-only Crepe adapter skeleton behind `DocumentEditorSurfaceAdapter`.

## 13. Next Task Decision Hook

- [x] `.tasks/plan.md`의 Crepe/playground-like 최종 목표에 도달했는지 확인한다.
- [x] 도달했다면 추가 태스크를 생성하지 않는다.
- [x] 도달하지 못했다면 남은 목표를 정리한다.
- [x] 다음 우선순위가 Crepe adapter skeleton인지 확인한다.
- [x] 다음 태스크가 기능 2~3개 단위를 넘지 않도록 범위를 제한한다.
- [x] 다음 태스크가 테스트와 검증을 포함하도록 정의한다.
- [x] 다음 태스크가 `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.

## 14. Stop Conditions

- [ ] Crepe dependency를 설치할 수 없다.
- [ ] Crepe license가 프로젝트에 부적합하다.
- [ ] package graph가 desktop boundary 밖으로 Crepe dependency를 강제한다.
- [ ] targeted test 또는 asset build 실패 원인이 이번 태스크 범위 밖이다.
