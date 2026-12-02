# Task 041. Packaged GUI Restart Durable Readback Verification

## 1. Task Purpose

- [x] 이 태스크의 목적은 initial packaged GUI smoke가 생성한 실제 profile을 재시작 후 다시 열었을 때 문서, 첨부, 캔버스, 그래프 projection이 durable readback되는지 확인하는 것이다.
- [x] 이 태스크는 `.tasks/plan.md` Phase 11의 packaged app verification과 durable state verification 목표에 기여한다.
- [x] 완료 후 release binary가 같은 profile root에서 restart smoke를 통과했다.

## 2. Current Context

- [x] `task040`에서 clean profile `/tmp/sponzey-cabinet-packaged-ui-smoke.eWd5CK`에 대해 `phase015_packaged_ui_smoke_initial=passed`를 확인했다.
- [x] initial smoke는 문서 version workflow, 문서 첨부, asset import, Canvas text edit, graph local/global edge, keyboard workflow를 검증했다.
- [x] initial smoke output에서 `attachment_restart_readback_verified=false`는 restart smoke에서 다룰 후속 범위로 남았다.
- [x] 현재 release binary는 최신 desktop assets를 포함해 다시 빌드된 상태다.

## 3. Scope

### Included

- [x] `task040`의 profile root를 그대로 재사용한다.
- [x] `target/release/cabinet-desktop-shell --packaged-ui-smoke-restart <profile-root>`를 실행한다.
- [x] restart stdout marker, exit code, durable readback marker, p95 budget을 확인한다.

### Excluded

- [x] 새 clean profile initial workflow를 다시 생성하지 않는다.
- [x] 별도 Penpot pixel baseline comparison은 이 태스크에서 다루지 않는다.
- [x] persistence schema 변경은 restart failure가 명확히 schema 문제일 때만 최소 수정한다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: 기존 packaged smoke profile을 재사용한다.
- [x] 입력: `/tmp/sponzey-cabinet-packaged-ui-smoke.eWd5CK`.
- [x] 출력: restart smoke command argument.
- [x] 성공 조건: initial smoke profile이 존재하고 문서/첨부/캔버스 파일이 남아 있다.
- [x] 실패 조건: profile이 삭제되었거나 initial smoke artifact가 존재하지 않는다.

### Functional Unit 2

- [x] 구현할 기능: packaged GUI restart workflow smoke를 실행한다.
- [x] 입력: release binary, existing profile root.
- [x] 출력: structured stdout과 process exit code.
- [x] 성공 조건: restart smoke가 pass marker와 `error_count=0`을 출력한다.
- [x] 실패 조건: 문서 current readback, 첨부 association readback, canvas text readback, graph projection readback 중 하나가 실패한다.

### Functional Unit 3

- [x] 구현할 기능: restart failure가 발생하면 boundary별 stable error code로 원인을 분류한다.
- [x] 입력: restart stdout/stderr, profile artifact inventory.
- [x] 출력: 최소 patch 또는 completion report.
- [x] 성공 조건: raw path, internal id, document body 없이 실패 stage와 error code가 남는다.
- [x] 실패 조건: 재시작 실패를 UI spinner 또는 임시 delay로 숨긴다.

## 5. Architecture Notes

- [x] 변경되는 계층은 실패가 발생한 boundary로 제한했다.
- [x] 도메인, 유스케이스, 어댑터, 인프라 책임을 구분했다.
- [x] 의존성 방향이 안쪽으로 향하는지 확인했다.
- [x] 외부 시스템 접근은 restart smoke profile filesystem과 Tauri boundary에만 위치한다.
- [x] restart smoke는 command argument로만 활성화하고 production 기본 app에는 노출하지 않는다.
- [x] 전역 상태, 숨겨진 I/O, 암묵적 설정 접근을 추가하지 않았다.

## 6. Configuration Rules

- [x] 외부 설정 파일 의존을 추가하지 않았다.
- [x] 환경 값은 새로 추가하지 않았다.
- [x] 최초 수신 이후 환경 값을 전역 상수처럼 사용하지 않았다.
- [x] profile root는 command argument로 명시 전달했다.
- [x] 프로세스 중간에 환경 설정 값을 삽입하거나 변경하지 않았다.
- [x] 런타임 중간 재설정, 동적 환경 변경, 숨겨진 설정 조회를 추가하지 않았다.

## 7. Logging Requirements

### Product Log

- [x] Product Log는 추가하지 않았다.
- [x] restart smoke stdout을 production log로 연결하지 않았다.
- [x] 민감 정보와 과도한 내부 상태를 기록하지 않았다.

### Field Debug Log

- [x] Field Debug Log는 필요하지 않다.
- [x] 활성화 조건을 추가하지 않았다.
- [x] 민감 정보 마스킹 기준을 변경하지 않았다.
- [x] 보존 범위와 사용 범위를 변경하지 않았다.

### Development Log

