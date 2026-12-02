# Task 037. Desktop Asset Build and Packaged Evidence Contract Verification

## 1. Task Purpose

- [x] 이 태스크의 목적은 Penpot `20260721` UI 적용 결과가 데스크톱 앱 산출물로 빌드 가능한지 확인하는 것이다.
- [x] 이 태스크는 `.tasks/plan.md` Phase 11 `Visual Fidelity Gate and Packaged App Verification`의 packaged app smoke 선행 조건에 기여한다.
- [x] 완료 후 `apps/desktop/dist` 산출물, build identity 계약, packaged smoke evidence parser/harness가 현재 source 기준으로 통과해야 한다.

## 2. Current Context

- [x] `task035`에서 desktop TypeScript 전체 테스트 630개가 통과했다.
- [x] `task036`에서 `cargo test --workspace`가 exit code 0으로 통과했다.
- [x] 현재 남은 plan 목표는 실제 앱 산출물과 packaged verification evidence를 현재 source fingerprint에 연결하는 것이다.
- [x] Tauri `.app` packaging과 실제 수동 UI 확인은 후속 태스크로 분리한다.

## 3. Scope

### Included

- [x] `scripts/build_desktop_assets.mjs`를 실행해 desktop static asset bundle을 생성한다.
- [x] build identity, app artifact fingerprint, packaged smoke evidence contract tests를 실행한다.
- [x] 실패 시 asset builder, contract, test fixture 중 원인 파일만 좁게 수정한다.

### Excluded

- [x] 실제 macOS `.app` bundle 생성은 이 태스크에서 다루지 않는다.
- [x] Tauri window를 직접 띄워 screenshot을 촬영하는 visual comparison은 이 태스크에서 다루지 않는다.
- [x] Penpot baseline export 갱신은 이 태스크에서 다루지 않는다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: desktop asset build가 `index.html`, `styles.css`, `app.bundle.js`를 생성하는지 확인한다.
- [x] 입력: 현재 repository source와 `scripts/build_desktop_assets.mjs`.
- [x] 출력: `apps/desktop/dist` 산출물과 source path inventory.
- [x] 성공 조건: build script가 exit code 0으로 끝나고 세 산출물이 존재한다.
- [x] 실패 조건: bundle 생성 실패, 누락 산출물, source path inventory 오류가 발생한다.

### Functional Unit 2

- [x] 구현할 기능: build identity와 artifact fingerprint 계약이 현재 산출물을 기준으로 통과하는지 확인한다.
- [x] 입력: desktop builder output, source fingerprint, app artifact fingerprint.
- [x] 출력: deterministic immutable build identity.
- [x] 성공 조건: contract tests가 source/app/artifact count와 digest를 검증한다.
- [x] 실패 조건: 내부 path, node_modules path, 누락 artifact, invalid digest가 발생한다.

### Functional Unit 3

- [x] 구현할 기능: packaged smoke evidence parser와 release harness가 사용자 노출 금지 정보 없이 receipt를 생성하는지 확인한다.
- [x] 입력: initial/restart packaged smoke stdout fixture, build identity.
- [x] 출력: release evidence receipt.
- [x] 성공 조건: stdout, profile path, 내부 fixture 원문을 receipt에 보존하지 않는다.
- [x] 실패 조건: process exit failure, profile mismatch, p95 budget 초과, workflow evidence 누락을 통과 처리한다.

## 5. Architecture Notes

- [x] 변경되는 계층은 검증이 실패하는 경우에만 desktop development tool 또는 presentation contract로 제한한다.
- [x] 도메인, 유스케이스, 어댑터, 인프라 책임을 변경하지 않는다.
- [x] 의존성 방향은 source fingerprint/build identity contract가 UI runtime 안쪽으로 들어가지 않게 유지한다.
- [x] 외부 시스템 접근은 Node build script와 test harness 경계에서만 수행한다.
- [x] production runtime이 visual evidence, packaged smoke parser, Penpot API를 import하지 않는지 확인한다.
- [x] 전역 상태, 숨겨진 I/O, 암묵적 설정 접근을 추가하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정 파일 의존을 추가하지 않는다.
- [x] 환경 값은 새로 추가하지 않는다.
- [x] 최초 수신 이후 환경 값을 전역 상수처럼 사용하지 않는다.
- [x] 빌드 script 입력은 명시적 repository root 인자로 전달되는 구조를 유지한다.
- [x] 프로세스 중간에 환경 설정 값을 삽입하거나 변경하지 않는다.
- [x] 런타임 중간 재설정, 동적 환경 변경, 숨겨진 설정 조회를 금지한다.

## 7. Logging Requirements

### Product Log

- [x] Product Log는 추가하지 않는다.
- [x] 빌드 검증 결과를 production log로 남기지 않는다.
- [x] 민감 정보와 과도한 내부 상태를 기록하지 않는다.

### Field Debug Log

