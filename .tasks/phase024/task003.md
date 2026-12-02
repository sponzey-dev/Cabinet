# 작업 003: revisioned 첨부 entry의 공통 mutation authority
Status: Completed

## 목표와 범위
- [x] Tauri revisioned link/unlink가 metadata 조회 전 common workspace claim을 취득한다.
- [x] full old/new asset scope와 complete legacy baseline을 동일 lease에서 검증하고 commit/projection/Graph handoff까지 유지한다.
- 제외: import outer publish, 다른 current writers, startup recovery 전체, 삭제 UI/package.

## 방법 선택
- 현재 순간: revisioned entry가 metadata 전 Root→document 순서로 취득하고 expected/current snapshot 및 complete associations를 같은 lease에서 검증한다. import outer/startup recovery는 별도 미완료다.
- 대상 언어·실행 단위: Rust native attachment runtime 및 실제 journal/claim integration.
- 지배적 위험: 존재 확인 후 원본 삭제 또는 old reference 재등장 경합.
- 선택한 방법론·패턴: actual reservation/claim no-write 재현 TDD, typed lease와 old/new target 확장; document lock은 내부 순서로 유지.
- 검증 근거·종료 기준: target/old target pending·common claim conflict·corrupt journal no-write, independent target 허용 및 existing replay/conflict/restart 회귀.

## 검증
- [x] RED: `revisioned_attachment_rejects_pending_original_deletion_before_any_write` exit 101; 예약된 target link가 fresh 성공/version 2로 진행됨을 재현.
- [x] GREEN: metadata preflight부터 handoff까지 common authority; pending old/new target 및 corrupt journal no-write.
- [x] REFACTOR: same-lease scope helper와 bounded 오류 매핑, 기존 invalid-input 계약 보존; 영향 회귀.
- [x] DOCS: 주요 5개 문서/plan 및 native source/test index의 부분 구현 범위 동기화.
- [x] REVIEW: Root→document, complete scope, lease lifetime/no nested claim, canonical byte snapshot, path-free 오류 및 diff 검사.

## 결과
- 변경: 실제 common claim을 metadata 조회 전 취득하고 entire effect/readback/Graph handoff까지 유지. 기대/current snapshot과 complete current association 및 신규 target 전체를 재검증한다. missing pointer/record는 empty scope로 바꾸지 않는다.
- 테스트: `cargo test -p cabinet-desktop-shell --test document_attachment_mutation_runtime_tests revisioned_attachment_rejects_pending --locked --offline` -> FAIL (예상된 reservation 우회 RED; compile 성공).
- 추가 검증: native Assets/import/attachment/migration 4 suites 52/52 PASS; 마지막 변경의 attachment 13/13 PASS(정리 후 재실행 포함). 테스트는 target/old-target/claim-before-metadata/corrupt journal canonical no-write, 독립 asset 성공 및 invalid-input/replay/conflict 계약을 포함한다.
- 문서: 주요 5개 문서/plan/source indexes 완료. source 경로와 git diff --check 확인; 계획 9,742자/98줄.
- 위험/다음: inner linker만 별도 claim으로 보호하면 outer import와 중첩된다. 이번 entry 수직 범위 이후 명시적 guard 전달로 전체 참여를 완성한다.
