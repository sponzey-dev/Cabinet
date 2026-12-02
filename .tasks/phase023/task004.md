# 작업 004: 실제 Assets link/unlink mutation 참여 연결
Status: In Progress

## 목표와 범위
- [ ] DesktopDocumentAssetsRuntime의 직접 link/unlink 경로가 공통 workspace claim과 해당 asset reservation을 effects 전에 검증한다.
- [ ] claim을 association 변경/참조 readback/Graph reindex까지 유지하며 pending target/conflict/corrupt query는 no-write 및 안전한 typed response다.
- 제외: revisioned document attachment/import, restore/Canvas/Search/backup 참여 연결, original-delete UI/package.

## 방법 선택
- 현재 순간: common guard는 fake/actual claim+journal을 통과했다. DesktopDocumentAssetsRuntime::link/unlink는 association과 Graph work를 직접 변경하며 참여 guard가 없다.
- 대상 언어·실행 단위: Rust Tauri runtime integration와 기존 document_assets_runtime_tests.
- 지배적 위험: 별도 Assets 진입점이 pending deletion target에 새 연결을 만들거나 guard 종료 뒤 handoff.
- 선택한 방법론·패턴: TDD, explicit single-target scope, caller-held lease through final handoff, stable error mapping.
- 검증 근거·종료 기준: actual pending target no-write, claim conflict/no-query, unrelated asset success, corrupted journal, original link/unlink regressions PASS.

## 검증
- [ ] RED: 실제 runtime에 reservation/claim collision 테스트 먼저 추가.
- [ ] GREEN: common guard 조립과 error mapping; association/Graph no-write 확인.
- [ ] REFACTOR: shared typed guard result mapping과 focused regression.
- [ ] DOCS: Tauri source index/계약과 PROJECT 참여 상태.
- [ ] REVIEW: lease lifetime/target identity/config/log/privacy 및 diff check.

## 결과
- 변경: Pending
- 테스트: Not run
- 문서: Pending
- 위험/다음: 직접 Assets 경로 외의 revisioned attachments/import 및 다른 participating writers가 여전히 남는다.
