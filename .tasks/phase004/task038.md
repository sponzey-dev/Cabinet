# Task 038. macOS Tauri App Package Build Verification

## 1. Task Purpose

- [x] 이 태스크의 목적은 현재 desktop UI 산출물이 macOS Tauri `.app` bundle로 패키징 가능한지 검증하는 것이다.
- [x] 이 태스크는 `.tasks/plan.md` Phase 11 `Visual Fidelity Gate and Packaged App Verification`의 packaged app verification 목표에 직접 기여한다.
- [x] 완료 후 사용자가 실행할 수 있는 macOS desktop app artifact가 현재 source와 asset build 기준으로 생성되어야 한다.

## 2. Current Context

- [x] `task037`에서 desktop asset build와 packaged evidence contract tests가 통과했다.
- [x] `apps/desktop/src-tauri/tauri.conf.json`은 `beforeBuildCommand`로 `node ../../scripts/build_desktop_assets.mjs`를 사용한다.
- [x] 현재 plan의 최종 완료에는 packaged app smoke가 필요하지만, 우선 package build 자체가 통과해야 한다.
- [x] 실제 화면 조작, screenshot comparison, manual smoke evidence는 후속 태스크로 분리한다.

## 3. Scope

### Included

- [x] 현재 macOS 환경에서 Tauri build command를 실행한다.
- [x] `.app` bundle 또는 Tauri build artifact가 생성되는지 확인한다.
- [x] 실패 시 build config, asset path, compile error 중 원인 하나만 좁게 수정한다.

### Excluded

- [x] Windows/Linux package build는 현재 scope가 아니다.
- [x] iOS/Android/Web product build는 현재 scope가 아니다.
- [x] Penpot screenshot visual comparison은 이 태스크에서 다루지 않는다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: Tauri CLI가 현재 desktop app package build를 시작하고 asset prebuild를 실행하는지 확인한다.
- [x] 입력: `apps/desktop/src-tauri/tauri.conf.json`, `scripts/build_desktop_assets.mjs`, Cargo workspace.
- [x] 출력: Tauri build process result.
- [x] 성공 조건: build process가 exit code 0으로 종료된다.
- [x] 실패 조건: asset path, config path, Rust compile, bundle toolchain 오류가 발생한다.

### Functional Unit 2

- [x] 구현할 기능: macOS `.app` bundle artifact 경로를 확인한다.
- [x] 입력: Tauri target output directory.
- [x] 출력: generated `.app` path 또는 명확한 missing artifact report.
- [x] 성공 조건: `.app` bundle이 존재하고 내부 `Contents` 구조가 생성되어 있다.
- [x] 실패 조건: build는 통과했지만 user-runnable app artifact가 없다.

### Functional Unit 3

- [x] 필요한 경우에만 작성한다.
- [x] 구현할 기능: package build 실패 시 최소 config/build script 수정.
- [x] 입력: 실패 메시지와 관련 파일.
- [x] 출력: 작은 patch와 재검증 결과.
- [x] 성공 조건과 실패 조건을 테스트/빌드 결과로 판정한다.

## 5. Architecture Notes

- [x] 변경되는 계층은 실패가 발생한 경우 Tauri app shell config 또는 build tool adapter로 제한한다.
- [x] 도메인, 유스케이스, 어댑터, 인프라 책임을 변경하지 않는다.
- [x] 의존성 방향이 안쪽으로 향하는지 확인한다.
- [x] 외부 시스템 접근은 Tauri build tool과 filesystem artifact inspection에 한정한다.
- [x] production runtime이 build evidence tool을 import하지 않는다.
- [x] 전역 상태, 숨겨진 I/O, 암묵적 설정 접근을 추가하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정 파일 의존을 추가하지 않는다.
- [x] 환경 값은 새로 추가하지 않는다.
- [x] 최초 수신 이후 환경 값을 전역 상수처럼 사용하지 않는다.
- [x] build command는 repository의 기존 Tauri config를 사용한다.
- [x] 프로세스 중간에 환경 설정 값을 삽입하거나 변경하지 않는다.
- [x] 런타임 중간 재설정, 동적 환경 변경, 숨겨진 설정 조회를 금지한다.

## 7. Logging Requirements

### Product Log

- [x] Product Log는 추가하지 않는다.
- [x] package build output을 production log로 연결하지 않는다.
- [x] 민감 정보와 과도한 내부 상태를 기록하지 않는다.

### Field Debug Log

- [x] Field Debug Log는 필요하지 않다.
- [x] 활성화 조건을 추가하지 않는다.
- [x] 민감 정보 마스킹 기준을 변경하지 않는다.
- [x] 보존 범위와 사용 범위를 변경하지 않는다.

### Development Log

- [x] Development Log는 build command output과 task completion report로 한정한다.
- [x] 프로덕션 기본 동작에 포함되지 않도록 한다.
- [x] 테스트 완료 후 runtime 로그를 추가하지 않는다.

## 8. State Machine Requirements

