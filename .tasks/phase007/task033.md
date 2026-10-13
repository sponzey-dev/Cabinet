# Task 033. Safe Tag Filter와 Group Matching
Status: Completed

## 목표와 범위
- [x] Graph display node가 backend의 bounded tags를 손실 없이 보존한다.
- [x] 하나의 pure safe query 계약으로 visual tag filter와 first-match group color를 결정한다.
- 제외: tag node 생성/toggle, settings UI wiring, backend body 검색.

## 현재 근거
- [x] Task 032에서 current Markdown tags가 Global/Local DTO와 transport를 통과한다.
- [x] 현재 `TopologyVisualFilter`는 label/kind/breadcrumb만 검색한다.
- [x] group preference는 저장되지만 적용하는 pure policy가 없다.

## 기능 단위
- [x] `tag:<normalized-tag>`는 exact tag와 하위 tag만 일치시키고 plain query는 safe display field만 검색한다.
- [x] enabled group을 priority 순서로 평가해 첫 일치 color token만 반환한다.
- [x] identity, path, body와 disabled/invalid query는 일치에 사용하지 않는다.

## TDD
- [x] RED: nested tag, identity 비검색, invalid query, edge pruning 실패를 확인했다.
- [x] RED: group priority, disabled, 입력 순서 독립 결과 실패를 확인했다.
- [x] GREEN: 공통 safe query parser와 filter/group pure policy를 구현했다.
- [x] REFACTOR: presenter/filter/group이 동일 matcher를 사용한다.

## 아키텍처와 정책
- [x] React/Sigma/I/O가 없는 presentation pure policy로 구현했다.
- [x] canonical tags 배열만 사용하고 DOM/path/body를 읽지 않는다.
- [x] malformed query는 fail-closed하며 원문/ID를 로그에 기록하지 않는다.

## 검증
- [x] presenter/filter/group 집중 테스트 8/8이 통과했다.
- [x] Graph controller/settings 포함 42/42와 asset build가 통과했다.
- [x] `git diff --check`와 identity 비검색 검토가 통과했다.

## 결과
- 변경: safe query parser, tag-aware display/filter, deterministic group policy.
- 테스트: focused 8/8, 관련 회귀 42/42, asset build PASS.
- 문서: `PROJECT.md`, `README.md`, `AGENTS.md` 동기화.
- 위험/다음: group color는 아직 renderer에 연결되지 않았고 tag node toggle도 남았다.
