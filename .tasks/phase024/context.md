# 개발 루프 컨텍스트
Plan-SHA256: 929b1caf5559da15a9eb0bcac2b3cf4af532b9a07cc488d383a70fd23c5ed49b
Agents-SHA256: 7a54a829bf9e96f2e548f2d047787fad4e0f376667e2ef2a85d363b5c24d0041
목표: macOS 개인 로컬 첨부 수명주기와 삭제 기능을 실제 앱 검증까지 완결한다.
현재 단계: Phase 1 — 문서·첨부 참여와 current 일관성
다음 우선순위: task005 startup import metadata cleanup에 claim/reservation 및 complete current 참조 authority를 적용한다.
인수 기준:
- current Document/archived 포함 Canvas 참조가 있으면 삭제하지 않는다.
- current revision/association/Ready marker와 complete 참조 count가 재시작 뒤에도 일치한다.
- 모든 production 참여 writer가 같은 claim/reservation authority를 사용한다.
- exact absence와 reservation resolve 뒤에만 삭제 성공을 반환한다.
- 중단/ambiguous commit은 같은 operation의 exact checkpoint에서 복구된다.
- history/다른 참조/기존 export를 보존하고 future backup은 삭제 bytes를 제외한다.
- missing-asset restore는 BlockedMissingAssets no-write다.
- 영향 기능/성능과 같은-Mac 최신 source/package initial/restart가 검증된다.
- 주요 문서/source indexes의 실제 계약·상태·근거가 일치한다.
적용 규칙:
- Layered/Clean, 명시적 DI, port I/O와 bootstrap-only config.
- TDD/Tidy First, 순수 상태머신, stable errors와 민감 payload 로그 금지.
- lease는 효과/readback/handoff까지 유지하고 중첩 claim을 피한다.
- incomplete/stale/corrupt/limit/conflict는 fail-closed다.
- dirty 사용자 변경은 보존하고 일괄 포맷/commit하지 않는다.
- MCP/신규 API/타 플랫폼·컴퓨터/실사용 데이터/사람 GUI/최종 RC 제외.
문서 계약:
- source.md 및 조건부 module/public 계약은 같은 task에서 동기화한다.
- PROJECT 요구 상태, README 사용자 기능, ROADMAP 방향, SCHEDULE 우선순위, MVP_RELEASE artifact evidence.
미확정:
- direct/revisioned 첨부와 import execution은 검증됐지만 startup recovery/current writers는 아직 common claim 밖이다.
- 개별 history adoption은 제거했으며 기존 app bootstrap migration authority를 유지한다.
- 나머지 writer 조립/복구, legacy unversioned import의 canonical 일관성 및 latest-source package evidence.
- 대규모 durable current query 성능/비동기 경계.
