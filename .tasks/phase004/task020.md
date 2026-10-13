# Task 020. Global Search Asset Result Group Contract

## 1. Task Purpose

- [x] Global Search overlay가 첨부 파일 결과를 받을 수 있는 명시적 UI 계약을 추가한다.
- [x] 이 태스크는 `.tasks/plan.md` Phase 5의 `문서`, `첨부 파일` 결과 그룹 요구에 기여한다.
- [x] 완료 후 첨부 검색 결과가 명시적으로 전달되면 overlay에 별도 그룹으로 표시되고, 전달되지 않으면 거짓 placeholder를 표시하지 않는다.

## 2. Current Context

- [x] 현재 global search controller는 문서 full-text search만 수행한다.
- [x] 현재 첨부 파일 검색은 Attachments route 내부에서 `현재 불러온 목록`에만 적용된다.
- [x] 아직 전역 asset search port가 없으므로 native 검색을 가짜로 표시하면 안 된다.
- [x] 이번 태스크는 후속 전역 asset search port 연결을 위한 UI 표시 계약을 먼저 만든다.

## 3. Scope

### Included

- [x] Global Search overlay option에 asset result model을 추가한다.
- [x] 첨부 파일 결과 group 렌더링을 추가한다.
- [x] 첨부 결과 label, media type, size, linked document title을 사용자 친화적으로 표시한다.

### Excluded

- [x] LocalDesktopCommandClient에 global asset search 포트를 추가하지 않는다.
- [x] Tauri/Rust asset search 구현을 추가하지 않는다.
- [x] 첨부 원문 또는 파일 bytes 검색을 구현하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: asset result UI option 계약.
- [x] 입력: asset id, label/file name, media type, byte size, linked document title.
- [x] 출력: React overlay의 `첨부 파일` group.
- [x] 성공 조건: 명시적으로 전달된 asset result만 표시한다.
- [x] 실패 조건: option이 없을 때 asset group을 표시하지 않는다.

### Functional Unit 2

- [x] 구현할 기능: asset result presentation.
- [x] 입력: raw media type, byte size, status.
- [x] 출력: `PDF 문서 · 1.5 KB · 설계 문서` 같은 읽기 쉬운 metadata.
- [x] 성공 조건: 내부 asset id/path/raw filename path를 visible text로 표시하지 않는다.
- [x] 실패 조건: raw status, raw media type, file path를 그대로 표시하지 않는다.

### Functional Unit 3

- [x] 필요한 경우에만 작성한다.
- [x] 구현할 기능: footer total count가 문서 + 첨부 파일 수를 합산한다.
- [x] 입력과 출력: document count + asset count + duration.
- [x] 성공 조건과 실패 조건: `2개 결과 · 42ms`로 표시된다.

## 5. Architecture Notes

- [x] React view는 asset result option을 렌더링만 한다.
- [x] asset metadata label은 기존 `presentAssetMetadata`를 사용한다.
- [x] 전역 asset search 포트가 없으므로 외부 I/O를 추가하지 않는다.
- [x] 후속 task에서 global asset search usecase/adapter가 추가되면 같은 option/model 계약으로 연결한다.

## 6. Configuration Rules

- [x] 외부 설정 파일을 추가하지 않는다.
- [x] 환경 값을 읽지 않는다.
- [x] asset result는 명시적 option으로만 전달된다.
- [x] 런타임 중간 설정 변경을 추가하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] 화면 표시 계약만 추가하므로 Product Log를 추가하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.

### Development Log

- [x] Development Log를 추가하지 않는다.

## 8. State Machine Requirements

- [x] 새 상태머신은 필요하지 않다.
- [x] asset result group 표시 여부는 명시적 data presence로만 결정한다.
- [x] hidden boolean flag를 추가하지 않는다.

## 9. TDD Plan

- [x] asset result option이 있으면 `첨부 파일` group이 표시되는 render test를 먼저 작성한다.
- [x] option이 없으면 asset group이 표시되지 않는 기존 테스트를 유지한다.
- [x] footer가 문서 + asset result count를 합산하는 render test를 작성한다.
- [x] 내부 id/path/raw media type이 visible text에 나오지 않는 테스트를 작성한다.
- [x] 외부 의존성은 없다.

## 10. Implementation Checklist

- [x] 테스트 파일을 먼저 작성한다.
- [x] 실패하는 테스트를 확인한다.
- [x] 최소 구현을 작성한다.
- [x] 계층 간 의존성을 확인한다.
- [x] 외부 의존성이 경계 계층에만 있는지 확인한다.
- [x] 설정 값 전달 방식이 명시적인지 확인한다.
- [x] 필요한 로그를 정책에 맞게 추가한다.
- [x] 상태 관리가 필요한 경우 명시적 상태 전이로 구현한다.
- [x] 중복과 구조 문제를 정리한다.
- [x] 모든 관련 테스트를 실행한다.

## 11. Validation Checklist

- [x] 기능 요구사항이 충족되었다.
- [x] 테스트가 모두 통과한다.
- [x] 실패 테스트가 먼저 작성되었다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.
- [x] 유스케이스가 명시적 입력과 출력을 가진다.
- [x] 외부 환경 값이 런타임 중간에 재조회되지 않는다.
- [x] 외부 환경 값이 전역 상수처럼 사용되지 않는다.
- [x] 로그가 Product Log, Field Debug Log, Development Log 기준에 맞게 분리되었다.
- [x] 개발용 로그가 프로덕션 기본 동작에 포함되지 않는다.
- [x] 복잡한 흐름이 플래그 조합이 아니라 명시적 상태로 표현되었다.
- [x] 리팩터링과 기능 변경이 가능한 한 분리되었다.

## 12. Completion Report

- [x] Global Search overlay에 명시적 asset result group option을 추가했다.
- [x] asset metadata는 기존 presenter를 통해 한국어 label, 크기, 연결 문서로 표시된다.
- [x] footer total이 document + asset result count를 합산한다.
- [x] 생성/수정 파일: `apps/desktop/src/react_document_navigator.ts`, `apps/desktop/tests/desktop_react_navigator_render_tests.ts`, `.tasks/task020.md`.
- [x] 실행 테스트: navigator render, global search metadata presenter, broad UI suite.
- [x] 남은 위험 요소: native/global asset search port와 controller data wiring은 아직 없다.
- [x] 후속 태스크: 전역 asset search port를 추가할지, 기존 asset library projection을 global search에 재사용할지 설계 결정이 필요하다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 아직 도달하지 못했다.
- [x] Asset result group UI 계약은 완료되었다.
- [x] 남은 목표 중 우선순위가 높은 작업은 global asset search의 실제 데이터 공급 경계를 설계하는 것이다.
- [x] 다음 태스크는 기능 2~3개 단위로 제한한다.
- [x] 다음 태스크는 테스트와 검증을 포함한다.
- [x] 다음 태스크가 `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 태스크 파일명을 결정한다.
- [x] 다음 태스크를 생성하고 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
