# 개발 루프 컨텍스트
Plan-SHA256: e267e0d9762aae88be8b8c4a32f7dd96291bba2f4c1ec2a6f37e7e9a59133b49
Agents-SHA256: 7a54a829bf9e96f2e548f2d047787fad4e0f376667e2ef2a85d363b5c24d0041
목표: macOS 개인 로컬 데이터 수명주기 기능을 현재 source에서 보존·복구 근거로 완성하고 기준 문서를 일치시킨다.
현재 단계: Phase 3 — workspace backup/restore 및 데이터 보존 (REQ-13)
다음 우선순위: restore transaction의 rollback/recovery/cancellation과 current/history/asset/association/Canvas/Graph/search의 process-restart readback을 current source에서 검증한다.
인수 기준:
- supported backup package schemas are accepted deterministically; corrupt, future and unsupported manifests fail closed.
- restore preserves document current/history, asset bytes/associations, Canvas and rebuildable Graph/search projections.
- cancellation, failure, conflict and retry/restart do not partially overwrite a known-good workspace or duplicate data.
- ownership and authority remain explicit: package data is authoritative only where specified; projections rebuild from current sources.
- source and test indexes/PROJECT/MVP_RELEASE distinguish schema evidence from package identity.
적용 규칙:
- C1 TDD/Tidy First, C2 Clean/Layered Architecture와 명시적 port 경계를 지킨다.
- C3 migration/restore transition is explicit and failure leaves an idempotent recovery path or an unchanged workspace.
- C4 격리 synthetic profile만 사용하며 본문/clipboard/절대 경로/secret을 로그에 노출하지 않는다.
- C5 runtime clock·설정·log 구현은 boundary에 둔다.
- C7 책임이 달라진 adapter와 test ownership의 source index를 동기화한다.
- C8 요구 상태는 PROJECT, package receipt는 MVP_RELEASE, 시작 안내는 README가 소유한다.
문서 계약:
- adapter and Tauri migration/backup test indexes and conditional contract docs stay aligned.
- PROJECT requirements and MVP_RELEASE receipt evidence record exact supported package schemas and source/artifact boundary.
- task/state/context를 최종 증거와 새 plan/AGENTS hash로 갱신한다.
미확정:
- exact restore failure/recovery guarantees and package/projection authority from current code/tests/docs; no new format or compatibility expansion without user decision.
