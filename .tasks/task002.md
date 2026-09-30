# 작업 002: 공유 첨부·복원·backup round-trip oracle
Status: Completed

## 목표와 범위
- [x] 하나의 synthetic workspace fixture에서 같은 asset을 두 문서가 공유하고, 한 문서 unlink→과거 첨부 버전 restore→workspace backup/restore→runtime 재시작을 거친 뒤 current/history/association/object bytes/Canvas·Graph projection의 일치를 증명한다.
- [x] desktop DTO/runtime 경계만 사용하고 실제 사용자 app-data, UI 배치, MCP, 새 저장 포맷은 건드리지 않는다.
- 포함 단계가 기존 계약대로 통과하면 기능 코드는 바꾸지 않고 새 통합 테스트로 회귀 oracle을 추가한다.

## 방법 선택
- 대상: Rust integration test `apps/desktop/src-tauri/tests/shared_attachment_restore_backup_roundtrip_e2e.rs`, disposable temp root, local runtimes.
- TDD: 공유 asset→unlink→restore→backup/restore 시나리오를 먼저 작성하고, 최초 실패가 있으면 mismatch의 최소 원인을 좁힌다. 예상하지 못한 authority/data-loss 정책 변경은 중단한다.
- 기존 근거: task001에서 import/link/unlink, restore, package restore 및 migration test 56개가 통과했다. 이 task는 기존 결과를 다시 합산하지 않고 빠진 fixture 결합만 검증한다.
- 위험: 백업 전 fixture 조작 또는 복원 후 readback이 실제 사용자 root를 건드리지 않도록 모든 경로를 독립 임시 root로 고정한다.

## 검증
- [x] RED/characterization: 새 결합 test는 기존 implementation에서 최초 실행부터 통과; 동작 결함 미재현.
- [x] GREEN: source behavior 변경 불필요; test만 추가했다.
- [x] 회귀: 새 test 1/1, 함께 실행한 attachment/authoring/backup/phase011 관련 target 30/30 통과.
- [x] DOCS: `apps/desktop/src-tauri/source.md`의 `tests/` 책임 index와 task matrix에 통합 oracle 기록.
- [x] REVIEW: expected/current guard, 새 revision append, history unique, 양 문서의 association, asset bytes/metadata, Graph/Canvas readback 확인; 파괴 동작은 Disposable `TempRoot` 데이터만 대상으로 한다.

## 결과
- 변경: Tauri 통합 테스트 1개와 `src-tauri/source.md` index만 추가; 기능 구현 변경 없음.
- 테스트: `shared_attachment_restore_backup_roundtrip_e2e` 1/1 PASS; 결합 회귀 5 targets 31/31 PASS. task001의 usecase/adapter baseline exit 0, native 56/56 PASS.
- 문서: 완료; test 계약 index와 결과/범위를 동기화.
- 위험/다음: Phase2~4의 현재 local-runtime 데이터 보존 계약은 테스트 evidence로 충족. Phase5의 새 unsigned packaged app/source receipt 및 release p95 증거가 남음.
