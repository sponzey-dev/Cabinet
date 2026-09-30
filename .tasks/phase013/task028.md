# 작업 028: task022 clean Mac gate를 유예 상태로 정리
Status: Completed

## 목표와 범위
- [x] task022에 남은 원격 실행 지시를 현재 scope에 맞게 정리하되, 수행하지 않은 사용자 GUI/clean-machine acceptance는 미완료로 보존한다.
- [x] Phase 6의 현재 상태와 과거 원격 증거를 서로 혼동하지 않게 한다.
- 제외: 원격 Mac 접속, 앱 설치/삭제, 제품 코드 변경, DOC-09 결정.

## 방법 선택
- 현재 순간: task022는 `Partially Completed`이며 마지막 문장이 task023 remote REST retry를 현재 다음 단계로 지시한다. 이후 사용자는 로컬 앱 테스트만 진행하고 다른 컴퓨터는 당분간 필요 없다고 명시했다.
- 대상 언어·실행 단위: `.tasks/task022.md`, `.tasks/plan.md`, `.tasks/state.md`, `.tasks/context.md` 문서 정합성.
- 지배적 위험: task022를 `Completed`로 잘못 표시하거나 과거 설치/검증 결과를 지워 실제 남은 GUI acceptance를 숨기는 것.
- 선택한 방법론·패턴: 비동작 문서 정리. 원격 완료 기록은 보존하고 이전 next action은 historical로 바꾸며, clean-machine/사람 GUI 미완료 상태는 deferred로 분리한다.
- 검증 근거·종료 기준: 최신 task022가 다른 컴퓨터 action을 제안하지 않고, status가 `Partially Completed`로 유지되며, plan/context hash와 task inventory가 일치한다.

## 검증
- [x] BASELINE: inspect 결과 task022가 stale resumable이며 과거 원격 next action을 갖는다.
- [x] GREEN: 해당 next action을 사용자 요청에 따라 deferred로 기록하고 task027 local receipt와 구분한다.
- [x] REFACTOR: Not required: product behavior and release evidence are unchanged.
- [x] DOCS: task022, plan, state/context synchronization.
- [x] REVIEW: deferred != completed, remote commands absent from current next action, whitespace/hash/inventory check.

## 결과
- 변경: task022 retains its completed remote preflight/install facts and `Partially Completed` status, while its old REST retry is explicitly historical. Clean-machine/human GUI acceptance remains uncompleted and deferred under the user's current scope.
- 테스트: Behavior unchanged; scoped review and `git diff --check` pass. `inspect_loop.py` recognizes task028 as completed and leaves task022 documented as stale/deferred rather than auto-resuming it.
- 문서: `.tasks/task022.md`, `.tasks/plan.md`, `.tasks/state.md`, `.tasks/context.md` synchronized.
- 위험/다음: DOC-09 scope decision remains separate; do not resume remote checks unless user reopens that scope.
