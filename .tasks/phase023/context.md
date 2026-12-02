# 개발 루프 컨텍스트
Plan-SHA256: 048f2fbad73f154171202d0a2bf6419aa1bf5d1b57679277dda364378f6972a2
Agents-SHA256: 7a54a829bf9e96f2e548f2d047787fad4e0f376667e2ef2a85d363b5c24d0041
목표: D1 첨부 원본 삭제의 실제 앱 기능과 주요 문서 통일을 검증까지 완성한다.
현재 단계: Phase 2 — 공통 mutation 조립과 재시작 복구
다음 우선순위: task004에서 DesktopDocumentAssetsRuntime 직접 link/unlink를 검증된 guard에 조립한다.
인수 기준:
- current Document/archived 포함 Canvas 참조가 0일 때만 삭제한다.
- bounded query는 complete 또는 typed error이며 history/stale/UI를 authority로 쓰지 않는다.
- shared claim/reservation과 exact-stage idempotent recovery를 모든 참여 writer에 연결한다.
- object/internal metadata/catalog/Search absence와 reservation resolve 뒤에만 성공한다.
- history/기존 export를 보존하고 future backup 제외와 missing-asset restore no-write를 검증한다.
- 기존 Assets/Tauri 경로와 같은-Mac synthetic package/restart 및 영향 회귀를 검증한다.
- 주요 문서와 source indexes가 실제 결과/유예 범위와 일치한다.
적용 규칙:
- Layered/Clean, port 기반 I/O, 명시적 DI와 bootstrap-only config.
- TDD/Tidy First, 순수 상태머신, stable errors, 민감 payload 로그 금지.
- MCP/신규 API/타 플랫폼/다른 컴퓨터/실사용 데이터/사람 GUI/최종 RC 제외.
- 기존 dirty worktree와 사용자 변경은 보존한다.
문서 계약:
- source.md와 public boundary 계약은 구현 task에서 동기화한다.
- PROJECT 요구 상태, README 기능, ROADMAP 방향, SCHEDULE 우선순위, MVP_RELEASE artifact evidence.
미확정:
- 참여 writer 조립, startup 복구와 최신 package evidence.
- 대규모 current reference query의 비동기 앱 경계/성능 검증.
