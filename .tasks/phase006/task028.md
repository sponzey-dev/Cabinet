# 작업 028: 문서 변경 시 열린 위키링크 후보 갱신
Status: Completed

## 목표
- [x] 문서 생성 또는 첫 줄 제목 저장이 완료되면 이미 열린 editor의 활성 suggestion popup이 같은 query로 다시 조회되어 최신 후보를 표시한다.

## 현재 근거
- [x] provider는 매 query마다 current navigator projection을 조회해 route-local 배열에 의존하지 않는다.
- [x] controller는 query/range/generation stale completion을 차단한다.
- [x] 동일 query가 열린 상태에서는 문서 mutation 완료만으로 재조회하는 명시적 신호가 없다.

## 범위
- [x] indexed provider에 구독 가능한 명시적 invalidation source를 추가한다.
- [x] active controller가 invalidation을 받으면 같은 context를 새 generation으로 재조회한다.
- [x] plugin mount/destroy가 invalidation 구독을 연결·해제한다.
- [x] create와 successful title/body save 완료 지점에서 provider invalidation을 호출한다.
- 제외: 아직 제품 명령이 없는 document delete UI, remote/SaaS event bus

## TDD 및 구현 순서
- [x] RED: active popup refresh, stale result rejection, unsubscribe와 composition root mutation wiring 테스트를 작성한다.
- [x] GREEN: provider invalidation, controller event, plugin subscription과 entry 호출을 최소 구현한다.
- [x] REFACTOR: mutable invalidator 타입을 provider 소비 계약과 분리해 노출한다.
- [x] REVIEW: DOM global event, polling, storage direct access 또는 route-local candidate cache가 추가되지 않았는지 확인한다.

## 완료 기준
- [x] active Ready/Empty/Failed query는 invalidation 후 generation을 증가시켜 재조회한다.
- [x] Closed/AwaitingQuery 상태는 불필요한 provider query를 만들지 않는다.
- [x] mutation 전 in-flight result는 mutation 후 후보를 덮어쓰지 못한다.
- [x] plugin destroy 후 invalidation은 query나 DOM update를 만들지 않는다.
- [x] create/save 성공 후에만 invalidation하고 실패 경로에서는 호출하지 않는다.
- [x] 관련 controller/Crepe/entry tests와 desktop asset build가 통과한다.

## 결과
- 변경: indexed suggestion provider에 명시적 subscribe/invalidate 계약을 추가하고, controller의 `CatalogInvalidated` 전이와 plugin 생명주기 구독을 연결했다. 문서 생성 및 저장 성공 뒤 projection 동기화가 끝난 시점에 후보 카탈로그를 무효화한다.
- 테스트: controller/provider/plugin/mutation wiring/workbench/activation Node 테스트 20개 통과. `node scripts/build_desktop_assets.mjs` 통과. `git diff --check` 통과.
- 검증: 활성 query만 새 generation으로 다시 조회하고 이전 요청 완료를 폐기한다. Closed/AwaitingQuery와 plugin destroy 이후에는 추가 조회가 발생하지 않으며 polling이나 전역 DOM 이벤트를 추가하지 않았다.
- 위험: document delete 제품 명령이 추가될 때 같은 invalidation boundary를 반드시 호출해야 한다.
- 다음: 실제 Crepe runtime에서 한글 IME, 포인터 commit, resize/scroll 중 popup 배치와 정리 동작을 검증한다.