- [x] 새 product state machine은 필요하지 않다.
- [x] build verification state는 `Pending -> Building -> Verified | Failed`로 task report에만 기록한다.
- [x] 복잡한 내부 흐름을 암묵적 플래그 조합으로 추가하지 않는다.
- [x] 실패 상태와 종료 상태를 build exit code와 artifact existence로 정의한다.
- [x] 상태 전이를 테스트 가능하게 만든다.

## 9. TDD Plan

- [x] 이 태스크는 build verification task이며 새 product behavior를 추가하지 않는다.
- [x] 기존 asset/build identity/package contract tests가 `task037`에서 먼저 통과했음을 선행 조건으로 사용한다.
- [x] 실패가 발생하면 관련 test 또는 build reproduction command를 먼저 실행한다.
- [x] 정상 케이스는 Tauri build exit code 0과 `.app` artifact existence로 검증한다.
- [x] 실패 케이스는 build error code와 missing artifact report로 기록한다.
- [x] 외부 의존성은 추가하지 않는다.
- [x] 설정 값 전달 방식 테스트는 새 설정을 추가하지 않는 것으로 검증한다.
- [x] 로그 정책 검증은 runtime log 변경 없음으로 검증한다.
- [x] 상태 전이 구현은 추가하지 않는다.
- [x] 테스트를 통과하는 최소 수정만 작성한다.
- [x] 테스트 통과 후 구조를 정리한다.

## 10. Implementation Checklist

- [x] `.tasks/task038.md`를 생성한다.
- [x] Tauri build command를 확인한다.
- [x] macOS package build를 실행한다.
- [x] build output에서 `.app` artifact 경로를 확인한다.
- [x] 실패가 있으면 원인을 확인한다.
- [x] 필요한 경우 최소 수정한다.
- [x] 계층 간 의존성을 확인한다.
- [x] 외부 의존성이 경계 계층에만 있는지 확인한다.
- [x] 설정 값 전달 방식이 명시적인지 확인한다.
- [x] 관련 검증 명령을 실행한다.

## 11. Validation Checklist

- [x] 기능 요구사항이 충족되었다.
- [x] package build가 통과한다.
- [x] 선행 regression tests가 통과한 상태에서 실행되었다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.
- [x] 유스케이스가 명시적 입력과 출력을 가진다.
- [x] 외부 환경 값이 런타임 중간에 재조회되지 않는다.
- [x] 외부 환경 값이 전역 상수처럼 사용되지 않는다.
- [x] 로그가 Product Log, Field Debug Log, Development Log 기준에 맞게 분리되었다.
- [x] 개발용 로그가 프로덕션 기본 동작에 포함되지 않는다.
- [x] 복잡한 흐름이 task-level build state로만 표현되었다.
- [x] 검증 작업과 기능 변경이 가능한 한 분리되었다.

## 12. Completion Report

태스크 완료 후 다음 내용을 기록한다.

- [x] 수행한 변경 사항: macOS Tauri package build를 실행하고 `.app` bundle artifact를 확인했다.
- [x] 생성하거나 수정한 파일: `.tasks/task038.md`, `target/release/bundle/macos/Sponzey Cabinet.app`.
- [x] 실행한 테스트 명령과 결과: `npm exec -- tauri --version` 통과, `tauri-cli 2.11.3`.
- [x] 실행한 테스트 명령과 결과: `npm exec -- tauri build` 통과, release build 완료, `.app` bundle 생성.
- [x] 실행한 테스트 명령과 결과: `test -d "target/release/bundle/macos/Sponzey Cabinet.app/Contents/MacOS" && test -f "target/release/bundle/macos/Sponzey Cabinet.app/Contents/Info.plist"` 통과.
- [x] 검증한 항목: beforeBuildCommand asset build 실행, Rust release compile, macOS bundle generation, 기본 bundle structure.
- [x] 남은 위험 요소: 실제 GUI 실행 smoke, route별 screenshot/visual comparison, accessibility runtime evidence는 아직 별도 태스크로 남아 있다.
- [x] 후속 태스크에서 이어받아야 할 내용: 생성된 `.app` 또는 dev app을 실제로 실행해 Home/Document/Graph/Canvas/Attachments/Backup route가 화면에 표시되는지 smoke로 확인한다.

## 13. Next Task Decision Hook

이 태스크 완료 후 반드시 다음 판단을 수행한다.

- [x] `plan.md`의 최종 목표에 도달했는지 확인한다.
- [x] 도달했다면 추가 태스크를 생성하지 않는다.
- [x] 도달하지 못했다면 남은 목표를 정리한다.
- [x] 남은 목표 중 가장 우선순위가 높은 작업을 선택한다.
- [x] 다음 태스크가 기능 2~3개 단위를 넘지 않도록 범위를 제한한다.
- [x] 다음 태스크가 테스트와 검증을 포함하도록 정의한다.
- [x] 다음 태스크가 `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 태스크 파일명을 결정한다.
- [ ] 다음 태스크를 `taskXXX.md`로 생성한다.

## 14. Stop Conditions

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
