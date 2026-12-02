# Task 005. Home Continue Section Highlights One Document

## 1. Task Purpose

- [x] Home `이어서 작업하기` 영역을 Penpot `01 Home / Unified Workspace` 기준에 맞춰 최근 작업 문서 한 개를 강조하는 구조로 제한한다.
- [x] 이 태스크는 `.tasks/plan.md` Phase 3의 `이어서 작업하기 card는 최근 편집 문서 한 개를 강조하고 계속 편집 action을 제공한다` 기준에 기여한다.
- [x] 완료 후 Home은 continue section과 recent document list의 역할이 중복되지 않는다.

## 2. Current Context

- [x] Task 004에서 Home 문서 목록의 path-derived visible label을 제거했다.
- [x] 기존 `renderContinueSection`은 `model.recentDocuments.slice(0, 3)`으로 최대 3개 continue card를 표시했다.
- [x] 같은 문서들이 `최근 문서` list에도 다시 표시되어 Home 화면의 역할이 중복됐다.
- [x] 이번 태스크는 Home route render만 변경하며 저장소, transport, usecase는 변경하지 않았다.

## 3. Scope

### Included

- [x] Home render test에서 continue section의 `open-recent-document` card가 한 개만 표시되는지 검증한다.
- [x] `renderContinueSection`이 가장 최근 문서 한 개만 강조하도록 변경한다.
- [x] empty state의 `첫 문서 만들기` action은 유지한다.

### Excluded

- [x] 최근 문서 list의 최대 5개 표시 정책은 변경하지 않는다.
- [x] Home 전체 레이아웃과 CSS card geometry는 변경하지 않는다.
- [x] 문서 정렬 기준 계산은 usecase/presenter가 담당하므로 이 태스크에서 변경하지 않는다.

## 4. Functional Units

### Functional Unit 1

- [x] 구현할 기능: continue section이 한 개의 강조 문서만 렌더링한다.
- [x] 입력: recentDocuments 2개 이상을 가진 Home model.
- [x] 출력: continue section markup.
- [x] 성공 조건: continue section 안의 `data-action="open-recent-document"`는 1개다.
- [x] 실패 조건: continue section이 2개 이상의 문서 카드를 표시한다.

### Functional Unit 2

- [x] 구현할 기능: empty workspace에서는 기존 `첫 문서 만들기` action을 유지한다.
- [x] 입력: recentDocuments가 빈 Home model.
- [x] 출력: continue empty action markup.
- [x] 성공 조건: `data-action="new-document"`가 표시된다.
- [x] 실패 조건: recent document가 없는데 빈 카드 또는 fixture 문서가 표시된다.

## 5. Architecture Notes

- [x] 변경 계층은 desktop React Home presenter/test 계층이다.
- [x] Domain, Usecase, Adapter, Infrastructure는 변경하지 않았다.
- [x] 문서 ordering은 model의 ordering을 신뢰하고 UI에서 새 정렬 규칙을 만들지 않았다.
- [x] 외부 시스템 접근은 없다.
- [x] 전역 상태, 숨겨진 I/O, 암묵적 설정 접근을 추가하지 않았다.

## 6. Configuration Rules

- [x] 외부 설정 파일 의존을 추가하지 않았다.
- [x] 환경 값은 사용하지 않았다.
- [x] continue card 개수는 runtime 설정으로 바꾸지 않았다.
- [x] 프로세스 중간 환경 설정 값 삽입 또는 변경을 하지 않았다.

## 7. Logging Requirements

### Product Log

- [x] 이 태스크는 Product Log를 추가하지 않았다.

### Field Debug Log

- [x] 이 태스크는 Field Debug Log를 추가하지 않았다.

### Development Log

- [x] 이 태스크는 Development Log를 추가하지 않았다.

## 8. State Machine Requirements

- [x] 이 태스크에는 새 상태머신이 필요 없다.
- [x] Home projection state는 기존 계약을 유지한다.

## 9. TDD Plan

