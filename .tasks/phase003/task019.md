# Task 019. 문서 Restore 비동기 응답 격리

## 1. Task Purpose
- [x] 늦게 도착한 restore preview/apply 응답이 현재 문서 inspector와 authoring 상태를 덮지 않게 한다.
- [x] `DOC-025`~`DOC-034`의 inspector query lifecycle과 stale generation 격리를 구현한다.
- [x] 완료 후 concurrent document open과 restore가 latest-document-wins 계약을 지켜야 한다.

## 2. Current Context
- [x] history와 diff 요청은 authoring/document generation을 검사한다.
- [x] restore preview/apply에는 같은 guard가 없으며 controller `open`도 concurrent 응답을 그대로 적용한다.
- [x] 문서 전환과 restore 응답이 교차하면 이전 문서가 현재 editor를 덮을 수 있다.

## 3. Scope
### Included
- [x] authoring controller의 concurrent open latest-request-wins 계약을 추가한다.
- [x] restore preview와 apply에 authoring/restore generation 및 document identity guard를 적용한다.
- [x] stale 성공과 실패 응답이 현재 상태를 변경하지 않는 테스트를 추가한다.
### Excluded
- [x] restore domain/version append 규칙은 변경하지 않는다.
- [x] history/diff UI 표현과 첨부 import는 변경하지 않는다.
- [x] route 구조 리팩터링은 후속 태스크로 넘긴다.

## 4. Functional Units
### Functional Unit 1
- [x] 두 문서 open이 교차 완료되어도 마지막 요청 문서만 controller current가 된다.
- [x] 오래된 open 결과는 현재 snapshot을 반환하고 내부 editor를 변경하지 않는다.
### Functional Unit 2
- [x] restore preview/apply context는 authoring generation, restore generation, document identity를 가진다.
- [x] context가 현재 선택과 다르면 후속 readback과 UI mutation을 중단한다.

## 5. Architecture Notes
- [x] 변경 계층은 desktop application controller와 React adapter orchestration이다.
- [x] 도메인, usecase, repository와 version store는 변경하지 않는다.
- [x] generation은 UI boolean 조합이 아니라 단조 증가 operation identity로 관리한다.
- [x] 외부 I/O는 기존 desktop client boundary에 유지한다.

## 6. Configuration Rules
- [x] 새 설정이나 환경 값은 추가하지 않는다.

## 7. Logging Requirements
- [x] stale 응답 폐기는 사용자 영향 상태 변화가 아니므로 Product Log를 추가하지 않는다.
- [x] 문서 본문, 제목, version identity를 로그에 기록하지 않는다.

## 8. State Machine Requirements
- [x] 기존 restore 상태머신을 유지하고 generation guard를 전이 적용 조건으로 사용한다.
- [x] stale 응답은 전이 없음으로 처리한다.

## 9. TDD Plan
- [x] concurrent open의 역순 완료 실패 테스트를 먼저 추가하고 실패를 확인했다.
- [x] restore source contract가 preview/apply guard를 요구하도록 추가하고 실패를 확인했다.
- [x] 최소 구현 후 focused와 desktop 전체 테스트를 실행했다.

## 10. Implementation Checklist
- [x] 실패 테스트를 확인한다.
- [x] controller open generation을 구현한다.
- [x] restore operation generation/context guard를 구현한다.
- [x] 관련 테스트와 전체 회귀를 실행한다.

## 11. Validation Checklist
- [x] latest open만 controller를 변경한다.
- [x] stale restore preview 성공/실패를 현재 inspector에 적용하지 않는다.
- [x] stale restore apply가 이전 문서를 다시 열거나 현재 UI를 덮지 않는다.
- [x] 설정, 로그, domain dependency 변경이 없다.

## 12. Completion Report
- [x] `desktop_document_authoring_controller.ts`에 latest-open generation guard를 추가했다.
- [x] `document_restore_request_context.ts`를 추가해 authoring/restore/document identity 비교를 순수 함수로 분리했다.
- [x] `desktop_entry.ts`의 restore preview 성공·실패와 apply 각 readback 경계에 같은 context guard를 적용했다.
- [x] focused 12/12, desktop asset build와 desktop 전체 475/475가 통과했다.
- [x] 변경 파일 `git diff --check`가 통과했다.
- [x] stale command가 이미 durable commit을 완료한 경우 UI는 폐기하고 기존 projection/recovery 경로가 저장 수렴을 담당한다.

## 13. Next Task Decision Hook
- [x] Phase 3 기존 증거와 남은 Graph 진입 조건을 대조한다.

## 14. Stop Conditions
- [ ] `.tasks/plan.md` 최종 목표에 도달했다.
