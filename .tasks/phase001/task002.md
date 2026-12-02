# Task 002. 공통 셸 시각 언어와 아이콘 계약 고정

## 1. Task Purpose

- [x] 모든 route가 동일한 shell geometry와 neutral visual language를 사용하도록 공통 navigation 표현을 고정한다.
- [x] `.tasks/plan.md`의 U0 Foundation, `UI-001`, `UI-008`, `UI-009`에 기여한다.
- [x] 완료 후 공통 shell이 route별 전체 tone, 문자 기호 icon, visible shortcut 안내에 의존하지 않아야 한다.

## 2. Current Context

- [x] task001에서 문서 메뉴 재진입과 empty Document route를 완성했고 로컬 desktop test 262개 및 bundle build가 통과했다.
- [x] `react_workspace_shell.ts`는 route마다 teal/blue/amber/rose/slate swatch를 사용한다.
- [x] 새 문서, 문서 tree, 검색 action에 `+`, `⌄`, `›`, `⌘K` 문자 기호를 직접 렌더링한다.
- [x] 프로젝트에는 공통 icon dependency가 없고 shell의 brand 문자열 일부가 catalog 밖에 있다.
- [x] 이 태스크는 shell foundation만 변경하고 route별 기능 UI와 domain/usecase를 변경하지 않는다.

## 3. Scope

### Included

- [x] shell action에 사용할 검증된 React icon package를 고정하고 Plus, Search, ChevronDown, ChevronRight를 적용한다.
- [x] route별 color tone map을 제거하고 selected/active 상태를 공통 semantic class와 token으로 표현한다.
- [x] shell visible/accessibility/tooltip 문구를 typed 한국어 catalog에서 공급하고 visible shortcut hint를 제거한다.

### Excluded

- [x] authoring, Graph, Canvas, Assets 내부 toolbar icon 교체는 후속 태스크로 넘긴다.
- [x] 전체 CSS direct hex migration과 10px 이하 글자 개선은 별도 Tidy First 태스크로 넘긴다.
- [x] route 기능, 저장, diff, restore, attachment behavior는 변경하지 않는다.

## 4. Functional Units

이번 태스크는 기능 3개 단위로만 구성한다.

### Functional Unit 1

- [x] 현재 React version과 호환되는 `lucide-react` dependency를 desktop workspace에 추가하고 lockfile을 고정한다.
- [x] 입력은 icon component name, size, decorative/accessibility role이고 출력은 안정된 React element다.
- [x] tree-shakable named import로 Plus, Search, ChevronDown, ChevronRight만 bundle에 포함하면 성공이다.
- [x] dependency 설치나 desktop bundle build가 실패하면 완료 처리하지 않는다.

### Functional Unit 2

- [x] shared shell의 문자 기호를 공통 icon component로 교체하고 icon-only 의미는 catalog 기반 accessible name으로 제공한다.
- [x] 입력은 기존 shell model/callback이고 출력은 동일 navigation/action semantics를 가진 markup이다.
- [x] 새 문서와 검색 action, expanded/collapsed tree indicator가 icon을 사용하고 callback/disabled 상태가 유지되면 성공이다.
- [x] visible `⌘K`, `+`, `⌄`, `›`가 shell markup에 남거나 icon이 accessible name을 중복 읽게 하면 실패다.

### Functional Unit 3

- [x] route-specific tone map을 제거하고 navigation marker가 공통 class와 active semantics를 사용하게 한다.
- [x] 입력은 active route이고 출력은 동일 geometry와 공통 visual marker를 가진 navigation이다.
- [x] 모든 route에서 한 item만 `aria-current=page`이고 route별 tone class가 없으면 성공이다.
- [x] route 전환이 sidebar geometry, locale, 전체 palette를 변경하면 실패다.

## 5. Architecture Notes

