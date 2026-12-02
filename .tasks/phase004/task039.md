# Task 039. Packaged Smoke Command and Native Report Contract Verification

## 1. Task Purpose

- [x] 이 태스크의 목적은 생성된 macOS desktop artifact가 GUI 없이도 packaged smoke 기준을 통과하는지 확인하는 것이다.
- [x] 이 태스크는 `.tasks/plan.md` Phase 11의 packaged app smoke를 실제 UI smoke와 non-GUI artifact smoke로 분리해 원인 분석 가능성을 높인다.
- [x] 완료 후 app bundle/dist 존재성과 native packaged UI report validation 계약이 현재 source 기준으로 통과해야 한다.

## 2. Current Context

- [x] `task038`에서 `npm exec -- tauri build`가 통과했고 `target/release/bundle/macos/Sponzey Cabinet.app`이 생성되었다.
- [x] `target/release/cabinet-desktop-shell --packaged-smoke`는 GUI 없이 dist와 bundle 존재 여부를 출력한다.
- [x] Rust packaged UI report contract는 `apps/desktop/src-tauri/tests/packaged_ui_smoke_contract.rs`에 존재한다.
- [x] 실제 Tauri window UI workflow smoke는 후속 태스크로 분리한다.

## 3. Scope

### Included

- [x] `target/release/cabinet-desktop-shell --packaged-smoke`를 실행한다.
- [x] packaged UI report validation contract test를 집중 실행한다.
- [x] 출력에 user-facing 금지 정보가 없는지 확인한다.

### Excluded

- [x] Tauri GUI window를 띄우는 `--packaged-ui-smoke`는 이 태스크에서 다루지 않는다.
- [x] screenshot capture와 Penpot visual comparison은 이 태스크에서 다루지 않는다.
- [x] package build 자체는 `task038`에서 완료했으므로 다시 scope에 포함하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: packaged smoke command가 app bundle, dist, app bundle js, styles css 존재를 보고하는지 확인한다.
- [x] 입력: release binary와 현재 build artifact.
- [x] 출력: stable key-value smoke report.
- [x] 성공 조건: exit code 0, `index_html_exists=true`, `app_bundle_exists=true`, `styles_css_exists=true`, `node_runtime_required=false`.
- [x] 실패 조건: 누락 artifact나 Node runtime 의존이 true로 보고된다.

### Functional Unit 2

- [x] 구현할 기능: native packaged UI smoke report validation 계약을 확인한다.
- [x] 입력: Rust test `packaged_ui_smoke_contract`.
- [x] 출력: stable error code와 validation pass/fail.
- [x] 성공 조건: report validation, failure stage code, restart report validation tests가 통과한다.
- [x] 실패 조건: 민감 정보가 포함된 failure code, 누락 workflow evidence 통과, malformed report 통과가 발생한다.

### Functional Unit 3

- [x] 구현할 기능: smoke output이 사용자에게 혼란을 주는 내부 ID, `.md` 파일명, Git 용어를 user-facing 결과로 노출하지 않는지 확인한다.
- [x] 입력: packaged smoke stdout.
- [x] 출력: exposure audit result.
- [x] 성공 조건: smoke stdout에 문서 내부 ID, 문서 파일명, Git 용어가 없다.
- [x] 실패 조건: user-facing smoke output이 내부 구현 경로를 기능 설명처럼 노출한다.

## 5. Architecture Notes

- [x] 변경되는 계층은 실패가 발생한 경우 desktop shell report presenter 또는 native report validation contract로 제한한다.
- [x] 도메인, 유스케이스, 어댑터, 인프라 책임을 변경하지 않는다.
- [x] 의존성 방향이 안쪽으로 향하는지 확인한다.
- [x] 외부 시스템 접근은 release binary 실행과 filesystem artifact inspection에 한정한다.
- [x] native smoke report는 product runtime 동작이 아니라 release verification boundary로 유지한다.
- [x] 전역 상태, 숨겨진 I/O, 암묵적 설정 접근을 추가하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정 파일 의존을 추가하지 않는다.
- [x] 환경 값은 새로 추가하지 않는다.
- [x] 최초 수신 이후 환경 값을 전역 상수처럼 사용하지 않는다.
- [x] release binary path는 명시적 command로 전달한다.
- [x] 프로세스 중간에 환경 설정 값을 삽입하거나 변경하지 않는다.
- [x] 런타임 중간 재설정, 동적 환경 변경, 숨겨진 설정 조회를 금지한다.

## 7. Logging Requirements

### Product Log

- [x] Product Log는 추가하지 않는다.
- [x] smoke stdout을 production log로 연결하지 않는다.
- [x] 민감 정보와 과도한 내부 상태를 기록하지 않는다.

