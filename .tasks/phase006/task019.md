# Task 019. Bundle Crepe Theme CSS for Playground-Like Surface

## 1. Task Purpose

- [x] Crepe editor theme CSS를 desktop asset build 산출물에 포함한다.
- [x] 이 태스크는 `.tasks/plan.md` Phase 12 `Playground Fidelity and Manual GUI Gate`의 visual fidelity 준비에 기여한다.
- [x] 완료 후 `scripts/run_desktop_app.sh`가 생성하는 dist CSS에는 Crepe theme와 Cabinet styles가 함께 포함된다.

## 2. Current Context

- [x] task018에서 default document surface runtime이 `milkdown-crepe`로 전환되었다.
- [x] 현재 build script는 `apps/desktop/public/styles.css`만 dist로 복사한다.
- [x] Crepe runtime은 생성되지만 theme CSS가 bundle되지 않아 Milkdown playground와 다르게 보일 수 있다.

## 3. Scope

### Included

- [x] desktop asset builder가 `node_modules/@milkdown/crepe/lib/theme/crepe/style.css`를 읽어 dist `styles.css` 앞부분에 포함한다.
- [x] build identity/source path test에 Crepe theme source를 반영한다.
- [x] dist `styles.css`에 Crepe theme marker와 Cabinet CSS가 함께 있는지 테스트한다.

### Excluded

- [x] Cabinet design token 재조정은 후속 태스크로 남긴다.
- [x] Crepe command mapping은 이번 태스크에서 다루지 않는다.
- [x] Manual GUI screenshot verification은 후속 태스크로 남긴다.

## 4. Functional Units

### Functional Unit 1

- [x] 기능: Crepe theme CSS를 dist stylesheet에 합성한다.
- [x] 입력: Crepe package CSS and Cabinet public CSS.
- [x] 출력: single dist `styles.css`.
- [x] 성공 조건: dist CSS contains Crepe theme and existing Cabinet shell styles.
- [x] 실패 조건: build output lacks Crepe theme or drops Cabinet styles.

### Functional Unit 2

- [x] 기능: asset build evidence에 Crepe theme source path를 포함한다.
- [x] 입력: buildDesktopAssets return value.
- [x] 출력: sourcePaths includes package manifest and lock evidence for Crepe theme dependency.
- [x] 성공 조건: build identity test can detect package graph participation and dist CSS contains Crepe markers.
- [x] 실패 조건: theme changes do not affect artifact evidence.

## 5. Architecture Notes

- [x] 변경 계층은 desktop build adapter and tests only다.
- [x] Domain/usecase/storage/Rust는 변경하지 않는다.
- [x] Crepe CSS is bundled at build time; no runtime file lookup from app logic.

## 6. Configuration Rules

- [x] 환경 변수나 외부 config file을 추가하지 않는다.
- [x] 사용자가 수동으로 CSS path를 설정하지 않아도 된다.
- [x] 빌드 시 workspace dependency에서 CSS를 읽는다.

## 7. Logging Requirements

### Product Log

- [x] Product Log 변경은 필요하지 않다.

### Field Debug Log

- [x] Field Debug Log 변경은 필요하지 않다.

### Development Log

- [x] Development Log 변경은 필요하지 않다.

## 8. State Machine Requirements

- [x] Runtime state machine 변경은 필요하지 않다.

## 9. TDD Plan

- [x] 실패하는 asset builder source path/CSS content test를 먼저 작성한다.
- [x] build script를 최소 변경으로 구현한다.
- [x] targeted build identity test and desktop asset build를 실행한다.

## 10. Implementation Checklist

- [x] build identity test를 갱신한다.
- [x] 테스트 실패를 확인한다.
- [x] asset builder가 Crepe CSS와 Cabinet CSS를 합성하도록 수정한다.
- [x] targeted tests를 실행한다.
- [x] desktop asset build를 실행한다.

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

## 12. Completion Report

- [x] 수행한 변경 사항을 요약한다.
  - Desktop asset builder가 Crepe classic theme CSS와 Cabinet public CSS를 하나의 dist `styles.css`로 합성하도록 변경했다.
  - Build identity test가 package manifest/lock evidence와 dist CSS markers를 검증하도록 보강했다.
- [x] 생성하거나 수정한 파일을 기록한다.
  - `.tasks/task019.md`
  - `scripts/desktop_asset_builder.mjs`
  - `apps/desktop/tests/desktop_build_identity_contract_tests.ts`
- [x] 실행한 테스트 명령과 결과를 기록한다.
  - `node --experimental-strip-types --test apps/desktop/tests/desktop_build_identity_contract_tests.ts`
    - implementation 전: expected source path/CSS marker missing으로 실패 확인.
    - implementation 후: 3 pass, 0 fail.
  - `node scripts/build_desktop_assets.mjs`
    - pass. `apps/desktop/dist` built.
  - `node --experimental-strip-types --test apps/desktop/tests/*.ts`
    - 692 pass, 0 fail.
- [x] 검증한 항목을 기록한다.
  - dist stylesheet includes `--crepe-color-background`, `.milkdown`, and `.desktop-shell`.
  - Build identity source paths include `apps/desktop/package.json` and `package-lock.json`.
  - Source paths still exclude absolute paths and `node_modules`.
- [x] 남은 위험 요소를 기록한다.
  - Manual GUI verification is still required to confirm visual fidelity.
  - Crepe command mapping and Cabinet syntax fidelity remain follow-up work.
- [x] 후속 태스크에서 이어받아야 할 내용을 기록한다.
  - Next task should map Cabinet toolbar commands through Crepe where possible and keep fallback behavior explicit.

## 13. Next Task Decision Hook

- [x] `.tasks/plan.md`의 Crepe/playground-like 최종 목표에 도달했는지 확인한다.
- [x] 도달하지 못했다면 다음 우선순위를 정리한다.
- [x] 다음 우선순위가 Crepe command mapping 또는 Cabinet syntax fidelity인지 확인한다.

## 14. Stop Conditions

- [ ] Crepe package CSS path is unavailable in the installed package.
- [ ] Asset build cannot include theme CSS without adding runtime config.
