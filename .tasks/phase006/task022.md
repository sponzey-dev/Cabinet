# 작업 022: 문서 추천 Provider와 비동기 상태 제어
Status: Completed

## 목표
- [x] `.tasks/plan.md` Phase 14의 route 독립적인 bounded 문서 후보 공급 경계와 stale 응답 차단 controller를 구현한다.

## 현재 근거
- [x] 작업 021에서 미완성 `[[` 감지, 제목 순위, 안전한 후보 DTO와 resolver 계약을 검증했다.
- [x] 현재 document navigator projection은 workspace, title/path filter, limit, cursor를 명시적으로 받으며 현재 문서 projection을 조회한다.
- [x] route-local navigator model과 recent document 배열은 전체 workspace 후보 원본으로 사용할 수 없다.

## 범위
- [x] `DocumentLinkSuggestionProvider.search(query)`와 indexed navigator adapter를 추가한다.
- [x] `Closed/AwaitingQuery/Loading/Ready/Empty/Failed` 상태와 요청 세대·문서·범위 일치 검증을 가진 순수 controller를 추가한다.
- [x] 현재 문서 제외, 최대 8개, 안전한 group label, completeness와 안정적인 오류 코드를 검증한다.
- 제외: Crepe/ProseMirror event 연결, popup DOM, 후보 commit transaction, 저장·Graph 통합

## TDD 및 구현 순서
- [x] RED: 명시적 provider 입력, bounded mapping, route 독립성, stale completion, composition/close 상태 테스트가 구현 전 `ERR_MODULE_NOT_FOUND`로 실패했다.
- [x] GREEN: 기존 `getDocumentNavigator` transport 뒤에 provider를 구현하고 fake provider로 controller를 통과시켰다.
- [x] REFACTOR: provider mapping과 순수 상태 전이를 분리하고 관련 회귀 테스트를 실행했다.
- [x] REVIEW: React/DOM/Milkdown/Tauri global/환경 조회/원문 로그가 controller에 유입되지 않았음을 source contract test로 확인했다.

## 완료 기준
- [x] provider가 workspace/current-document/query/limit/generation을 명시적으로 받고 최대 8개 후보를 반환한다.
- [x] result completeness가 pagination 유무에 따라 명시되며 route-local UI 상태에 의존하지 않는다.
- [x] 오래된 generation, document handle 또는 source range 응답은 현재 상태를 변경하지 않는다.
- [x] composition 중에는 조회하지 않고 종료 후 최신 쿼리만 조회할 수 있다.
- [x] 실패 상태에는 안정적인 error code만 남고 query/title/body/ID를 로그로 출력하지 않는다.

## 결과
- 변경: indexed navigator adapter, provider query/result/completeness 계약, 순수 비동기 suggestion controller를 추가했다.
- 테스트: provider/controller와 관련 회귀 42개 통과, desktop asset build 통과, `git diff --check` 통과
- 검증: 10,000개 제목 40회 측정에서 p50 32.581ms, p95 37.292ms로 100ms 예산을 충족했다.
- 위험: mutation 직후 열린 popup 갱신과 실제 Crepe event 결합은 후속 태스크에서 검증해야 한다.
- 다음: Crepe transaction을 관찰하고 controller 상태를 popup view model로 연결하는 editor bridge를 구현한다.
