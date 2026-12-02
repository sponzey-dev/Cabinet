# Task 032. Current Markdown Tag Authority 계약
Status: Completed

## Goal
- [x] canonical current Markdown에서 bounded tag를 결정적으로 추출한다.
- [x] Global/Local Graph document DTO가 backend authority의 safe tags를 제공한다.
- [x] UI와 renderer가 본문/path/internal ID에서 tag를 추정하지 않게 한다.

## Context
- [x] Task 031에서 authoritative document filter와 영속 설정이 완료됐다.
- [x] Navigator/Home tag projection 타입은 있으나 current save와 연결된 증거가 없다.
- [x] DocumentMetadata와 Graph DTO에는 현재 tag authority가 없다.

## Scope
- [x] pure Markdown tag extractor의 문법, 정규화, bounds를 테스트로 정의한다.
- [x] current document record를 읽는 native Graph presentation 경계에 safe tags를 추가한다.
- [x] Global/Local transport가 tags 배열을 검증하고 pagination merge에서 metadata를 보존한다.
- [x] tag node/filter/group matching UI는 후속 task로 넘긴다.

## TDD
- [x] RED: Unicode, code, URL, escape, 중복과 bounds 테스트 실패를 확인했다.
- [x] GREEN: 기존 pulldown-cmark parser와 공통 native DTO/transport 계약을 확장했다.
- [x] REFACTOR: Global/Local이 같은 mapper와 `isSafeGraphTagList`를 사용한다.

## Architecture And Policy
- [x] canonical Markdown body만 tag source로 사용하고 UI DOM/rendered text를 읽지 않는다.
- [x] raw body/path/internal ID를 DTO나 로그에 포함하지 않는다.
- [x] parser port와 기존 Markdown adapter 경계를 유지했다.

## Validation
- [x] parser 5/5, native Global 7/7, Local 5/5가 통과했다.
- [x] TS transport/merge 35/35가 통과했다.
- [x] 1k Graph p95와 desktop asset build가 통과했다.

## Completion
- [x] `PROJECT.md`, `README.md`, `AGENTS.md`에 syntax/authority를 동기화했다.
- [x] 다음 task는 tags를 common display/filter/group policy에 연결한다.

## Result
- 변경: bounded `MarkdownTag`, current-body DTO tags, fail-closed TS tag contract.
- 테스트: parser 5, native 12, TS 35, usecase 7 및 asset build PASS.
- 위험/다음: frontmatter tags와 tag node 생성은 미지원이며 다음 범위에서 임의 추정하지 않는다.
