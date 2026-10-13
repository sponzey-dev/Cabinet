# 개발 루프 컨텍스트
Plan-SHA256: 46defb15140a44af0cfe53152ee523744bfb2c1c8673453b1d7bc727692fc851
Agents-SHA256: 7a54a829bf9e96f2e548f2d047787fad4e0f376667e2ef2a85d363b5c24d0041
목표: current Document/Canvas 참조가 없는 첨부 원본만 명시적으로 삭제하고 실패·경합·재시작에도 데이터 일관성을 보존한다.
현재 단계: Phase 2 — 독립 삭제 usecase와 명시적 runtime 명령
현재 작업: task010 — fail-closed original deletion command usecase
다음 우선순위: stable operation ID, claim, expected version/current-reference recheck, reservation-first deletes, exact readback and same-stage recovery를 fake ports로 실행한다.
인수 기준:
- current Document/Canvas 참조와 동시 attach/link/backup mutation의 실제 저장 authority·reader를 식별한다.
- 삭제와 restore/backup 경합 시 no-write 및 `BlockedMissingAssets` 계약을 테스트로 고정한다.
- 역사 version 불변, 미래 backup의 삭제 asset bytes 제외, 기존 export 보존 의미를 source/test 근거로 확정한다.
- retry/error 및 구현 phase로 넘어갈 정확한 Phase 1 gate를 `.tasks/plan.md`와 PROJECT REQ-04에 연결한다.
적용 규칙:
- TDD: 실패 테스트 우선, 최소 변경, 관련 회귀 검증.
- Clean Architecture: domain/usecase는 port만 사용하고 filesystem/Tauri는 adapter 경계에 둔다.
- destructive flow는 explicit state/error/operation identity, fail-closed no-write와 idempotent recovery를 가져야 한다.
- history와 shared asset을 삭제하지 않고 missing-asset restore는 current/history를 쓰지 않는다.
- secret, 원문, 경로, 내부 ID를 일반 UI/Product Log에 노출하지 않는다.
- Tidy First와 기능 변경을 분리하고 MCP·REST·다른 플랫폼·최종 RC를 제외한다.
문서 계약:
- 변경되는 source/test 책임의 가장 가까운 `source.md`와 `PROJECT.md` REQ-04를 동기화한다.
- task, state, context는 실제 증거와 최신 plan/AGENTS hash를 반영한다.
미확정:
- 실제 current Document/Canvas reference reader와 shared workspace mutation claim adapter 구현 및 interleaving recovery tests.
- deletion usecase에 fail-closed errors를 UI-safe explanation으로 mapping.
