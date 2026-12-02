# Task 039. 현재 문서 삭제 확인과 화면 상태 동기화

Status: Completed

## 1. Task Purpose

- [x] 현재 문서의 영구 삭제를 명시적으로 확인하고 `delete_document` 경계로 실행한다.
- [x] `.tasks/plan.md`의 문서 완전 삭제와 모든 지식 surface 동기화 목표에 기여한다.
- [x] 성공 후 삭제 문서가 열린 화면, 최근 문서, 문서 트리, Local Graph에 남지 않게 한다.

## 2. Current Context

- [x] Task 038에서 expected-version guard, durable current 삭제, projection fanout과 재시도 경계를 구현했다.
- [x] 현재 UI에는 삭제 명령을 호출하는 확인 흐름과 삭제 후 selection 정리 흐름이 없다.
- [x] macOS 개인용 로컬 데스크톱 범위만 다룬다.

## 3. Scope

### Included

- [x] 삭제 확인/실행/실패/재시도 상태머신과 사용자용 오류 표시
- [x] 저장된 현재 문서를 정확한 identity guard로 컨트롤러에서 닫는 계약
- [x] 삭제 성공 후 Document empty route, 최근 문서와 Graph surface 갱신

### Excluded

- [x] 이력과 공유 asset 원본 삭제
- [x] 사이드바 문서의 직접 삭제 메뉴와 다중 선택 삭제

## 4. Functional Units

- [x] `Idle -> Confirming -> Deleting -> Idle|Failed` 전이를 순수 함수로 구현하고 잘못된 전이를 거부한다.
- [x] 저장 완료 문서에서만 삭제 버튼을 활성화하고 제목 기반 확인 대화상자에서 확인/취소/재시도를 제공한다.
- [x] 성공 응답 identity를 검증한 뒤 열린 문서 상태를 지우고 Document empty route, Home 문서 목록, Graph refresh를 갱신한다.

## 5. Architecture Notes

- [x] 상태 전이는 UI 프레임워크와 독립된 presentation state module에 둔다.
- [x] 삭제 I/O는 client port를 통해 composition root에서만 실행한다.
- [x] controller clear는 document/version identity가 일치할 때만 허용한다.
- [x] domain/usecase에 React, Tauri 또는 presentation 타입을 유입하지 않는다.

## 6. Configuration and Logging

- [x] 새 외부 설정과 런타임 환경 조회를 추가하지 않는다.
- [x] Product Log는 Task 038 native delete event를 재사용한다.
- [x] UI에 document/version 내부 ID와 원문 오류 코드를 노출하지 않는다.
- [x] Field Debug/Development Log를 추가하지 않는다.

## 7. TDD Plan

- [x] 상태 전이, controller identity, workbench와 composition wiring 실패 테스트를 먼저 확인했다.
- [x] 최소 구현 후 focused 72/72, 번들 빌드를 통과했다.

## 8. Validation

- [x] 저장되지 않은 변경이 있으면 삭제를 시작할 수 없다.
- [x] 실패 시 열린 문서와 selection이 유지되고 retry/cancel이 가능하다.
- [x] 성공 시 삭제 문서가 재선택되지 않고 Local Graph center가 닫힌다.
- [x] Home/사이드바 데이터와 link suggestion cache가 갱신된다.
- [x] Global Graph는 다음 표시 시 durable projection에서 전체 문서를 다시 읽는다.

## 9. Completion Report

- [x] 순수 삭제 상태머신, guarded controller close, 확인 UI와 root refresh wiring을 추가했다.
- [x] 전체 871개 중 867개 통과; 기존 Graph 설정/오래된 contract 실패 4개는 Task 040에서 처리한다.

## 10. Next Task Decision Hook

- [x] 완료 결과를 `.tasks/plan.md`와 비교했고 최종 목표는 미달이다.
- [x] 기존 Graph 설정/contract 실패를 Task 040 우선순위로 선택한다.
