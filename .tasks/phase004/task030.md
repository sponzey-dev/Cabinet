# Task 030. 첨부 파일 목록 필터와 inspector 일관성 보정

## 1. Task Purpose

- [x] 이 태스크의 목적은 Attachments 화면에서 검색 또는 미디어 필터로 숨겨진 파일이 우측 inspector에 계속 표시되지 않도록 보정하는 것이다.
- [x] 이 태스크는 `.tasks/plan.md`의 Phase 8 `Attachments / Library and Context` 중 library filtering과 selected preview/context 목표에 기여한다.
- [x] 완료 후 파일 목록과 우측 상세 패널은 같은 visible asset set을 기준으로 동작한다.

## 2. Current Context

- [x] `visibleDesktopAssets(snapshot)`는 query와 media filter 기준으로 목록을 제한한다.
- [x] `setDesktopAssetQuery`와 `setDesktopAssetMediaFilter`는 일반 흐름에서 selection reconciliation을 수행한다.
- [x] React surface는 `selected = assets.find(...)`로 전체 page에서 선택을 찾기 때문에 stale snapshot이나 route 전환 중 hidden selected asset이 inspector에 남을 수 있다.
- [x] 사용자 기준으로는 목록에 없는 파일 상세가 표시되는 UI 불일치가 된다.

## 3. Scope

### Included

- [x] Attachments inspector selected asset 계산을 `filtered` visible list 기준으로 변경한다.
- [x] hidden selected asset의 fileName/label이 visible markup에 남지 않는 render test를 추가한다.
- [x] visible list가 남아 있지만 선택 파일이 hidden이면 "파일을 선택하세요" 안내가 표시되도록 유지한다.

### Excluded

- [x] asset controller selection reconciliation 로직은 변경하지 않는다.
- [x] asset import, preview, link/unlink command는 변경하지 않는다.
- [x] native asset storage, metadata catalog, search index는 변경하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: inspector selected asset을 filtered list 기준으로 계산한다.
- [x] 입력: `snapshot.selectedAssetId`, `visibleDesktopAssets(snapshot)`.
- [x] 출력: selected inspector 또는 선택 안내.
- [x] 성공 조건: hidden selected file name과 label이 inspector에 표시되지 않는다.
- [x] 실패 조건: 목록에서 사라진 파일 상세가 계속 표시된다.

### Functional Unit 2

- [x] 구현할 기능: 목록/상세의 사용자 문구를 같은 필터 기준으로 유지한다.
- [x] 입력: filtered assets with one visible item and hidden selected item.
- [x] 출력: visible list item과 "파일을 선택하세요" 안내.
- [x] 성공 조건: hidden asset title이 visible text에 없다.
- [x] 실패 조건: hidden asset이 selected detail로 표시된다.

## 5. Architecture Notes

- [x] 변경 계층은 React presentation layer에 한정한다.
- [x] 도메인/유스케이스/인프라 계층은 변경하지 않는다.
- [x] 외부 I/O 접근은 없다.
- [x] 기존 pure filter function을 사용하며 UI에서 새 검색 규칙을 만들지 않는다.
- [x] 내부 asset id는 route/selection/data attribute로만 사용하고 visible text로 노출하지 않는다.

## 6. Configuration Rules

- [x] 새 설정 파일이나 환경 값을 추가하지 않는다.
- [x] 필터 동작을 runtime env로 변경하지 않는다.
- [x] 런타임 중간 설정 재조회나 변경을 추가하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] Product Log는 추가하지 않는다.

### Field Debug Log

- [x] Field Debug Log는 추가하지 않는다.

### Development Log

- [x] Development Log는 추가하지 않는다.

## 8. State Machine Requirements

- [x] 새 상태머신은 필요하지 않다.
- [x] Asset import state machine에는 영향을 주지 않는다.
- [x] hidden selected state를 boolean flag로 새로 관리하지 않는다.

## 9. TDD Plan

- [x] hidden selected asset이 inspector에 표시되지 않는 실패 render test를 먼저 작성한다.
- [x] visible matching asset은 목록에 계속 표시되는지 검증한다.
- [x] 선택 안내 문구가 표시되는지 검증한다.
- [x] 테스트를 통과하는 최소 구현만 작성한다.

## 10. Implementation Checklist

- [x] 테스트 파일을 먼저 수정한다.
- [x] 실패하는 테스트를 확인한다.
- [x] selected asset 계산을 filtered list 기준으로 변경한다.
- [x] selectedPresentation과 detail section이 selected visible asset을 기준으로 유지되는지 확인한다.
- [x] 모든 관련 테스트를 실행한다.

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
- [x] 리팩터링과 기능 변경이 UI 보정 범위로 제한되었다.

## 12. Completion Report

- [x] 수행한 변경 사항: Attachments inspector가 filtered visible asset만 기준으로 선택 상세를 표시하도록 변경했다.
- [x] 생성하거나 수정한 파일: `.tasks/task030.md`, `.tasks/task029.md`, `apps/desktop/tests/desktop_react_exploration_surfaces_tests.ts`, `apps/desktop/src/react_exploration_surfaces.ts`.
- [x] 실행한 테스트 명령과 결과: `node --test --experimental-strip-types apps/desktop/tests/desktop_react_exploration_surfaces_tests.ts apps/desktop/tests/desktop_asset_controller_tests.ts` 통과.
- [x] 검증한 항목: hidden selected asset visible text 비노출, visible filtered list 유지, inspector 안내 표시.
- [x] 남은 위험 요소: 실제 native asset detail load와 global search에서 열린 asset의 e2e 연결은 후속 visual/smoke gate에서 추가 확인해야 한다.
- [x] 후속 태스크에서 이어받아야 할 내용: Backup guided safety와 final visual evidence가 남아 있다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 아직 도달하지 않았다.
- [x] 남은 목표는 Backup guided safety, shared interaction states, visual fidelity gate다.
- [x] 다음 우선순위는 Backup and Restore 화면의 safe visible copy와 path exposure gate다.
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
