# Task 003. 공통 셸 가독성과 semantic color token 정리

## 1. Task Purpose

- [x] 공통 셸의 작은 글자와 selector 내부 direct color를 semantic token으로 정리해 모든 route의 가독성과 상태 표현을 통일한다.
- [x] `.tasks/plan.md`의 U0 Foundation, `UI-001`, `UI-010`과 5.3.5 시각 언어 기준에 기여한다.
- [x] 완료 후 shared shell의 visible text가 최소 크기 계약을 지키고 interaction color가 root token에서만 정의되어야 한다.

## 2. Current Context

- [x] task002에서 Lucide 0.468.0, route-neutral marker, catalog 기반 shell copy를 적용했다.
- [x] task002 완료 시 local desktop test 263개와 desktop bundle build가 통과했다.
- [x] 현재 shell CSS에는 local badge 8px, cabinet metadata 9px, document tree/topbar 10px visible text가 남아 있다.
- [x] hover, focus, primary text, sidebar, topbar search selector에 direct hex color가 남아 semantic 상태 변경을 어렵게 한다.
- [x] 이 태스크는 CSS presentation 정리만 수행하고 component behavior와 데이터 계약을 변경하지 않는다.

## 3. Scope

### Included

- [x] shared shell의 interaction/surface/on-primary/focus color를 root semantic token으로 정의한다.
- [x] shared shell selector의 direct hex를 semantic token 참조로 교체한다.
- [x] local badge, cabinet metadata, tree, footer, topbar search의 visible text를 11px 이상으로 조정한다.

### Excluded

- [x] Home/Graph/Canvas/Assets/Backup route content 내부 전체 색상과 글자 크기는 변경하지 않는다.
- [x] layout geometry와 breakpoint 구조는 변경하지 않는다.
- [x] icon, navigation, route, domain/usecase 동작은 변경하지 않는다.

## 4. Functional Units

이번 태스크는 기능 3개 단위로만 구성한다.

### Functional Unit 1

- [x] root에 hover border/surface, focus ring, on-primary, sidebar/topbar surface token을 추가한다.
- [x] 입력은 semantic state이고 출력은 root에서 한 번 정의된 CSS color token이다.
- [x] shell selector가 color literal 대신 token만 참조하면 성공이다.
- [x] 동일 의미의 색상이 selector마다 다시 정의되면 실패다.

### Functional Unit 2

- [x] button hover/focus/primary와 shared sidebar/topbar selector를 semantic token으로 변환한다.
- [x] 입력은 기존 hover/focus/active/disabled state이고 출력은 기존 대비와 geometry를 유지하는 style이다.
- [x] computed selector 구조와 control size를 바꾸지 않고 color source만 token으로 이동하면 성공이다.
- [x] focus-visible 또는 disabled 상태가 사라지면 실패다.

### Functional Unit 3

- [x] shared shell compact text selector의 visible font-size를 최소 11px로 올린다.
- [x] 입력은 local badge, metadata, tree label/action, footer, search control이고 출력은 11~12px text다.
- [x] 760px 최소 폭에서 text가 overflow 없이 기존 ellipsis/flow 규칙을 유지하면 성공이다.
- [x] 10px 이하 visible shell text가 남거나 control height가 text 때문에 축소되면 실패다.

## 5. Architecture Notes

- [x] 변경 계층은 CSS presentation token과 contract test로 제한한다.
- [x] domain, usecase, adapter, infrastructure 파일을 변경하지 않는다.
- [x] semantic token 이름은 시각 값이 아니라 역할을 표현한다.
- [x] 외부 시스템 접근이 없다.
- [x] interface/port를 추가하지 않는다.
- [x] global runtime theme state를 추가하지 않고 정적 root token만 사용한다.

## 6. Configuration Rules

- [x] 환경 변수와 외부 config를 추가하지 않는다.
- [x] color와 typography 기준은 CSS root token/selector contract로 고정한다.
- [x] runtime 중간에 token 값을 삽입하거나 변경하지 않는다.
- [x] JavaScript global theme singleton을 만들지 않는다.
- [x] 사용자 수동 설정을 요구하지 않는다.
- [x] clean package build가 기존 기본값만으로 동작해야 한다.

## 7. Logging Requirements

### Product Log

- [x] presentation style 정리에는 Product Log를 추가하지 않는다.
- [x] hover/focus 상태를 운영 event로 기록하지 않는다.
- [x] 사용자 데이터와 식별자를 기록하지 않는다.

### Field Debug Log

- [x] Field Debug Log가 필요하지 않다고 결정한다.
- [x] CSS token과 font-size를 runtime log로 기록하지 않는다.
- [x] 기존 scope/expiry 정책을 변경하지 않는다.
- [x] 기본 비활성 상태를 유지한다.

### Development Log

- [x] 정적 CSS contract test와 screenshot gate로 검증한다.
- [x] console/style dump를 production에 추가하지 않는다.
- [x] 테스트 후 제거해야 할 임시 로그를 만들지 않는다.

## 8. State Machine Requirements

- [x] 이 태스크는 CSS 정리이므로 새 상태머신이 필요하지 않다.
- [x] hover/focus/active/disabled는 기존 DOM/CSS pseudo state를 유지한다.
- [x] JavaScript boolean으로 visual state를 복제하지 않는다.
- [x] navigation active state는 기존 shell model을 재사용한다.
- [x] 실패/종료 상태를 새로 만들지 않는다.
- [x] focus-visible selector 존재를 정적 테스트로 검증한다.
- [x] CSS state 변경이 component state를 생성하지 않음을 확인한다.

