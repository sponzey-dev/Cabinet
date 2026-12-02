# Task 033. 첨부 메뉴 범위와 현재 목록 필터 상태 계약

## 1. Task Purpose
- [x] 첨부 메뉴의 workspace/document scope, 현재 목록 query, media filter와 selection을 하나의 명시적 surface state로 관리한다.
- [x] `.tasks/plan.md`의 `ASSET-001`~`ASSET-005`와 Phase 6 scope transition 목표를 구현한다.
- [x] 사용자가 현재 불러온 bounded page 필터를 전체 보관함 durable 검색으로 오해하지 않게 한다.

## 2. Current Context
- [x] workspace/document 조회와 cursor pagination은 controller에 구현되어 있다.
- [x] query와 media filter는 React component 내부 상태여서 scope 전환, 재조회와 selection 정책을 controller test로 검증할 수 없다.
- [x] 메뉴 직접 진입은 workspace scope이고 Document 진입은 document scope지만, 화면은 현재 목록 필터의 범위를 설명하지 않는다.
- [x] durable filename/display metadata 검색 포트는 아직 없으므로 이 태스크에서 전체 저장소 검색을 가장하지 않는다.

## 3. Scope
### Included
- [x] `DesktopAssetSurfaceSnapshot`에 명시적 query와 media filter 상태를 추가한다.
- [x] query/filter 변경과 scope 전환에서 selection/detail/preview를 결정적으로 정리하는 pure transition을 추가한다.
- [x] Assets UI가 controller state를 사용하고 검색 범위를 `현재 불러온 파일`로 표시한다.
### Excluded
- [x] native metadata index와 product-wide search query를 구현하지 않는다.
- [x] 파일 import/link/unlink 상태머신을 변경하지 않는다.
- [x] asset 원본 삭제 또는 trash UI를 추가하지 않는다.

## 4. Functional Units
### Functional Unit 1. Query state와 필터 projection
- [x] 입력은 snapshot과 query 또는 `all | image | pdf | document | other` media filter다.
- [x] 출력은 정규화된 query/filter와 현재 page에서 계산한 visible asset 목록이다.
- [x] 대소문자를 구분하지 않고 파일명과 안전한 display label을 검색한다.
- [x] 빈 query와 `all`은 현재 page를 그대로 유지하고 내부 ID는 검색 대상으로 사용하지 않는다.

### Functional Unit 2. Scope transition과 selection 정합성
- [x] document에서 workspace로 전환할 때 target document context는 유지해 기존 파일 연결 action을 제공한다.
- [x] 새 page에 기존 selected asset이 있으면 유지하고, 없으면 첫 항목을 선택하며 empty이면 selection/detail/preview를 제거한다.
- [x] stale generation completion은 query/filter/selection을 덮어쓰지 않는다.

### Functional Unit 3. 사용자-facing 범위 표현
- [x] document scope와 workspace scope를 제목 또는 badge로 구분한다.
- [x] 검색 input은 현재 불러온 파일만 거른다는 문구와 접근 가능한 설명을 제공한다.
- [x] workspace page에 next cursor가 있으면 현재 결과가 일부임을 표시하고 기존 pagination action을 노출한다.

## 5. Architecture Notes
- [x] 변경 계층은 desktop presentation controller와 React adapter로 제한한다.
- [x] filter 결정은 I/O 없는 pure controller function으로 두고 React가 규칙을 복제하지 않게 한다.
- [x] workspace/document 외부 조회는 기존 Tauri query adapter 경계에만 남긴다.
- [x] durable metadata search는 별도 port/usecase가 생길 때까지 UI 계약에 포함하지 않는다.
- [x] 환경, 전역 singleton, 숨겨진 filesystem 접근을 추가하지 않는다.

## 6. Configuration Rules
- [x] 새 환경 변수나 외부 설정 파일을 추가하지 않는다.
- [x] 기존 workspace page limit 200은 bootstrap/transport의 명시적 bounded contract로 유지한다.
- [x] 런타임 설정 재조회 또는 동적 변경을 추가하지 않는다.

## 7. Logging Requirements
### Product Log
- [x] query 원문, 파일명과 내부 asset ID를 기록하지 않는다.
- [x] 이 태스크는 운영 상태 변화가 없는 view-state 변경이므로 Product Log를 추가하지 않는다.
### Field Debug Log
- [x] 별도 현장 로그를 추가하지 않는다.
### Development Log
- [x] 임시 console 출력 없이 controller와 render test로 검증한다.
- [x] 프로덕션 기본 경로에 개발 로그를 추가하지 않는다.

## 8. State Machine Requirements
- [x] query/filter는 복잡한 장기 operation이 아닌 동기식 view-state transition으로 구현한다.
- [x] scope load의 `Idle/Loading/Ready/Empty/Failed`와 import/mutation 상태를 합성 boolean으로 대체하지 않는다.
- [x] generation guard가 stale 조회 완료를 거부하는지 테스트한다.

