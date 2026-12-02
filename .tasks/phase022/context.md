# 개발 루프 컨텍스트
Plan-SHA256: b1ad353d5b3caab4609eff8e72c0de8d1a905c9e914649c7aef21a8c3c75c5b7
Agents-SHA256: 7a54a829bf9e96f2e548f2d047787fad4e0f376667e2ef2a85d363b5c24d0041
목표: 승인된 D1 첨부 원본 삭제를 완성하고 개인 로컬 기능의 실제 근거와 주요 문서 상태를 통일한다.
현재 단계: Phase 3 — 로컬 저장소·경합·재시작 복구
현재 작업: task004 — durable 원본 삭제 journal과 reservation
다음 우선순위: explicit schema/checksum과 journal 전용 OS claim 아래 atomic reservation/CAS를 구현한다.
인수 기준:
- 기존 REQ-02~14 및 opt-in REQ-21 기능 source와 검증 수준을 구분한다.
- current Document/Canvas 참조가 없는 asset만 expected version과 operation ID로 삭제한다.
- durable reservation, common workspace claim, exact-stage recovery와 absence readback을 검증한다.
- history와 기존 export를 보존하고 missing-asset restore는 BlockedMissingAssets no-write다.
- same-Mac synthetic app에서 삭제와 영향받은 핵심 기능의 restart 회귀를 검증한다.
- 주요 문서와 source indexes의 현재 상태·범위·근거가 일치한다.
적용 규칙:
- TDD와 Tidy First, Layered/Clean, port 기반 I/O와 명시적 DI.
- stale/ref/query/claim 실패는 destructive write 없이 fail-closed.
- common core에 UI/macOS/filesystem 타입을 넣지 않는다.
- 로그에는 안정적 이벤트/코드만 남기고 원문/bytes/경로/내부 ID를 제외한다.
- MCP/신규 API/다른 컴퓨터/타 플랫폼/사람 GUI/최종 RC는 제외한다.
문서 계약:
- PROJECT 요구 상태, README 현재 기능, ROADMAP 장기 방향, SCHEDULE 현재 계획, MVP_RELEASE artifact evidence.
- 영향 source.md와 조건부 public 계약 문서를 같은 task에서 동기화한다.
미확정:
- 현재 original-delete command의 컴파일/동작, local reader/claim/journal 및 cross-operation wiring.
- 현재 source에서 아직 재실행하지 않은 기능 회귀와 같은-Mac artifact 증거.