- [x] 변경 계층은 shared React presentation과 CSS token, package dependency로 제한한다.
- [x] domain/usecase/client-core 계약을 변경하지 않는다.
- [x] icon component는 사용자 action을 호출하지 않고 기존 callback을 감싸지 않는다.
- [x] 외부 I/O를 추가하지 않는다.
- [x] interface/port가 필요하지 않은 순수 presentation 정리로 수행한다.
- [x] icon이나 data attribute에 document/version/asset identity를 넣지 않는다.

## 6. Configuration Rules

- [x] 환경 변수와 외부 설정 파일을 추가하지 않는다.
- [x] icon size와 stroke width는 module-local immutable presentation constant로 고정한다.
- [x] runtime에 icon theme나 route color 설정을 재조회하지 않는다.
- [x] global mutable theme singleton을 추가하지 않는다.
- [x] 프로세스 중간 설정 변경 API를 추가하지 않는다.
- [x] clean install은 package lock에 고정된 dependency만으로 bundle을 생성해야 한다.

## 7. Logging Requirements

### Product Log

- [x] 시각 표현 변경에는 Product Log를 추가하지 않는다.
- [x] navigation click logging을 새로 만들지 않는다.
- [x] 사용자 데이터와 identity를 기록하지 않는다.

### Field Debug Log

- [x] Field Debug Log가 필요하지 않다고 결정한다.
- [x] icon render와 route color를 diagnostic event로 기록하지 않는다.
- [x] scope/expiry 정책을 변경하지 않는다.
- [x] 기본 비활성 상태를 유지한다.

### Development Log

- [x] render test와 bundle build로 검증하고 console log를 추가하지 않는다.
- [x] production bundle에 개발 로그를 추가하지 않는다.
- [x] 임시 icon tree dump를 남기지 않는다.

## 8. State Machine Requirements

- [x] 이 태스크는 상태가 없는 presentation 정리이므로 새 상태머신이 필요하지 않다고 판단한다.
- [x] active route는 기존 `WorkspaceShellModel`의 단일 route 값으로 결정한다.
- [x] 여러 boolean으로 active color를 계산하지 않는다.
- [x] navigation state는 기존 shell contract를 재사용한다.
- [x] 실패/재시도 상태를 새로 만들지 않는다.
- [x] route별 active item 하나라는 invariant를 render test로 확인한다.
- [x] icon loading 상태를 만들지 않는다.

## 9. TDD Plan

- [x] shared shell markup에 문자 기호와 route tone class가 없기를 기대하는 실패 테스트를 먼저 작성한다.
- [x] icon element와 catalog accessible name을 기대하는 실패 render 테스트를 작성한다.
- [x] 모든 route에서 동일 marker class와 한 active item을 검증한다.
- [x] disabled search와 active navigation 경계 케이스를 검증한다.
- [x] icon dependency import와 package manifest를 source contract로 검증한다.
- [x] 외부 의존성은 React static render로 대체한다.
- [x] 새 설정이 없음을 source diff로 확인한다.
- [x] 로그 추가가 없음을 source diff로 확인한다.
- [x] 기존 shell model state contract를 회귀 테스트한다.
- [x] 최소 dependency와 markup/CSS 변경으로 테스트를 통과시킨다.
- [x] 통과 후 route tone map과 사용하지 않는 CSS class를 제거한다.

## 10. Implementation Checklist

- [x] shell render/source 테스트를 먼저 수정한다.
- [x] 새 테스트가 기존 문자 기호와 tone map 때문에 실패하는지 확인한다.
- [x] desktop workspace에 icon dependency를 추가한다.
- [x] shared shell에서 최소 icon 적용과 공통 marker를 구현한다.
- [x] domain/usecase 의존성에 변화가 없는지 확인한다.
- [x] 설정과 환경 접근을 추가하지 않았는지 확인한다.
- [x] 로그를 추가하지 않는다.
- [x] 기존 shell active route invariant를 유지한다.
- [x] 사용하지 않는 route tone CSS를 정리한다.
- [x] focused, 전체 local desktop test와 bundle build를 실행한다.

## 11. Validation Checklist

