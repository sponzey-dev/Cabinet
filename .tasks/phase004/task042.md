# Task 042. Final Evidence Contract and Source Fingerprint Verification

## 1. Task Purpose

- [x] 이 태스크의 목적은 Phase 11 완료 주장이 현재 source fingerprint, packaged smoke evidence, visual/accessibility evidence contract와 일치하는지 검증하는 것이다.
- [x] 이 태스크는 `.tasks/plan.md` Phase 11의 `현재 source fingerprint와 packaged app에서 증명` Done Criteria에 직접 기여한다.
- [x] 완료 후 final evidence 관련 contract tests가 통과했다.

## 2. Current Context

- [x] `task040`에서 clean profile initial packaged GUI smoke가 통과했다.
- [x] `task041`에서 같은 profile restart packaged GUI smoke가 통과했다.
- [x] initial smoke는 visual route/artifact/accessibility count와 internal exposure count를 stdout으로 검증했다.
- [x] final evidence contract, source fingerprint contract, release evidence receipt contract를 별도 테스트로 확인했다.

## 3. Scope

### Included

- [x] final/current/packaged release evidence harness tests를 실행한다.
- [x] source fingerprint, app artifact fingerprint, packaged smoke evidence contract tests를 실행한다.
- [x] accessibility/visual evidence collector and contract tests를 실행한다.

### Excluded

- [x] 새 UI 기능 구현은 이 태스크에서 다루지 않는다.
- [x] Penpot MCP에서 새 screenshot을 생성하지 않는다.
- [x] Git commit 또는 push는 이 태스크에서 수행하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: release evidence contract test bundle을 실행한다.
- [x] 입력: 현재 source tree, desktop test suite.
- [x] 출력: node test pass/fail.
- [x] 성공 조건: final/current/packaged evidence harness와 receipt tests가 통과한다.
- [x] 실패 조건: evidence catalog가 현재 구현 또는 packaged smoke marker와 불일치한다.

### Functional Unit 2

- [x] 구현할 기능: source/artifact fingerprint와 packaged smoke evidence contract를 검증한다.
- [x] 입력: current source files, dist/package artifact metadata.
- [x] 출력: fingerprint/evidence test result.
- [x] 성공 조건: 현재 source fingerprint가 build artifact와 evidence receipt에 연결된다.
- [x] 실패 조건: stale artifact, 누락된 source marker, non-deterministic evidence mapping이 발견된다.

### Functional Unit 3

- [x] 구현할 기능: visual/accessibility evidence contract를 검증한다.
- [x] 입력: collector/model tests.
- [x] 출력: visual/accessibility test result.
- [x] 성공 조건: internal exposure, focus, named controls, visual artifact contract가 통과한다.
- [x] 실패 조건: user-facing internal id/path/Git/`.md` 노출 또는 접근성 evidence 누락이 발견된다.

## 5. Architecture Notes

- [x] 변경되는 계층은 evidence/test layer로 제한했다.
- [x] production runtime에 Penpot 또는 visual comparison dependency를 추가하지 않았다.
- [x] 도메인/유스케이스 계층에 UI evidence 타입을 추가하지 않았다.
- [x] external filesystem/package artifact 접근은 test/evidence boundary에서만 수행한다.
- [x] 전역 상태, 숨겨진 I/O, 암묵적 설정 접근을 추가하지 않았다.

## 6. Configuration Rules

- [x] 외부 설정 파일 의존을 추가하지 않았다.
- [x] 환경 값은 새로 추가하지 않았다.
- [x] 테스트 reference와 artifact path는 test input 또는 fixed repo-relative path로 명시한다.
- [x] 프로세스 중간에 환경 설정 값을 삽입하거나 변경하지 않았다.
- [x] 런타임 중간 재설정, 동적 환경 변경, 숨겨진 설정 조회를 추가하지 않았다.

## 7. Logging Requirements

### Product Log

- [x] Product Log는 추가하지 않았다.
- [x] evidence test output을 production log로 연결하지 않았다.
- [x] 민감 정보와 과도한 내부 상태를 기록하지 않았다.

### Field Debug Log

- [x] Field Debug Log는 필요하지 않다.
- [x] 활성화 조건을 추가하지 않았다.
- [x] 민감 정보 마스킹 기준을 변경하지 않았다.

### Development Log

- [x] Development Log는 test runner output과 task completion report로 한정했다.
- [x] 프로덕션 기본 동작에 포함되지 않도록 했다.
- [x] raw document body, absolute profile path, internal IDs를 user-facing evidence text에 포함하지 않았다.

## 8. State Machine Requirements

- [x] evidence state는 `Pending -> Capturing -> Comparing -> Accepted | Rejected` 계약을 따른다.
- [x] 복잡한 내부 흐름을 암묵적 플래그 조합으로 추가하지 않았다.
- [x] 실패 상태와 종료 상태는 stable error code 또는 failing test name으로 표현한다.
- [x] 상태 전이를 테스트 가능하게 유지했다.

