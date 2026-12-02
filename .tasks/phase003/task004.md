# Task 004. 조건부 UI 액션과 현재 Source Evidence 기준선

## 1. Task Purpose

- [x] template 이외의 ternary/variable action branch를 분류하고 현재 source에 결속된 evidence 기준선을 만든다.
- [x] `.tasks/plan.md` Phase 0의 action coverage, interaction evidence와 source/app fingerprint 목표에 기여한다.
- [x] 완료 후 조건부 branch 누락, 존재하지 않는 evidence 파일과 stale fingerprint를 자동 검출해야 한다.

## 2. Current Context

- [x] task001~003에서 literal/template 액션, shell callback과 fail-closed benchmark를 완료했다.
- [x] `data-action`에는 ternary, fallback 변수와 helper parameter로 결정되는 branch가 남아 있다.
- [x] manifest의 interaction test 경로는 문자열로만 존재하며 실제 파일과 현재 fingerprint 결속 검증이 없다.
- [x] `.tasks`는 Git에서 제외되므로 evidence contract는 코드 테스트에서 재현 가능해야 한다.

## 3. Scope

### Included

- [x] conditional/variable action occurrence와 허용 action ID branch를 명시적으로 연결한다.
- [x] connected manifest의 interaction test 파일이 실제로 존재하는지 검증한다.
- [x] 정렬된 source entry와 hash port로 결정적 source fingerprint를 생성·검증한다.

### Excluded

- [x] packaged 앱 screenshot과 실제 click automation은 후속 태스크다.
- [x] native command/durable readback을 변경하지 않는다.
- [x] UI와 제품 로그를 변경하지 않는다.

## 4. Functional Units

### Functional Unit 1

- [x] source conditional occurrence, branch declaration과 통합 catalog를 입력받는다.
- [x] 모든 occurrence와 declaration이 1:1이고 모든 branch ID가 분류되면 성공한다.
- [x] 누락, stale, 빈 branch와 미분류 branch는 안정적 issue로 실패한다.
- [x] expression을 평가하거나 callback payload를 노출하지 않는다.

### Functional Unit 2

- [x] connected contract의 interactionTest를 repository-relative 경로로 검증한다.
- [x] 파일이 존재하고 test 경계 아래에 있으면 성공한다.
- [x] 절대 경로, traversal, missing path는 실패한다.
- [x] hidden out-of-scope contract는 실행 evidence를 완료로 요구하지 않는다.

### Functional Unit 3

- [x] source entries를 경로순으로 정렬하고 path/content framing 뒤 hash port에 전달한다.
- [x] 같은 entries는 입력 순서와 무관하게 같은 fingerprint를 만든다.
- [x] path 또는 content 변경은 다른 fingerprint를 만든다.
- [x] 빈 entries, 중복 path와 빈 hash는 실패한다.

## 5. Architecture Notes

- [x] presentation/release test contract만 변경한다.
- [x] Domain/Usecase/Infrastructure는 변경하지 않는다.
- [x] filesystem과 crypto는 테스트 adapter에 두고 검증 함수는 명시적 입력/port를 사용한다.
- [x] 제품 외부 I/O는 추가하지 않는다.
- [x] branch/evidence/fingerprint DTO를 immutable하게 유지한다.
- [x] 전역 상태와 환경 조회를 추가하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정 파일을 추가하지 않는다.
- [x] 환경 값을 읽지 않는다.
- [x] repository root는 테스트 adapter가 명시적으로 전달한다.
- [x] runtime 중간 설정 변경이 없다.
- [x] fingerprint 대상 목록은 테스트 입력이다.
- [x] 전역 config를 사용하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] Product Log를 추가하지 않는다.
- [x] source path나 content를 제품 로그에 기록하지 않는다.
- [x] 사용자 데이터가 없다.

### Field Debug Log

- [x] Field Debug Log가 필요하지 않다.
- [x] 활성화와 보존 설정이 없다.
- [x] 마스킹 대상이 없다.
- [x] 제품 동작과 분리한다.

### Development Log

- [x] issue code, relative source와 fingerprint만 테스트 assertion에서 사용한다.
- [x] source content는 출력하지 않는다.
- [x] production 기본 경로에 포함하지 않는다.

## 8. State Machine Requirements

