# 작업 025: 실제 Crepe 위키링크 선택과 Markdown Export 검증
Status: Completed

## 목표
- [x] 실제 Crepe editor에서 `[[` 입력, 후보 선택, canonical Markdown export가 하나의 편집 흐름으로 동작함을 증명한다.

## 현재 근거
- [x] 작업 024에서 실제 indexed provider가 stable Crepe adapter에 주입된다.
- [x] popup과 commit helper의 순수 계약 및 mount/destroy는 검증되었다.
- [x] 실제 ProseMirror 입력 후 선택 commit과 Milkdown serializer 결과는 아직 검증되지 않았다.

## 범위
- [x] 실제 Crepe runtime에 fake provider를 주입하고 `[[캐` 입력 후 키보드 선택을 실행한다.
- [x] 선택이 정확한 `[[캐비닛]]` Markdown과 단일 change notification을 생성하는지 검증한다.
- [x] commit 후 popup이 닫히고 editor focus와 caret이 유지되는지 검증한다.
- 제외: durable 저장소 reopen, Graph projection, create/rename/delete freshness

## TDD 및 구현 순서
- [x] RED: 실제 Crepe view transaction과 keyboard event를 사용하는 통합 테스트를 작성한다.
- [x] GREEN: 테스트가 드러내는 serializer, event 또는 commit 결함만 최소 수정한다.
- [x] REFACTOR: runtime 대기 helper로 비동기 assertion을 한정한다.
- [x] REVIEW: editor/plugin이 storage, Tauri, 환경 값 또는 route-local 후보를 직접 읽지 않는지 확인한다.

## 완료 기준
- [x] fake provider는 현재 workspace/document/query/generation 입력을 받는다.
- [x] `Enter` 선택은 active unfinished range만 `[[캐비닛]]`으로 바꾼다.
- [x] export된 Markdown은 Cabinet wikilink 문법을 보존한다.
- [x] commit은 한 번의 사용자 change notification만 만든다.
- [x] popup이 닫히고 caret이 삽입된 `]]` 뒤에 위치한다.
- [x] 관련 Crepe/plugin/controller tests와 desktop asset build가 통과한다.

## 결과
- 변경: suggestion keydown을 capture 단계에서 처리해 ProseMirror 기본 Enter보다 먼저 range commit하며 실제 Crepe runtime 통합 테스트를 추가했다.
- 테스트: 실제 runtime 1개 포함 Crepe/provider/round-trip 집중 테스트 25개와 desktop asset build가 통과했다.
- 검증: `[[캐비닛]]` export, 단일 change, popup 종료와 caret 끝 위치를 확인했고 `git diff --check`도 통과했다.
- 위험: durable 저장·재오픈 및 Graph 반영은 후속 태스크에서 검증한다.
- 다음: 저장된 제목 기반 wikilink activation이 정확한 document handle을 여는지 검증한다.
