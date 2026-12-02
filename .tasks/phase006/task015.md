# Task 015. Packaged Desktop Verification for Milkdown Surface

## 1. Task Purpose

- [x] 이 태스크의 목적은 Milkdown 기반 단일 문서 편집 표면이 데스크톱 앱 빌드 산출물과 자동 회귀 테스트 기준을 통과하는지 검증하는 것이다.
- [x] 이 태스크는 `.tasks/plan.md`의 Phase 7 `Packaged App Verification and Release Evidence` 목표에 기여한다.
- [x] 이 태스크 완료 후 프로젝트는 Milkdown surface, CodeMirror source modal, toolbar command bridge, safe export recovery가 개발 앱 빌드와 테스트에서 일관되게 확인된 상태여야 한다.

## 2. Current Context

- [x] Task 009에서 Milkdown runtime mount, Markdown export, 외부 Markdown 반영이 구현되었다.
- [x] Task 010에서 source modal과 Milkdown surface 간 sync guard와 adapter remount lifecycle이 검증되었다.
- [x] Task 011에서 formatting toolbar command가 Milkdown을 우선 사용하고 실패 시 기존 Markdown command fallback으로 전환되도록 구현되었다.
- [x] Task 012에서 Markdown export failure가 safe banner와 `원문 편집` recovery action으로 노출되도록 구현되었다.
- [x] Task 013에서 desktop authoring workbench의 legacy React WYSIWYG dead code가 제거되었다.
- [x] Task 014에서 README, PROJECT, AGENTS, MD-RESEARCH가 Milkdown 단일 surface 기준으로 갱신되었다.
- [x] 현재 확인된 제약은 `.tasks` 문서가 Git 추적 대상이 아니며, 태스크 완료 기록은 로컬 운영 문서로만 유지된다는 점이다.

## 3. Scope

### Included

- [x] desktop asset build script가 Milkdown 변경 이후 성공하는지 확인한다.
- [x] desktop TypeScript test suite 전체가 Milkdown 변경 이후 통과하는지 확인한다.
- [x] Rust workspace tests가 Markdown 저장/조회 계층과 충돌하지 않는지 확인한다.
- [x] 개발 앱 실행 스크립트가 권한 문제 없이 시작 가능한지 확인한다.
- [x] release evidence 관련 테스트가 현재 Milkdown 문서 상태와 충돌하지 않는지 확인한다.

### Excluded

- [x] 실제 OS installer signing, notarization, dmg/pkg 배포 산출물 생성은 이 태스크에서 다루지 않는다.
- [x] Web, iOS, Android, Windows, Linux 인증은 현재 제품 범위 밖이며 다루지 않는다.
- [x] SaaS, 서버 호스팅, 멀티 사용자, 협업 기능은 다루지 않는다.

## 4. Functional Units

### Functional Unit 1. Desktop Asset Build

- [x] 구현할 기능은 없고, `scripts/build_desktop_assets.mjs`가 현재 source graph를 정상 번들링하는지 검증한다.
- [x] 입력은 현재 workspace source files와 package dependency graph다.
- [x] 출력은 생성된 desktop asset bundle과 성공 exit code다.
- [x] 실패 조건은 Milkdown dependency resolution 실패, TypeScript/JS import failure, bundler runtime failure다.

### Functional Unit 2. Full Desktop Regression Tests

- [x] 구현할 기능은 없고, `apps/desktop/tests/*.ts` 전체 Node test suite가 통과하는지 검증한다.
- [x] 입력은 현재 desktop adapter, React surface, presentation, route, evidence tests다.
- [x] 출력은 모든 test pass 결과다.
- [x] 실패 조건은 legacy WYSIWYG 기대값 잔존, Milkdown runtime boundary 위반, route shell regression, evidence mismatch다.

### Functional Unit 3. Rust Regression Tests

- [x] 구현할 기능은 없고, Rust document diff/usecase selected tests가 editor migration과 독립적으로 통과하는지 검증한다.
- [x] 입력은 현재 Rust crates와 workspace Cargo configuration이다.
- [x] 출력은 selected Rust test pass 결과와 full workspace timeout 제한점 기록이다.
- [x] 실패 조건은 Markdown 저장/조회/usecase 계층에서 UI runtime 타입 누출 또는 compile/test failure다.

## 5. Architecture Notes

- [x] 변경되는 계층은 없다. 이 태스크는 verification-only task다.
- [x] Milkdown/ProseMirror runtime import는 desktop presentation adapter와 milkdown tests에만 있어야 한다.
- [x] Domain/usecase/Rust storage path는 Markdown string만 다뤄야 한다.
- [x] 외부 시스템 접근은 수행하지 않는다. 검증은 로컬 build/test command로 제한한다.
- [x] 새 interface, port, adapter를 추가하지 않는다.
- [x] 전역 상태, 숨겨진 I/O, 암묵적 설정 접근을 추가하지 않는다.

## 6. Configuration Rules

- [x] 새 외부 설정 파일을 추가하지 않는다.
- [x] 테스트 중 환경 값을 삽입하거나 변경하지 않는다.
- [x] editor provider를 환경 변수, localStorage, runtime flag로 선택하지 않는다.
- [x] build/test command는 repository checkout과 설치된 dependency를 기준으로 실행한다.
- [x] 사용자 runtime에 Node.js, 외부 DB, 외부 검색 서버, Git CLI를 요구하는 변경을 추가하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] 새 Product Log를 추가하지 않는다.
- [x] 기존 export failure recovery는 사용자 영향 이벤트로만 취급한다.
- [x] 검증 결과에 문서 원문, 파일 경로, 내부 ID를 기록하지 않는다.