- [x] 정적 검증이므로 상태머신이 필요하지 않다.
- [x] flag 조합을 추가하지 않는다.
- [x] 결과는 Passed 또는 issue 목록이다.
- [x] 외부 event가 없다.
- [x] hash port 호출은 fingerprint 함수가 한 번 수행한다.
- [x] 실패는 side effect 없이 종료한다.
- [x] 동일 입력에 결정적이다.

## 9. TDD Plan

- [x] missing/stale branch, missing evidence와 fingerprint invalid 입력 테스트를 먼저 작성한다.
- [x] 순수 branch/evidence/fingerprint contract를 테스트한다.
- [x] 현재 source branch와 evidence 파일 성공을 테스트한다.
- [x] traversal/missing file, duplicate path와 content change를 테스트한다.
- [x] 빈 branch/entry/hash 경계를 테스트한다.
- [x] filesystem/crypto는 test double 또는 adapter로 대체한다.
- [x] 설정 입력이 없다.
- [x] 로그 변경이 없다.
- [x] 상태 전이가 없다.
- [x] 최소 구현을 작성한다.
- [x] 중복된 audit 규칙을 정리한다.

## 10. Implementation Checklist

- [x] 테스트를 먼저 작성한다.
- [x] RED를 확인한다.
- [x] 최소 구현을 작성한다.
- [x] test/release 경계를 확인한다.
- [x] filesystem/crypto가 adapter에만 있는지 확인한다.
- [x] 설정 접근이 없는지 확인한다.
- [x] 제품 로그가 없는지 확인한다.
- [x] 상태머신이 불필요함을 기록했다.
- [x] 구조를 정리한다.
- [x] focused와 전체 테스트를 실행한다.

## 11. Validation Checklist

- [x] 세 기능이 완료되었다.
- [x] 테스트가 통과한다.
- [x] RED 기록이 있다.
- [x] Domain/Usecase는 변경되지 않는다.
- [x] 입력/출력과 hash port가 명시적이다.
- [x] 환경 값을 재조회하지 않는다.
- [x] 전역 설정이 없다.
- [x] 로그 정책을 위반하지 않는다.
- [x] production Development Log가 없다.
- [x] flag 상태가 없다.
- [x] 이전 기능과 변경 목적이 분리됐다.

## 12. Completion Report

- [x] conditional branch audit, evidence path 존재 검사와 deterministic fingerprint contract를 구현했다.
- [x] `current_conditional_ui_action_families.ts`, `source_fingerprint_contract.ts`, `current_source_evidence_tests.ts`, `ui_action_inventory.ts`, `core_ui_action_manifest.ts`를 생성 또는 수정했다.
- [x] RED는 family 모듈 부재 뒤 missing evidence path로 두 차례 실패했다. GREEN은 focused 20/20, desktop TypeScript 425/425 통과다.
- [x] 6개 conditional/variable occurrence, connected interaction path와 82개 presentation source를 검증했다. fingerprint는 `71590481e940fcbc7f48e7ab8973fa6b4666f11bb1bbef6e289755838aa6f008`이다.
- [x] 실제 packaged click/readback, screenshot, focus와 viewport 증거는 아직 현재 fingerprint에 결속되지 않았다.
- [x] 다음 우선순위는 현재 packaged macOS smoke의 실행 진입점과 fail-closed evidence 결속이다.

## 13. Next Task Decision Hook

- [x] 최종 목표는 아직 달성되지 않았다.
- [ ] 도달 시 중지한다.
- [x] packaged action/readback, screenshot/viewport와 이후 메뉴 기능 단계가 남았다.
- [x] packaged macOS smoke evidence 결속을 다음 작업으로 고른다.
- [x] current fingerprint, terminal smoke result, action/readback count의 세 기능으로 제한한다.
- [x] contract test와 실제 package 실행을 포함한다.
- [x] `AGENTS.md`와 충돌하지 않는다.
- [x] 다음 번호는 `task005.md`다.
- [ ] 필요하면 태스크를 생성한다.
- [ ] 즉시 실행한다.

## 14. Stop Conditions

- [ ] 계획 목표에 도달했다.
- [ ] 요구가 불명확하다.
- [ ] 외부 권한이 없다.
- [ ] `AGENTS.md` 충돌이 있다.
- [ ] 검증 환경이 없다.
- [ ] 구조 재설계가 필요하다.
- [ ] 사용자 결정이 필요하다.