## 9. TDD Plan
- [x] query/filter pure transition과 visible projection 테스트를 먼저 실패시킨다.
- [x] scope 전환 후 selection 유지/초기화와 empty page 정리 테스트를 먼저 작성한다.
- [x] React render test가 scope label, 현재 목록 검색 설명과 controller state 반영을 요구하게 한다.
- [x] 최소 구현 후 asset controller 및 React focused suite를 실행한다.

## 10. Implementation Checklist
- [x] 실패하는 테스트 파일을 먼저 수정한다.
- [x] query/filter 타입과 snapshot 기본값을 추가한다.
- [x] pure transition/projection 함수를 최소 구현한다.
- [x] load result의 selection/detail/preview 정리 규칙을 구현한다.
- [x] React 로컬 query/filter state를 제거하고 callback 기반 controller state를 연결한다.
- [x] 현재 page 검색 범위와 pagination 상태를 사용자-facing 문구로 표시한다.
- [x] 관련 테스트와 TypeScript asset build를 실행한다.

## 11. Validation Checklist
- [x] 기능 요구사항과 관련 테스트가 모두 통과한다.
- [x] 도메인 계층은 외부 프레임워크에 의존하지 않는다.
- [x] 유스케이스와 external query 경계를 우회하지 않는다.
- [x] 환경 값 재조회, 전역 설정과 숨겨진 I/O가 없다.
- [x] 로그에 query, filename, raw path와 internal ID가 없다.
- [x] stale completion과 empty result가 오래된 selection/detail을 노출하지 않는다.
- [x] 정리와 기능 변경 범위가 task 안에서 식별 가능하다.

## 12. Completion Report
- [x] 수행한 변경과 수정 파일을 기록한다.
- [x] 실패 테스트와 통과 테스트 명령/결과를 기록한다.
- [x] `ASSET-001`~`ASSET-005` 충족 범위와 남은 durable search 결정을 기록한다.
- [x] 다음 Phase 6 우선순위를 기록한다.

- `DesktopAssetSurfaceSnapshot`에 `query`와 `mediaFilter`를 추가하고 query/filter 변경, visible page projection과 selection 정리를 pure transition으로 구현했다.
- document/workspace 조회 결과가 기존 selection을 새 page에 존재할 때만 유지하고, 다른 asset으로 바뀌거나 empty가 되면 detail, preview와 open state를 제거하도록 수정했다.
- 첨부 메뉴에 `현재 문서 파일`과 `전체 파일 보관함` scope를 표시하고, 검색이 현재 불러온 최대 200개 page에만 적용됨을 input 설명과 pagination 문구로 명시했다.
- workspace cursor가 있으면 `파일 더 불러오기`를 표시하고 기존 bounded native query/merge 계약에 연결했다. 새 action은 unified action manifest에 등록했다.
- 실패 테스트에서 누락 export, scope 문구, pagination action과 action manifest 미분류를 확인한 뒤 최소 구현으로 통과시켰다.
- `node --test apps/desktop/tests/desktop_asset_controller_tests.ts apps/desktop/tests/desktop_react_exploration_surfaces_tests.ts` 52건과 asset/action/package focused suite 86건이 모두 통과했다.
- `node scripts/build_desktop_assets.mjs`가 통과했다.
- desktop 전체 suite는 520건 중 516건 통과했다. task033과 무관한 기존 remote smoke, search benchmark result count, 오래된 Canvas fixture 기반 exposure gate 2건은 별도 잔여 위험으로 기록한다.
- `ASSET-001`~`ASSET-005` 중 bounded-page 의미와 scope/query state는 충족했다. `ASSET-006` durable metadata 검색은 현재 제품 검색으로 표시하지 않으며 별도 port/index task가 필요하다.
- 다음 우선순위는 Assets 메뉴에서도 이미 존재하는 파일별 operation 상태, partial success, cancel과 repair action을 사용자에게 노출하는 것이다.

## 13. Next Task Decision Hook
- [x] `.tasks/plan.md` Phase 6 완료 여부를 다시 평가한다.
- [x] 미완료면 per-file partial success/retry/cancel/repair presentation 중 가장 작은 2~3개 단위를 task034로 정의한다.
- [x] 다음 태스크가 TDD와 `AGENTS.md` 경계를 지키는지 확인한 뒤 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] durable metadata 검색 의미를 결정하려면 사용자 선택이 반드시 필요하다.
- [ ] 현재 dirty 변경과 충돌해 scope/query 변경을 안전하게 분리할 수 없다.
- [ ] 관련 테스트 환경이 없어 완료 여부를 검증할 수 없다.
