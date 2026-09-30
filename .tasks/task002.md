# 작업 002: 공유 첨부·복원·backup round-trip oracle
Status: In Progress

## 목표와 범위
- [ ] 하나의 synthetic workspace fixture에서 같은 asset을 두 문서가 공유하고, 한 문서 unlink→과거 첨부 버전 restore→workspace backup/restore→runtime 재시작을 거친 뒤 current/history/association/object bytes/Canvas·Graph projection의 일치를 증명한다.
- [ ] desktop DTO/runtime 경계만 사용하고 실제 사용자 app-data, UI 배치, MCP, 새 저장 포맷은 건드리지 않는다.
- 포함 단계가 기존 계약대로 통과하면 기능 코드는 바꾸지 않고 새 통합 테스트로 회귀 oracle을 추가한다.

## 방법 선택
- 대상: Rust integration test `apps/desktop/src-tauri/tests/shared_attachment_restore_backup_roundtrip_e2e.rs`, disposable temp root, local runtimes.
- TDD: 공유 asset→unlink→restore→backup/restore 시나리오를 먼저 작성하고, 최초 실패가 있으면 mismatch의 최소 원인을 좁힌다. 예상하지 못한 authority/data-loss 정책 변경은 중단한다.
- 기존 근거: task001에서 import/link/unlink, restore, package restore 및 migration test 56개가 통과했다. 이 task는 기존 결과를 다시 합산하지 않고 빠진 fixture 결합만 검증한다.
- 위험: 백업 전 fixture 조작 또는 복원 후 readback이 실제 사용자 root를 건드리지 않도록 모든 경로를 독립 임시 root로 고정한다.

## 검증
- [ ] RED: 새 결합 test만 먼저 실행하고 초기 결과 및 최소 재현을 기록한다.
- [ ] GREEN: 테스트가 계약을 만족할 때 최소 변경만 적용한다. 기존 구현이 이미 만족하면 source 동작은 그대로 둔다.
- [ ] 회귀: 새 test와 `document_attachment_mutation_runtime_tests`, `document_authoring_runtime_tests`, `backup_recovery_runtime_tests`, `phase011_upgrade_backup_restore_e2e` 통과.
- [ ] DOCS: 새 handwritten test index 또는 기존 index 책임을 판정하고, task matrix에 실제 assertion을 연결한다.
- [ ] REVIEW: expected version/current guard, raw asset bytes, 두 문서 association, history uniqueness, durable projection, process/runtime restart, test-only destructive fixture 범위를 검토한다.

## 결과
- 변경: 진행 중
- 테스트: 대기
- 문서: 대기
- 위험/다음: 결합 시나리오가 모두 통과하면 Phase2~4 기능은 기존 코드 증거로 닫을 수 있는지 판정하고 Phase5 packaged synthetic profile gate로 진행한다.