- [x] Development Log는 smoke command output과 task completion report로 한정했다.
- [x] 프로덕션 기본 동작에 포함되지 않도록 했다.
- [x] 테스트 완료 후 runtime 로그를 추가하지 않았다.

## 8. State Machine Requirements

- [x] packaged restart smoke는 기존 restart workflow state를 사용한다.
- [x] 복잡한 내부 흐름을 암묵적 플래그 조합으로 추가하지 않았다.
- [x] 상태 목록은 `Booting -> RestartProfileLoaded -> SurfaceReadbackVerified -> Passed | Failed` 계열로 검증했다.
- [x] 실패 상태와 종료 상태는 smoke report validation error code로 표현했다.
- [x] 상태 전이를 테스트 가능하게 유지했다.

## 9. TDD Plan

- [x] 기존 restart smoke contract tests가 통과한 상태에서 실행했다.
- [x] 테스트 대상은 actual packaged restart GUI workflow다.
- [x] 정상 케이스는 stdout marker와 exit code 0으로 검증했다.
- [x] 실패 케이스는 stable error code와 failure stage로 기록했다.
- [x] 경계값은 durable readback marker와 restart-specific marker로 검증했다.
- [x] 외부 의존성은 `task040` profile root로 격리했다.
- [x] 설정 값 전달 방식은 profile root argument로 검증했다.
- [x] 로그 정책 검증은 stdout marker가 raw document body나 internal document file name을 포함하지 않는 것으로 확인했다.
- [x] 상태 전이는 existing restart smoke tests로 선행 검증했다.
- [x] 실패 시 테스트를 통과하는 최소 수정만 작성했다.
- [x] 테스트 통과 후 구조를 정리했다.

## 10. Implementation Checklist

- [x] `.tasks/task041.md`를 생성했다.
- [x] `task040` profile root가 존재하는지 확인했다.
- [x] packaged GUI restart smoke command를 실행했다.
- [x] process exit code와 structured stdout marker를 확인했다.
- [x] 실패가 있으면 원인을 확인했다.
- [x] 필요한 경우 최소 수정했다.
- [x] 계층 간 의존성을 확인했다.
- [x] 외부 의존성이 경계 계층에만 있는지 확인했다.
- [x] 설정 값 전달 방식이 명시적인지 확인했다.
- [x] 관련 검증 명령을 실행했다.

## 11. Validation Checklist

- [x] 기능 요구사항이 충족되었다.
- [x] packaged GUI restart smoke가 통과한다.
- [x] initial smoke가 통과한 profile을 재사용했다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.
- [x] 유스케이스가 명시적 입력과 출력을 가진다.
- [x] 외부 환경 값이 런타임 중간에 재조회되지 않는다.
- [x] 외부 환경 값이 전역 상수처럼 사용되지 않는다.
- [x] 로그가 Product Log, Field Debug Log, Development Log 기준에 맞게 분리되었다.
- [x] 개발용 로그가 프로덕션 기본 동작에 포함되지 않는다.
- [x] 복잡한 흐름이 명시적 smoke state로 표현되었다.
- [x] 검증 작업과 기능 변경이 가능한 한 분리되었다.

## 12. Completion Report

- [x] 수행한 변경 사항을 요약한다.
  - `task040`에서 생성한 profile을 유지한 채 packaged GUI restart smoke를 실행했다.
  - 재시작 이후 첨부 readback과 Canvas text readback이 모두 통과했다.
- [x] 생성하거나 수정한 파일을 기록한다.
  - 생성/수정: `.tasks/task041.md`
- [x] 실행한 테스트 명령과 결과를 기록한다.
  - `test -d /tmp/sponzey-cabinet-packaged-ui-smoke.eWd5CK && target/release/cabinet-desktop-shell --packaged-ui-smoke-restart /tmp/sponzey-cabinet-packaged-ui-smoke.eWd5CK`: pass
- [x] 검증한 항목을 기록한다.
  - `phase015_packaged_ui_smoke_restart=passed`
  - `attachment_restart_readback_verified=true`
  - `canvas_text_restart_readback_verified=true`
  - `error_count=0`
- [x] 남은 위험 요소를 기록한다.
  - 별도 final release evidence harness와 source fingerprint 기반 completion check는 아직 별도 태스크에서 확인해야 한다.
- [x] 후속 태스크에서 이어받아야 할 내용을 기록한다.
  - Phase 11의 final evidence catalog, source fingerprint, release evidence receipt 검증을 실행한다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 도달했는지 확인한다.
- [x] 도달했다면 추가 태스크를 생성하지 않는다.
- [x] 도달하지 못했다면 남은 목표를 정리한다.
- [x] 남은 목표 중 가장 우선순위가 높은 작업을 선택한다.
- [x] 다음 태스크가 기능 2~3개 단위를 넘지 않도록 범위를 제한한다.
- [x] 다음 태스크가 테스트와 검증을 포함하도록 정의한다.
- [x] 다음 태스크가 `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 태스크 파일명을 결정한다.
- [x] 다음 태스크를 `task042.md`로 생성한다.

## 14. Stop Conditions

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
