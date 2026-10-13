# 작업 003: 문서 저장과 canonical Markdown readback
Status: Completed

## 목표와 범위
- [x] 새 문서 생성 후 본문을 수정·저장했을 때 current body가 입력한 canonical Markdown source와 정확히 같고, 이전 version은 history에 유지된다.
- [x] 첫 줄 파생 제목과 root-owned recent document shortcut이 current revision과 일치하며, 실제 runtime/process reopen 뒤 같은 document identity로 읽힌다.
- 제외: 시각 UI 재설계, 신규 Markdown 문법 지원, 이력 diff/복원, 첨부 lifecycle, 사용자 app-data 및 clean-machine 인증.

## 방법 선택
- 현재 순간: Phase 1 REQ-08 삭제 흐름을 동일 source/app/DMG receipt의 packaged restart까지 닫았다. 다음 Phase 2는 canonical Markdown source를 바꾸지 않는 editor presentation/save 계약과 current/history 구분을 확인한다.
- 대상 언어·실행 단위: React/desktop authoring boundary와 Rust document mutation/query runtime의 focused tests; 필요 시 기존 packaged UI smoke 경계.
- 지배적 위험: UI 표현이나 제목 projection이 canonical Markdown source를 손상하거나 stale current/recent 값을 보이는 것.
- 선택한 방법론·패턴: TDD characterization/regression; exact body/title/document identity/history를 assert하고, 기존 contract에 없는 동작은 추가하지 않는다.
- 검증 근거·종료 기준: Markdown source exact durable readback, expected-current guard 준수, unique prior history retention, derived title/recent identity synchronization, focused app/process restart tests.

## 검증
- [x] BASELINE: authoring/mutation/query runtime 31 tests, controller/local-persistence/authoring/route tests 35, Milkdown source/cabinet/surface tests 31 PASS.
- [x] RED/contract assessment: existing assertions already cover canonical wikilink save/readback, title derivation, current/history split, root recent identity, restart readback and unsupported syntax fallback; no uncovered failure was found in this bounded workflow.
- [x] GREEN: no production change was justified. The current same-receipt packaged UI initial/restart stages also passed and require exact document identity/title/body readback with zero smoke errors.
- [x] REFACTOR: Not required.
- [x] DOCS: results recorded here; product docs remain at Phase 2 in progress because version diff/restore subflows remain.
- [x] REVIEW: no user app-data/Keychain use; all focused tests passed; no new privacy or boundary concerns.

## 결과
- 변경: existing implementation and tests already satisfy the bounded create/edit/save canonical-source workflow; no production or test change was needed.
- 테스트: `cargo test -p cabinet-desktop-shell --locked --offline --test document_authoring_runtime_tests --test document_mutation_runtime_tests --test document_query_runtime_tests --quiet` PASS 31/31; focused desktop authoring/persistence/route set PASS 35/35; focused Milkdown syntax/roundtrip/surface set PASS 31/31. Same-current-source packaged `initial,restart` additionally passed under the task002 receipt.
- 문서: evidence stored here; overall PROJECT/ROADMAP still show Phase 2 in progress until diff and restore subflows complete.
- 위험/다음: diff correctness, restore expected-version behavior and post-restore projection consistency remain separate Phase 2 gaps. task004 starts with deterministic current↔version/version↔version diff coverage.
