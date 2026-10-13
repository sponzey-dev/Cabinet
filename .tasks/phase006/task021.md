# 작업 021: 위키링크 활성 쿼리와 안전한 후보 계약
Status: Completed

## 목표
- [x] `.tasks/plan.md` Phase 13의 활성 `[[` 쿼리 감지, 제목 순위, 안전한 삽입 후보 계약을 순수 TypeScript로 구현한다.

## 범위
- [x] 일반 텍스트의 미완성 `[[query`만 감지하고 asset·escape·완성 링크·code context를 제외한다.
- [x] 한글/Unicode 정규화 제목 순위와 최대 8개 후보, 중복 제목의 `Ambiguous` 처리를 구현한다.
- 제외: 문서 조회 provider, Milkdown/Crepe popup DOM, 실제 editor transaction 삽입

## 검증
- [x] RED: 쿼리 감지·순위·중복 제목·DTO 안전성 테스트가 구현 전 `ERR_MODULE_NOT_FOUND`로 실패했다.
- [x] GREEN: 최소 순수 구현과 집중 테스트 5개가 통과한다.
- [x] REFACTOR: 중복 제거 후 Cabinet syntax/round-trip 포함 관련 회귀 테스트 32개가 통과한다.
- [x] REVIEW: DOM/Milkdown/Tauri I/O 누출, ID·경로 노출, 설정·로그 추가가 없음을 확인한다.

## 결과
- 변경: `wikilink_suggestion_contract.ts`에 활성 쿼리 감지와 안정 순위, 최대 8개 제한, NFC 정규화, 중복·위험 target의 `Ambiguous` 계약을 추가했다.
- 테스트: Node 관련 회귀 32개 통과, `durable_document_link_catalog_tests` 5개 통과, `git diff --check` 통과
- 검증: 고유한 첫 줄 제목은 재시작 후에도 링크 resolver가 해석하며, 중복 제목은 resolver와 추천 계약 모두 모호성으로 차단한다.
- 위험: 저장된 제목 링크를 클릭해 실제 document handle로 전환하는 UI 경로는 별도 통합 작업에서 검증해야 한다.
- 다음: route-local 목록에 의존하지 않는 bounded suggestion provider와 stale 응답을 폐기하는 controller를 구현한다.
