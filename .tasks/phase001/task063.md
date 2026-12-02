# Task 063. Attachment-aware document diff UI

## 1. Task Purpose
- [x] Task 062의 attachment diff view를 문서 이력 비교 화면에 연결한다.
- [x] `.tasks/plan.md`의 사용자가 본문과 첨부 관계 diff를 함께 확인하는 목표에 기여한다.
- [x] 완료 후 첨부 전용 revision과 legacy unknown 상태가 내부 ID 없이 이해 가능한 한국어 UI로 보인다.

## 2. Current Context
- [x] native/client diff 계약은 Known added/removed/relabeled/unchanged와 LegacyUnknown을 반환한다.
- [x] desktop entry가 결과에서 body count/title/hunk만 workbench state로 복사한다.
- [x] 비교 화면에는 본문 diff만 있고 body TooLarge 시 첨부 결과도 함께 숨겨진다.
- [x] Task 062 native 5개, client/transport 4개 테스트와 asset build가 통과했다.

## 3. Scope
### Included
- [x] Ready와 TooLarge workbench state에 attachment diff를 전달한다.
- [x] 추가/제거/이름 변경/변경 없음/LegacyUnknown을 의미와 색상에 맞게 렌더링한다.
- [x] 새 사용자 문구를 ko-KR catalog에 등록하고 접근성 이름 및 내부 ID 비노출을 검증한다.
### Excluded
- [x] 실제 파일 존재 여부와 preview action은 후속 enrichment 태스크로 넘긴다.
- [x] 두 과거 버전 선택 UI와 restore 실행은 후속 태스크로 넘긴다.
- [x] attachment binary 내용 diff는 구현하지 않는다.

## 4. Functional Units
### Functional Unit 1
- [x] entry 입력은 `DocumentDiffView.attachmentDiff`, 출력은 workbench Ready/TooLarge state의 동일한 immutable view다.
- [x] stale document/generation guard를 통과한 응답만 상태에 반영한다.
- [x] body TooLarge라도 attachment diff는 보존한다.
### Functional Unit 2
- [x] Known 변경은 추가, 제거, 이름 변경을 각각 목록으로 표시하고 변경이 없으면 명시적 empty summary를 표시한다.
- [x] relabel은 before -> after를 텍스트와 접근성 의미로 표시한다.
- [x] LegacyUnknown은 빈 목록으로 오인하지 않고 과거 형식이라 확인 불가한 상태임을 설명한다.
### Functional Unit 3
- [x] 화면에는 version token, asset ID, snapshot ref, path가 노출되지 않는다.
- [x] 좁은 폭에서 label이 도구를 밀어내지 않도록 grid/flex wrap과 overflow 규칙을 둔다.
- [x] 새 문구는 catalog key로 한 번 정의한다.

## 5. Architecture Notes
- [x] client-core view를 desktop entry가 presentation state로 전달한다.
- [x] React workbench는 저장소나 Tauri command를 직접 호출하지 않는다.
- [x] UI는 asset identity를 필요로 하지 않으며 label-only 결과를 표시한다.
- [x] 외부 I/O와 도메인 규칙을 React에 추가하지 않는다.

## 6. Configuration Rules
- [x] 설정과 환경 변수를 추가하지 않는다.
- [x] locale 문자열은 immutable ko-KR catalog에서 조회한다.
- [x] 런타임 설정 변경이나 숨겨진 환경 조회를 추가하지 않는다.

## 7. Logging Requirements
### Product Log
- [x] 읽기 전용 diff 렌더링 로그를 추가하지 않는다.
### Field Debug Log
- [x] 추가하지 않는다.
### Development Log
- [x] DOM/render assertion으로 검증하고 production log를 추가하지 않는다.

## 8. State Machine Requirements
- [x] 기존 Loading/Ready/TooLarge/Failed 명시 상태를 유지한다.
- [x] attachment completeness는 Known/LegacyUnknown union으로 유지하고 boolean 조합을 만들지 않는다.

## 9. TDD Plan
- [x] Ready Known의 추가/제거/relabel DOM 실패 테스트를 먼저 작성한다.
- [x] LegacyUnknown과 TooLarge attachment 보존 실패 테스트를 먼저 작성한다.
- [x] entry source/state wiring 계약 테스트를 먼저 실패시킨다.
- [x] 최소 state field, renderer, catalog/CSS를 구현한 뒤 회귀 및 asset build를 실행한다.

## 10. Implementation Checklist
- [x] React/entry 테스트를 먼저 수정하고 RED를 확인한다.
- [x] workbench state와 entry mapping을 구현한다.
- [x] attachment diff renderer와 catalog 문구를 구현한다.
- [x] responsive CSS와 접근성 label을 구현한다.
- [x] focused tests, asset build, geometry/visual 관련 회귀와 diff check를 실행한다.

## 11. Validation Checklist
- [x] Known의 added/removed/relabeled label이 정확히 보인다.
- [x] 변경이 없는 Known과 LegacyUnknown이 서로 다른 문구로 보인다.
- [x] TooLarge에서도 attachment 결과가 보인다.
- [x] stale 응답 guard가 유지된다.
- [x] visible markup에 internal version/asset/path가 없다.
- [x] 새 interactive control이 생기지 않아 action manifest 변경이 불필요하다.

## 12. Completion Report
- [x] 변경 파일과 UI 의미를 기록한다.
- [x] RED/GREEN 명령과 결과를 기록한다.
- [x] 남은 enrichment/version-pair/restore 범위를 기록한다.

- Ready/TooLarge 상태가 `attachmentDiff`를 보존하고 React가 추가됨, 제거됨, 이름 변경, 변경 없음과 LegacyUnknown을 별도 의미로 렌더링한다.
- 새 사용자 문구 7개는 `ko_kr_catalog.ts`에 집중시켰고 목록은 auto-fit grid와 `overflow-wrap:anywhere`로 좁은 폭을 견딘다.
- RED: entry 계약 1개와 Ready/LegacyUnknown/TooLarge 렌더 테스트 3개가 실패했다.
- GREEN: authoring/entry/transport focused test 16개, desktop asset build와 `git diff --check`가 통과했다.
- browser action geometry는 35 route/viewport run, 134 action, gap 0으로 통과했다.
- 남은 범위는 asset availability enrichment, 두 과거 버전 선택, authoritative restore preview/apply다.

## 13. Next Task Decision Hook
- [x] plan 최종 목표 달성 여부를 확인한다.
- [x] 미달성이면 asset availability enrichment 또는 version-pair selection 중 우선순위를 재평가한다.
- [x] 실제 결과를 기준으로 다음 태스크를 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] plan 최종 목표에 도달했다.
- [ ] UI에 내부 식별자 없이 변경 대상을 설명할 수 없다.
- [ ] 비교 상태와 restore 상태가 충돌한다.
- [ ] 시각/테스트 환경이 없다.
- [ ] AGENTS와 충돌한다.
