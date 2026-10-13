# 작업 026: 저장된 위키링크의 안전한 문서 열기
Status: Completed

## 목표
- [x] 제목 기반 `[[target]]`을 클릭할 때 target 문자열을 내부 ID로 오인하지 않고 indexed provider로 정확한 문서 handle을 해석해 연다.

## 현재 근거
- [x] 후보 commit은 사용자에게 보이는 제목을 `[[제목]]`으로 저장한다.
- [x] 현재 workbench action은 wikilink target을 `openDocument`의 document ID 인자에 그대로 전달한다.
- [x] provider 결과는 비가시 document handle과 duplicate-title availability를 이미 구분한다.

## 범위
- [x] 제목 target을 provider로 조회하고 NFC/case-normalized exact selectable 후보 하나만 연다.
- [x] missing, duplicate/ambiguous, provider failure는 잘못된 문서를 열지 않고 안정적인 결과를 반환한다.
- [x] workbench Cabinet syntax action을 새 resolver 경계에 연결한다.
- 제외: 사용자-facing 오류 toast, persisted link rename migration, Graph projection

## TDD 및 구현 순서
- [x] RED: exact, missing, ambiguous, provider failure와 workbench 배선 테스트를 먼저 작성한다.
- [x] GREEN: provider 기반 activation controller와 최소 workbench 연결을 구현한다.
- [x] REFACTOR: 제목 정규화와 결과 타입을 controller 안에 한정한다.
- [x] REVIEW: UI에 handle을 노출하지 않고 editor/React에서 storage 또는 Tauri를 직접 읽지 않는지 확인한다.

## 완료 기준
- [x] exact unique title은 해당 candidate의 document handle 하나만 callback에 전달한다.
- [x] prefix-only 후보, duplicate title, 빈 target, provider failure는 callback을 호출하지 않는다.
- [x] workspace/current document/generation/limit 입력이 명시적이다.
- [x] workbench는 raw target을 `onOpenLinkedDocument`에 직접 전달하지 않는다.
- [x] 관련 controller/workbench/Crepe tests와 desktop asset build가 통과한다.

## 결과
- 변경: provider 기반 activation controller를 추가하고 workbench action이 raw title 대신 exact unique candidate handle만 route callback에 전달하게 했다.
- 테스트: activation/workbench 52개, Crepe/provider/action bridge 17개와 desktop asset build가 통과했다.
- 검증: prefix, duplicate, blank, stale, provider failure에서 open callback 미호출과 `git diff --check`를 확인했다.
- 위험: title rename 후 기존 링크 의미는 현재 resolver 정책을 따르며 후속 durable 검증에서 다룬다.
- 다음: commit된 링크의 save/reopen과 링크·Graph projection 동기화를 검증한다.
