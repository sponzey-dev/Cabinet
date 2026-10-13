# Task 030. Authoritative Graph filter data 계약

## Goal
- [x] 현재 workspace 문서와 graph projection을 결합한 filter 입력 계약을 확정한다.
- [x] 연결 없는 current 문서, 삭제 문서, 미해결/첨부 node의 포함 규칙을 authoritative하게 검증한다.
- [x] UI가 projection에 없는 metadata를 추정하지 않게 한다.

## Context
- [x] Phase 4 preference/settings/renderer 적용이 완료됐다.
- [x] 전역 Graph는 current document listing과 relation snapshot을 이미 결합한다.
- [x] orphan/existing-only authority는 확인했고 tag metadata 부재를 확인했다.

## Scope
- [x] 기존 DocumentExistenceReader와 current catalog 경계를 재사용했다.
- [x] showOrphans와 existingDocumentsOnly 입력 및 결과 테스트를 먼저 추가했다.
- [x] current projection 경계에서 최소 구현하고 1k p95 기준을 재측정했다.
- [x] DocumentMetadata에 tag authority가 없음을 후속 task 전제로 기록했다.

## TDD
- [x] RED: 새 생성자, existence port, filteredCount 부재로 컴파일 실패를 확인했다.
- [x] GREEN: current listing과 existence port를 결합해 stale node/edge를 제거했다.
- [x] REFACTOR: UI 추정 없이 backend candidate/filtered count를 반환한다.

## Architecture And Policy
- [x] Domain은 저장소/파일시스템을 모른다.
- [x] current listing, relation snapshot, existence reader를 port로 주입한다.
- [x] internal ID/path/body를 filter label이나 로그에 추가하지 않았다.
- [x] 1,000 current 문서 50회 p95 300ms gate가 통과했다.

## Validation
- [x] usecase 7/7, native 7/7, TS controller/transport 26/26가 통과했다.
- [x] deleted projection document와 dangling edge가 native fixture에서 제외됐다.
- [x] 성능 gate와 desktop asset build가 통과했다.

## Completion
- [x] PROJECT/README/AGENTS를 current catalog + relation projection authority로 동기화했다.
- [x] 다음 task는 orphan/existing-only preference와 공통 settings 연결이다.