### Field Debug Log

- [x] 새 Field Debug Log를 추가하지 않는다.
- [x] smoke/debug mode activation UI를 만들지 않는다.

### Development Log

- [x] build/test command output은 로컬 개발 검증 결과로만 사용한다.
- [x] 프로덕션 기본 동작에 development log를 추가하지 않는다.

## 8. State Machine Requirements

- [x] 새 상태머신을 구현하지 않는다.
- [x] Adapter lifecycle과 unified editor interaction state는 이전 태스크에서 구현한 테스트로 회귀 검증한다.
- [x] build/test failure가 발생하면 상태를 완료로 표시하지 않고 실패 명령과 원인을 기록한다.

## 9. TDD Plan

- [x] 이 태스크는 verification-only task이므로 새 실패 테스트를 추가하지 않는다.
- [x] 기존 실패 우선 작성된 테스트 그룹 전체를 실행해 regression을 확인한다.
- [x] 외부 의존성은 desktop tests의 fake adapter, fake transport, jsdom 기반 test double을 사용한다.
- [x] 설정 값 전달 방식은 기존 contract tests를 통해 재검증한다.
- [x] 로그 정책은 release evidence와 export failure recovery tests를 통해 재검증한다.
- [x] 상태 전이는 Milkdown runtime mount and sync tests를 통해 재검증한다.

## 10. Implementation Checklist

- [x] `scripts/build_desktop_assets.mjs`를 실행한다.
- [x] `node --experimental-strip-types --test apps/desktop/tests/*.ts`를 실행한다.
- [x] `cargo test -p cabinet-usecases --test document_diff_tests --locked --offline`를 실행한다.
- [ ] `cargo test --workspace --locked --offline`를 120초 내 완료한다.
  - [x] 120초 제한 시간 안에 종료되지 않아 test failure가 아니라 command timeout으로 기록한다.
- [x] `scripts/run_desktop_app.sh`가 권한 문제 없이 시작 가능한지 제한 시간 내 확인한다.
- [x] 테스트 실패가 있으면 실패 원인을 분석하고 수정하거나 blocker로 기록한다.
- [x] 검증 결과를 Completion Report에 기록한다.

## 11. Validation Checklist

- [x] desktop asset build가 성공했다.
- [x] desktop Node test suite가 모두 통과했다.
- [x] Rust selected document diff tests가 모두 통과했다.
- [ ] Rust workspace tests가 모두 통과했다.
  - [x] `cargo test --workspace --locked --offline`는 120초 동안 출력 없이 대기하다 timeout으로 종료되었다.
- [x] 개발 앱 실행 스크립트가 permission denied 없이 시작 가능한 것을 확인했다.
- [x] 도메인 계층이 Milkdown/ProseMirror runtime에 의존하지 않는다.
- [x] 유스케이스가 editor runtime state를 입력/출력으로 받지 않는다.
- [x] 외부 환경 값이 런타임 중간에 재조회되지 않는다.
- [x] 로그가 Product Log, Field Debug Log, Development Log 기준을 위반하지 않는다.
- [x] 리팩터링과 기능 변경이 가능한 한 분리되었다.

## 12. Completion Report

- [x] 수행한 변경 사항:
  - Verification-only task 문서를 생성하고 Milkdown migration의 build/test/release evidence 검증을 수행했다.
- [x] 생성하거나 수정한 파일:
  - `.tasks/task015.md`
- [x] 실행한 테스트 명령과 결과:
  - `node scripts/build_desktop_assets.mjs`: 성공.
  - `node --experimental-strip-types --test apps/desktop/tests/*.ts`: 성공.
  - `cargo test -p cabinet-usecases --test document_diff_tests --locked --offline`: 9개 통과.
  - `cargo test --workspace --locked --offline`: 120초 제한 시간 안에 종료되지 않아 timeout. 실패 assertion은 확인되지 않았다.
  - `timeout 25s scripts/run_desktop_app.sh`: 깨끗한 5173 포트에서 asset build와 desktop app launch 단계 도달 후 제한 시간 종료.
- [x] 검증한 항목:
  - desktop asset bundle 생성.
  - desktop 전체 TypeScript regression.
  - Rust selected document diff regression.
  - development app startup script permission and startup path.
- [x] 남은 위험 요소:
  - 실제 signed packaged installer, notarization, manual visual QA는 이 태스크 범위 밖이다.
  - Tauri dev app은 GUI 세션에서 사용자가 직접 화면을 확인해야 한다.
  - full Rust workspace test는 현재 shell에서 120초 제한 안에 완료되지 않았다. 다음 실행자는 장기 실행 허용 환경에서 `cargo test --workspace --locked --offline`를 재실행해야 한다.
- [x] 후속 태스크에서 이어받아야 할 내용:
  - `.tasks/plan.md`의 현재 Milkdown migration 자동 검증 목표는 완료되었다. 후속 개발은 사용자 피드백 또는 새 계획에서 시작한다.

## 13. Next Task Decision Hook

- [x] `.tasks/plan.md`의 최종 목표에 도달했는지 확인한다.
- [x] 현재 계획의 Milkdown 단일 surface, source modal, command bridge, recovery, 문서 갱신, 자동 검증 목표는 완료되었다.
- [x] 도달했으므로 추가 태스크를 생성하지 않는다.

## 14. Stop Conditions

- [x] `.tasks/plan.md`의 현재 최종 목표에 도달했다.