## 9. TDD Plan

- [x] 기존 evidence contract tests를 먼저 실행했다.
- [x] 실패 테스트가 있으면 실패 이름과 mismatch를 기록한다.
- [x] 실패가 source/evidence mapping 누락이면 최소 구현을 작성한다.
- [x] 외부 의존성은 local artifact/test fixture로 대체했다.
- [x] 설정 값 전달 방식 테스트를 확인했다.
- [x] 로그 정책 검증 테스트를 확인했다.
- [x] 테스트 통과 후 구조를 정리했다.

## 10. Implementation Checklist

- [x] `.tasks/task042.md`를 생성했다.
- [x] evidence 관련 node test bundle을 실행했다.
- [x] 실패가 있으면 원인을 확인했다.
- [x] 필요한 경우 최소 수정했다.
- [x] 관련 테스트를 다시 실행했다.
- [x] 계층 간 의존성을 확인했다.
- [x] 외부 의존성이 test/evidence boundary에만 있는지 확인했다.
- [x] 설정 값 전달 방식이 명시적인지 확인했다.
- [x] 완료 결과를 기록했다.

## 11. Validation Checklist

- [x] 기능 요구사항이 충족되었다.
- [x] evidence contract tests가 모두 통과한다.
- [x] source fingerprint와 packaged evidence가 현재 source 상태를 가리킨다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.
- [x] 유스케이스가 명시적 입력과 출력을 가진다.
- [x] 외부 환경 값이 런타임 중간에 재조회되지 않는다.
- [x] 외부 환경 값이 전역 상수처럼 사용되지 않는다.
- [x] 로그가 Product Log, Field Debug Log, Development Log 기준에 맞게 분리되었다.
- [x] 개발용 로그가 프로덕션 기본 동작에 포함되지 않는다.
- [x] 복잡한 흐름이 명시적 evidence state로 표현되었다.
- [x] 검증 작업과 기능 변경이 가능한 한 분리되었다.

## 12. Completion Report

- [x] 수행한 변경 사항을 요약한다.
  - final/current/packaged release evidence, source fingerprint, visual/accessibility evidence contract tests를 실행했다.
  - 테스트 결과 51개가 모두 통과했다.
- [x] 생성하거나 수정한 파일을 기록한다.
  - 생성/수정: `.tasks/task042.md`
- [x] 실행한 테스트 명령과 결과를 기록한다.
  - `node --test --experimental-strip-types apps/desktop/tests/final_release_evidence_harness_tests.ts apps/desktop/tests/current_release_evidence_harness_tests.ts apps/desktop/tests/packaged_release_evidence_harness_tests.ts apps/desktop/tests/release_evidence_receipt_tests.ts apps/desktop/tests/release_evidence_metadata_tests.ts apps/desktop/tests/source_fingerprint_contract_tests.ts apps/desktop/tests/app_artifact_fingerprint_contract_tests.ts apps/desktop/tests/packaged_smoke_evidence_contract_tests.ts apps/desktop/tests/accessibility_evidence_contract_tests.ts apps/desktop/tests/accessibility_evidence_collector_tests.ts apps/desktop/tests/packaged_visual_evidence_collector_tests.ts apps/desktop/tests/viewport_visual_evidence_contract_tests.ts apps/desktop/tests/packaged_accessibility_measurement_port_tests.ts`: pass, 51 tests
- [x] 검증한 항목을 기록한다.
  - final harness, current harness, packaged harness
  - release evidence receipt and metadata
  - source and artifact fingerprint contract
  - packaged smoke parser and evidence contract
  - accessibility and visual evidence collectors
  - viewport visual evidence contract
- [x] 남은 위험 요소를 기록한다.
  - route render/interaction regression bundle은 별도 최종 검증으로 실행해야 한다.
- [x] 후속 태스크에서 이어받아야 할 내용을 기록한다.
  - route shell, Home, Document, Search overlay, Graph, Canvas, Attachments, Backup render/interaction tests를 최종 실행한다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 도달했는지 확인한다.
- [x] 도달했다면 추가 태스크를 생성하지 않는다.
- [x] 도달하지 못했다면 남은 목표를 정리한다.
- [x] 남은 목표 중 가장 우선순위가 높은 작업을 선택한다.
- [x] 다음 태스크가 기능 2~3개 단위를 넘지 않도록 범위를 제한한다.
- [x] 다음 태스크가 테스트와 검증을 포함하도록 정의한다.
- [x] 다음 태스크가 `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 태스크 파일명을 결정한다.
- [x] 다음 태스크를 `task043.md`로 생성한다.

## 14. Stop Conditions

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
