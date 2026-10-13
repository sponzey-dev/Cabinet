# Task 033. 공통 UI 노출 감사에 Markdown 파일명과 Git 용어 금지 추가

## 1. Task Purpose

- [x] 이 태스크의 목적은 사용자 화면과 accessible name에 `.md` 파일명, snapshot path, Git 용어가 노출되는 회귀를 공통 audit에서 잡는 것이다.
- [x] 이 태스크는 `.tasks/plan.md`의 Design Acceptance Matrix, Phase 10 `Shared Interaction States`, Phase 11 `Visual Fidelity Gate`의 internal exposure audit 목표에 기여한다.
- [x] 완료 후 route별 render gate는 개별 화면 테스트에 의존하지 않고 공통 audit으로 파일명/내부 구현 용어 노출을 차단한다.

## 2. Current Context

- [x] `ui_exposure_audit.ts`는 내부 identity, error code, 절대 경로, 일부 영어 문구를 검사한다.
- [x] 현재 audit는 `notes/source.md` 같은 relative Markdown 파일명이나 Git/snapshot 용어를 명시적으로 잡지 않는다.
- [x] PROJECT/AGENTS/plan 기준으로 일반 UI에는 `.md` 파일명, snapshot path, Git commit/branch/repository 용어가 노출되면 안 된다.

## 3. Scope

### Included

- [x] `UiExposureIssueCode`에 Markdown file name, snapshot term, Git term issue code를 추가한다.
- [x] visible text와 accessible name에 `.md`, snapshot path, Git 용어가 있으면 audit가 실패하는 테스트를 추가한다.
- [x] data attribute에 담긴 callback-only identity는 계속 무시한다.

### Excluded

- [x] 사용자 문서 본문 내용 자체를 sanitize하는 기능은 추가하지 않는다.
- [x] route별 UI layout은 변경하지 않는다.
- [x] 외부 파일시스템 접근이나 screenshot OCR은 추가하지 않는다.

## 4. Functional Units

### Functional Unit 1

- [x] 구현할 기능: Markdown file name 노출 audit rule.
- [x] 입력: rendered markup.
- [x] 출력: `MARKDOWN_FILENAME_EXPOSED` issue.
- [x] 성공 조건: `notes/source.md`, `README.md`가 visible text 또는 accessible name에 있으면 실패한다.
- [x] 실패 조건: `.md` 파일명이 route render gate를 통과한다.

### Functional Unit 2

- [x] 구현할 기능: Git/snapshot 구현 용어 노출 audit rule.
- [x] 입력: rendered markup.
- [x] 출력: `SNAPSHOT_TERM_EXPOSED`, `GIT_TERM_EXPOSED`.
- [x] 성공 조건: `snapshot path`, `Git commit`, `branch`, `repository`가 visible/accessibility surface에 있으면 실패한다.
- [x] 실패 조건: 내부 versioning 구현 용어가 사용자 UI에 그대로 보인다.

## 5. Architecture Notes

- [x] 변경 계층은 test/evidence support layer에 한정한다.
- [x] production route component와 domain/usecase는 변경하지 않는다.
- [x] audit는 markup string을 입력으로 받는 pure function으로 유지한다.
- [x] 외부 I/O 접근은 없다.

## 6. Configuration Rules

- [x] 새 환경 값과 설정 파일을 추가하지 않는다.
- [x] forbidden patterns는 runtime config가 아니라 audit contract로 고정한다.
- [x] 앱 실행 중 audit 설정을 읽지 않는다.

## 7. Logging Requirements

### Product Log

- [x] Product Log는 추가하지 않는다.

### Field Debug Log

- [x] Field Debug Log는 추가하지 않는다.

### Development Log

- [x] Development Log는 추가하지 않는다.

## 8. State Machine Requirements

- [x] 새 상태머신은 필요하지 않다.
- [x] evidence gate state machine에는 영향을 주지 않는다.

## 9. TDD Plan

- [x] `.md` 파일명, snapshot, Git 용어가 감지되지 않는 실패 테스트를 먼저 작성한다.
- [x] data attribute identity를 계속 무시하는 기존 테스트를 유지한다.
- [x] 테스트를 통과하는 최소 audit rule을 추가한다.

## 10. Implementation Checklist

- [x] 테스트 파일을 먼저 수정한다.
- [x] 실패하는 테스트를 확인한다.
- [x] `ui_exposure_audit.ts` rule과 issue code를 추가한다.
- [x] seven-route exposure gate를 함께 실행한다.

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
- [x] test/evidence support 변경으로 범위를 제한했다.

## 12. Completion Report

- [x] 수행한 변경 사항: 공통 UI 노출 audit에 Markdown filename, snapshot term, Git term 금지 규칙을 추가했다.
- [x] 생성하거나 수정한 파일: `.tasks/task033.md`, `apps/desktop/tests/ui_exposure_audit_tests.ts`, `apps/desktop/src/ui_exposure_audit.ts`.
- [x] 실행한 테스트 명령과 결과: `node --test --experimental-strip-types apps/desktop/tests/ui_exposure_audit_tests.ts apps/desktop/tests/seven_route_exposure_gate_tests.ts` 통과.
- [x] 검증한 항목: `.md` filename, snapshot/Git 용어 감지, data attribute identity 무시 유지, seven-route exposure gate 통과.
- [x] 남은 위험 요소: 실제 screenshot OCR 기반 감사는 final visual gate에서 별도 검증해야 한다.
- [x] 후속 태스크에서 이어받아야 할 내용: accessibility/responsive evidence와 final packaged visual gate가 남아 있다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 아직 도달하지 않았다.
- [x] 남은 목표는 shared accessibility/responsive behavior, final visual fidelity gate, packaged app verification이다.
- [x] 다음 우선순위는 접근성 evidence route coverage를 현재 primary routes와 맞추는 것이다.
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