- [x] shell markup에 visible `⌘K`, `+`, `⌄`, `›` 문자가 없다.
- [x] Plus, Search, ChevronDown, ChevronRight icon이 안정된 크기와 decorative semantics로 렌더링된다.
- [x] action의 accessible name과 tooltip은 typed catalog에서 공급된다.
- [x] route별 `tone-*` class와 tone map이 제거된다.
- [x] 모든 route에서 공통 navigation marker와 정확히 하나의 active item이 존재한다.
- [x] domain/usecase에 React 또는 icon dependency가 추가되지 않는다.
- [x] 환경 값과 global mutable state를 추가하지 않는다.
- [x] 로그 3단계 정책에 영향이 없다.
- [x] 상태를 boolean 조합으로 추가하지 않는다.
- [x] dependency install, lockfile, bundle build와 관련 테스트가 모두 통과한다.

## 12. Completion Report

- [x] `lucide-react` 0.468.0을 desktop workspace에 고정했고 package license가 ISC임을 확인했다.
- [x] `react_workspace_shell.ts`에서 Plus, Search, ChevronDown, ChevronRight named import를 사용하고 모든 icon을 decorative semantics와 고정 size/stroke로 렌더링한다.
- [x] route-specific tone map과 `tone-*` class를 제거하고 공통 `.nav-marker`와 active token으로 교체했다.
- [x] visible `⌘K`, `+`, `⌄`, `›`를 제거하고 brand/search/action 문구를 typed catalog로 공급했다.
- [x] 수정 파일은 `apps/desktop/package.json`, `package-lock.json`, `react_workspace_shell.ts`, `ko_kr_catalog.ts`, `styles.css`, `react_workspace_shell_tests.ts`다.
- [x] 첫 focused run은 14개 중 11개 통과, 3개 실패로 icon dependency, tone map, catalog 밖 brand 결손을 재현했다.
- [x] 최소 구현 후 focused test 18개가 모두 통과했고 remote server smoke를 제외한 local desktop test 263개가 모두 통과했다.
- [x] desktop esbuild bundle 생성과 `git diff --check`가 통과했다.
- [x] source fingerprint는 `e9ac8169bf6857acc06f2ddc452728a0d84d74189af00acf7301ea7d718258dd`다.
- [x] U0에는 shared shell의 10px 이하 text와 interaction direct color literal 정리가 남아 있다.
- [x] route별 authoring/Graph/Canvas/Assets toolbar icon 교체는 기능 화면별 후속 task로 남겼다.
- [x] 다음 태스크는 shell semantic color와 최소 typography 기준을 동작 변경과 분리해 수행한다.

## 13. Next Task Decision Hook

- [x] `.tasks/plan.md` 최종 목표 도달 여부를 확인했다. 결과는 미달성이다.
- [ ] 도달하면 추가 태스크를 생성하지 않는다.
- [x] task002 결과에서 U0 typography와 semantic color 결손을 정리했다.
- [x] 다음 작업으로 U0 shared shell readability 계약을 선택했다.
- [x] 다음 태스크를 기능 2~3개 단위로 제한했다.
- [x] 실패 테스트와 검증 계획을 포함하도록 결정했다.
- [x] `AGENTS.md` 충돌이 없음을 확인했다.
- [x] 다음 파일명을 `task003.md`로 결정했다.
- [x] task002 실제 결과로 task003을 생성했다.
- [x] task003 생성 후 즉시 실행을 시작했다.

## 14. Stop Conditions

- [ ] plan 최종 목표에 도달하면 중지한다.
- [ ] icon dependency의 license 또는 runtime 호환성을 확인할 수 없으면 중지한다.
- [ ] network/dependency 설치 권한이 없어 bundle을 검증할 수 없으면 중지한다.
- [ ] `AGENTS.md`와 충돌하는 전역 theme 설정이 필요하면 중지한다.
- [ ] 기존 shell test를 실행할 수 없으면 중지한다.
- [ ] 사용자 미커밋 변경을 보존할 수 없으면 중지한다.
- [ ] 새로운 제품 디자인 결정이 필요하면 중지한다.