## 9. TDD Plan

- [x] semantic token 존재와 shell selector의 direct color 부재를 요구하는 실패 테스트를 먼저 작성한다.
- [x] compact shell selector가 11px 이상이기를 요구하는 실패 테스트를 작성한다.
- [x] focus-visible, hover, disabled selector 유지 테스트를 작성한다.
- [x] 760px minimum width와 shell geometry token 유지 경계 테스트를 작성한다.
- [x] CSS 파일 읽기만 사용하는 순수 contract test로 검증한다.
- [x] 외부 의존성을 추가하지 않는다.
- [x] 설정 변경이 없음을 diff로 확인한다.
- [x] 로그 추가가 없음을 diff로 확인한다.
- [x] 새 상태머신이 없음을 source scan으로 확인한다.
- [x] 최소 root token과 selector 치환으로 테스트를 통과시킨다.
- [x] 통과 후 중복 color declaration만 정리한다.

## 10. Implementation Checklist

- [x] CSS contract test를 먼저 작성한다.
- [x] 기존 8~10px와 direct selector hex 때문에 실패하는지 확인한다.
- [x] root semantic color token을 추가한다.
- [x] shared shell selector를 token 참조로 변경한다.
- [x] compact text를 11~12px로 조정한다.
- [x] component/domain/usecase 파일을 변경하지 않는다.
- [x] 설정과 로그를 추가하지 않는다.
- [x] 기존 interaction pseudo state를 유지한다.
- [x] 중복 declaration을 정리한다.
- [x] focused test, local desktop 전체 test, bundle build를 실행한다.

## 11. Validation Checklist

- [x] root에 역할 기반 semantic interaction/surface token이 정의된다.
- [x] 대상 shared shell selector block에 direct hex color가 없다.
- [x] local badge, metadata, tree, footer, topbar text가 11px 이상이다.
- [x] button hover/focus/disabled와 nav active 상태가 유지된다.
- [x] sidebar/topbar/layout geometry token 값이 바뀌지 않는다.
- [x] domain/usecase/adapter/infrastructure 파일에 변경이 없다.
- [x] 환경 변수와 global mutable 설정이 없다.
- [x] 로그 정책에 영향이 없다.
- [x] 새 boolean state가 없다.
- [x] 관련 테스트와 bundle build가 모두 통과한다.

## 12. Completion Report

- [x] `--control-hover-border`, `--control-hover-surface`, `--focus-ring`, `--on-primary`, `--sidebar-surface`, `--search-surface`, `--brand-surface`를 root semantic token으로 추가하고 button, sidebar, search selector를 token 참조로 바꿨다.
- [x] `apps/desktop/public/styles.css`와 신규 `apps/desktop/tests/shared_shell_visual_contract_tests.ts`를 변경했다.
- [x] 최초 집중 테스트는 13개 중 3개가 token 부재, 8px 글자, focus direct color 때문에 실패했고 최소 구현 후 집중 테스트 15/15, 원격 서버 smoke를 제외한 desktop 전체 테스트 266/266이 통과했다.
- [x] `node scripts/build_desktop_assets.mjs`가 `apps/desktop/dist`를 생성했고 `git diff --check`가 통과했다. CSS SHA-256은 `f10a306bd0e3ec9d0f265050035565ac2d35107abc57d7e5ac17459e8027910e`이다.
- [x] route content 내부에는 여전히 10px 이하 글자와 direct color가 남아 있다. 이번 태스크는 공통 셸 범위만 검증했으며 각 route 정리는 해당 UI 연결 단계에서 수행한다.
- [x] plan은 아직 미완료다. 다음 작업은 Phase 1의 위치 비교 방식을 sequence diff로 교체하고 순수 diff 계약을 먼저 확정하는 것이다.

## 13. Next Task Decision Hook

- [x] plan 최종 목표 도달 여부를 확인했으며 아직 미달성이다.
- [ ] 도달하면 추가 태스크를 생성하지 않는다.
- [x] 미달성이므로 task003 실제 결과와 Phase dependency를 기준으로 남은 목표를 평가했다.
- [x] U0 공통 셸 정리 다음 우선 작업으로 Phase 1 sequence diff 엔진을 선택했다.
- [x] task004를 순수 diff operation, hunk/line 좌표, edge-case 검증의 3개 기능으로 제한한다.
- [x] task004에 실패 테스트와 회귀 검증을 포함한다.
- [x] domain 순수성, TDD, 외부 I/O 부재 기준과 충돌하지 않음을 확인했다.
- [x] 다음 파일명을 `task004.md`로 결정한다.
- [x] task003 결과로 task004를 생성했다.
- [x] task004를 생성한 뒤 sequence diff 기존 구현과 테스트를 확인하며 실행을 시작했다.

## 14. Stop Conditions

- [ ] plan 최종 목표에 도달하면 중지한다.
- [ ] contrast를 검증할 수 없는 새로운 color 결정이 필요하면 중지한다.
- [ ] CSS contract 또는 bundle test를 실행할 수 없으면 중지한다.
- [ ] `AGENTS.md`와 충돌하는 runtime theme injection이 필요하면 중지한다.
- [ ] 기존 user 변경을 보존할 수 없으면 중지한다.
- [ ] 외부 권한이나 비밀값이 필요하면 중지한다.
- [ ] 현재 범위 밖 플랫폼 UI 결정이 필요하면 중지한다.