### Field Debug Log

- [x] Field Debug Log는 필요하지 않다.
- [x] 활성화 조건을 추가하지 않는다.
- [x] 민감 정보 마스킹 기준을 변경하지 않는다.
- [x] 보존 범위와 사용 범위를 변경하지 않는다.

### Development Log

- [x] Development Log는 command output과 task completion report로 한정한다.
- [x] 프로덕션 기본 동작에 포함되지 않도록 한다.
- [x] 테스트 완료 후 runtime 로그를 추가하지 않는다.

## 8. State Machine Requirements

- [x] 새 product state machine은 필요하지 않다.
- [x] native report validation은 기존 packaged smoke report validation state/error code를 사용한다.
- [x] 복잡한 내부 흐름을 암묵적 플래그 조합으로 추가하지 않는다.
- [x] 실패 상태와 종료 상태를 command exit code와 validation error code로 정의한다.
- [x] 상태 전이를 테스트 가능하게 만든다.

## 9. TDD Plan

- [x] 기존 native packaged UI smoke contract test를 먼저 실행한다.
- [x] 테스트 대상은 packaged UI report validation과 stable failure code다.
- [x] 정상 케이스 테스트가 complete report를 통과시키는지 확인한다.
- [x] 실패 케이스 테스트가 missing evidence, p95 budget, restart readback 오류를 거부하는지 확인한다.
- [x] 경계값 테스트가 sample/action/durable count 기준을 검증하는지 확인한다.
- [x] 외부 의존성은 Rust test fixture로 대체한다.
- [x] 설정 값 전달 방식은 새 설정을 추가하지 않는 것으로 검증한다.
- [x] 로그 정책 검증은 smoke output이 제한된 key-value만 포함하는 것으로 확인한다.
- [x] 상태 전이는 기존 validation error code로 확인한다.
- [x] 테스트를 통과하는 최소 수정만 작성한다.
- [x] 테스트 통과 후 구조를 정리한다.

## 10. Implementation Checklist

- [x] `.tasks/task039.md`를 생성한다.
- [x] packaged smoke command를 실행한다.
- [x] packaged UI smoke contract Rust test를 실행한다.
- [x] stdout key-value 결과를 확인한다.
- [x] 실패가 있으면 원인을 확인한다.
- [x] 필요한 경우 최소 수정한다.
- [x] 계층 간 의존성을 확인한다.
- [x] 외부 의존성이 경계 계층에만 있는지 확인한다.
- [x] 설정 값 전달 방식이 명시적인지 확인한다.
- [x] 관련 검증 명령을 실행한다.

## 11. Validation Checklist

- [x] 기능 요구사항이 충족되었다.
- [x] command smoke와 Rust contract test가 통과한다.
- [x] 선행 package build가 통과한 상태에서 실행되었다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.
- [x] 유스케이스가 명시적 입력과 출력을 가진다.
- [x] 외부 환경 값이 런타임 중간에 재조회되지 않는다.
- [x] 외부 환경 값이 전역 상수처럼 사용되지 않는다.
- [x] 로그가 Product Log, Field Debug Log, Development Log 기준에 맞게 분리되었다.
- [x] 개발용 로그가 프로덕션 기본 동작에 포함되지 않는다.
- [x] 복잡한 흐름이 command/report contract로만 표현되었다.
- [x] 검증 작업과 기능 변경이 가능한 한 분리되었다.

## 12. Completion Report

태스크 완료 후 다음 내용을 기록한다.

- [x] 수행한 변경 사항: non-GUI packaged smoke와 native packaged UI report contract를 실행했다.
- [x] 생성하거나 수정한 파일: `.tasks/task039.md`.
- [x] 실행한 테스트 명령과 결과: `target/release/cabinet-desktop-shell --packaged-smoke` 통과.
- [x] 실행한 테스트 명령과 결과: `cargo test -p cabinet-desktop-shell --test packaged_ui_smoke_contract` 통과, 25 passed.
- [x] 검증한 항목: dist/index/app bundle/style 존재, Node runtime 불필요, stable non-sensitive error code, report validation, restart validation.
- [x] 남은 위험 요소: smoke stdout의 `dist_dir`는 개발 검증 artifact path이며 production UI가 아니다. 실제 GUI UI smoke와 visual comparison은 아직 남아 있다.
- [x] 후속 태스크에서 이어받아야 할 내용: `--packaged-ui-smoke` initial/restart/visual 실행 가능성을 검증하고, 자동 실행이 환경 제약으로 막히면 명확한 manual evidence checklist를 만든다.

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