- [x] Field Debug Log는 필요하지 않다.
- [x] 현장 확인용 로그 활성화 조건을 추가하지 않는다.
- [x] 민감 정보 마스킹 기준을 변경하지 않는다.
- [x] 보존 범위와 사용 범위를 변경하지 않는다.

### Development Log

- [x] Development Log는 build/test command output으로 한정한다.
- [x] 프로덕션 기본 동작에 포함되지 않도록 한다.
- [x] 테스트 완료 후 별도 runtime 로그를 남기지 않는다.

## 8. State Machine Requirements

- [x] 새 상태머신은 필요하지 않다.
- [x] evidence state는 기존 plan의 `Pending -> Capturing -> Comparing -> Accepted | Rejected` 정책을 변경하지 않는다.
- [x] 복잡한 내부 흐름을 암묵적 플래그 조합으로 추가하지 않는다.
- [x] 필요한 경우 실패 상태는 test failure와 contract error code로 표현한다.
- [x] 상태 전이를 테스트 가능하게 만든다.

## 9. TDD Plan

- [x] 기존 build identity와 packaged smoke contract tests를 먼저 실행한다.
- [x] 테스트 대상 유스케이스는 build identity 생성과 packaged evidence receipt 생성이다.
- [x] 정상 케이스 테스트가 현재 산출물 기준으로 통과하는지 확인한다.
- [x] 실패 케이스 테스트가 malformed stdout, p95 budget 초과, profile mismatch를 거부하는지 확인한다.
- [x] 경계값 테스트가 artifact count와 fingerprint format을 검증하는지 확인한다.
- [x] 외부 의존성은 test fixture와 hash function으로 대체한다.
- [x] 설정 값 전달 방식 테스트는 새 설정을 추가하지 않는 것으로 검증한다.
- [x] 로그 정책 검증은 receipt가 stdout/profile path를 보존하지 않는 테스트로 확인한다.
- [x] 상태 전이 구현은 추가하지 않는다.
- [x] 테스트를 통과하는 최소 수정만 작성한다.
- [x] 테스트 통과 후 구조를 정리한다.

## 10. Implementation Checklist

- [x] `.tasks/task037.md`를 생성한다.
- [x] desktop asset build script를 실행한다.
- [x] build identity 관련 tests를 실행한다.
- [x] packaged smoke evidence 관련 tests를 실행한다.
- [x] 실패가 있으면 원인을 확인한다.
- [x] 필요한 경우 최소 수정한다.
- [x] 계층 간 의존성을 확인한다.
- [x] 외부 의존성이 경계 계층에만 있는지 확인한다.
- [x] 설정 값 전달 방식이 명시적인지 확인한다.
- [x] 모든 관련 테스트를 실행한다.

## 11. Validation Checklist

- [x] 기능 요구사항이 충족되었다.
- [x] 테스트가 모두 통과한다.
- [x] 실패 테스트 또는 기존 regression test가 먼저 실행되었다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.
- [x] 유스케이스가 명시적 입력과 출력을 가진다.
- [x] 외부 환경 값이 런타임 중간에 재조회되지 않는다.
- [x] 외부 환경 값이 전역 상수처럼 사용되지 않는다.
- [x] 로그가 Product Log, Field Debug Log, Development Log 기준에 맞게 분리되었다.
- [x] 개발용 로그가 프로덕션 기본 동작에 포함되지 않는다.
- [x] 복잡한 흐름이 플래그 조합이 아니라 contract error code로 표현되었다.
- [x] 검증 작업과 기능 변경이 가능한 한 분리되었다.

## 12. Completion Report

태스크 완료 후 다음 내용을 기록한다.

- [x] 수행한 변경 사항: desktop asset build를 실행하고 packaged evidence 관련 계약 테스트를 현재 source 기준으로 검증했다.
- [x] 생성하거나 수정한 파일: `.tasks/task037.md`, `apps/desktop/dist/index.html`, `apps/desktop/dist/styles.css`, `apps/desktop/dist/app.bundle.js`.
- [x] 실행한 테스트 명령과 결과: `node scripts/build_desktop_assets.mjs` 통과.
- [x] 실행한 테스트 명령과 결과: `node --test --experimental-strip-types apps/desktop/tests/desktop_build_identity_contract_tests.ts apps/desktop/tests/app_artifact_fingerprint_contract_tests.ts apps/desktop/tests/source_fingerprint_contract_tests.ts apps/desktop/tests/packaged_smoke_evidence_contract_tests.ts apps/desktop/tests/packaged_release_evidence_harness_tests.ts` 통과, 16 pass.
- [x] 검증한 항목: asset build, artifact fingerprint, source fingerprint, build identity, packaged smoke parser, packaged release evidence receipt.
- [x] 남은 위험 요소: 실제 macOS `.app` bundle 생성과 Tauri window smoke, Penpot screenshot comparison은 아직 별도 태스크로 남아 있다.
- [x] 후속 태스크에서 이어받아야 할 내용: Tauri package build 또는 desktop app launch smoke를 현재 산출물 기준으로 검증한다.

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