- [x] 실패하는 Home render test를 먼저 작성했다.
- [x] 테스트 대상은 continue section 안의 action count다.
- [x] 정상 케이스는 recentDocuments가 여러 개여도 continue card가 한 개임을 검증한다.
- [x] 실패 케이스는 current implementation의 2개 이상 card 렌더링으로 확인했다.
- [x] empty state는 `new-document` action을 유지하는지 기존 테스트로 검증했다.
- [x] 외부 의존성은 없다.
- [x] 로그/설정/상태 전이 변경이 없음을 기록했다.
- [x] 테스트를 통과하는 최소 구현만 작성했다.
- [x] 테스트 통과 후 구조를 정리했다.

## 10. Implementation Checklist

- [x] 테스트 파일을 먼저 수정했다.
- [x] 실패하는 테스트를 확인했다.
- [x] 최소 구현을 작성했다.
- [x] 계층 간 의존성을 확인했다.
- [x] 외부 의존성이 경계 계층에만 있는지 확인했다.
- [x] 설정 값 전달 방식이 명시적인지 확인했다.
- [x] 로그를 추가하지 않았는지 확인했다.
- [x] 상태 관리가 필요 없는지 확인했다.
- [x] 중복과 구조 문제를 정리했다.
- [x] 모든 관련 테스트를 실행했다.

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

- [x] 수행한 변경 사항:
  - Home composition test에서 continue section의 `open-recent-document` action count를 1개로 고정했다.
  - `renderContinueSection`의 recent document slice를 3개에서 1개로 줄였다.
- [x] 생성하거나 수정한 파일:
  - `apps/desktop/src/react_workspace_home.ts`
  - `apps/desktop/tests/desktop_react_home_render_tests.ts`
  - `.tasks/task005.md`
- [x] 실행한 테스트 명령과 결과:
  - `node --test --experimental-strip-types apps/desktop/tests/desktop_react_home_render_tests.ts`
  - 첫 실행 결과: 5개 중 1개 실패. 실패 원인: continue section card count가 2개.
  - `node --test --experimental-strip-types apps/desktop/tests/desktop_react_home_render_tests.ts apps/desktop/tests/desktop_personal_workspace_home_tests.ts apps/desktop/tests/desktop_tauri_home_transport_tests.ts apps/desktop/tests/workspace_shell_contract_tests.ts apps/desktop/tests/react_workspace_shell_tests.ts apps/desktop/tests/shared_shell_visual_contract_tests.ts apps/desktop/tests/penpot_20260721_design_contract_tests.ts`
  - 최종 결과: 40개 테스트 통과, 실패 0.
- [x] 검증한 항목:
  - continue section은 한 개 문서만 강조한다.
  - recent document list는 별도로 유지된다.
  - empty workspace의 `첫 문서 만들기` action은 유지된다.
  - 외부 설정, 로그, 상태머신 변경이 없다.
- [x] 남은 위험 요소:
  - Home screenshot과 Penpot `01` visual baseline의 정량 비교는 아직 없다.
- [x] 후속 태스크에서 이어받아야 할 내용:
  - Task 006은 Phase 4 `Document / Focused Authoring`로 이동해 문서 화면의 header/title/path/internal exposure 기준을 검증해야 한다.

## 13. Next Task Decision Hook

- [x] `.tasks/plan.md`의 최종 목표에 아직 도달하지 못했다.
- [x] Phase 3 Home의 주요 문서 노출/continue/projection 기준은 현재 테스트로 고정됐다.
- [x] 남은 목표 중 다음 우선순위는 Phase 4 `Document / Focused Authoring`이다.
- [x] 다음 태스크는 Document header/title/path/internal exposure 기준으로 기능 2~3개 단위에 제한한다.
- [x] 다음 태스크는 테스트와 검증을 포함한다.
- [x] 다음 태스크는 `AGENTS.md` 원칙과 충돌하지 않는다.
- [x] 다음 태스크 파일명은 `.tasks/task006.md`다.
- [ ] 다음 태스크를 생성하고 즉시 실행한다.

## 14. Stop Conditions

- [ ] `.tasks/plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
