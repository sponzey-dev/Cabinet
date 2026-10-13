# 개발 루프 컨텍스트
Plan-SHA256: 3cd856b5e39837c6189141dbdbca05f5aa3c278b35148a96f82872ae6bc7ac81
Agents-SHA256: 7a54a829bf9e96f2e548f2d047787fad4e0f376667e2ef2a85d363b5c24d0041
목표: macOS 개인 로컬 REQ-02~14 및 기존 REQ-21 흐름을 current source에서 검증하고 주요 문서를 일치시킨다.
현재 단계: 완료 — Phase 1–10 기능 검증 및 동일 호스트 패키지 smoke.
다음 우선순위: 없음. 새 기능 개발은 별도 목표와 계획으로 시작한다.
인수 기준:
- REQ-02~14 및 기존 opt-in REQ-21 로컬 흐름은 focused current-source checks와 synthetic durable/restart readback을 가진다.
- Task 020 same-receipt `initial,restart,preservation,preservation_restart,rest` smoke는 같은 source/app/DMG identity로 통과한다.
- PROJECT, README, ROADMAP, SCHEDULE, MVP_RELEASE의 scope·상태·증거 소유권이 일치한다.
적용 규칙:
- macOS 개인 로컬 앱과 격리 synthetic profile만 검증한다. 사용자 파일과 실제 Keychain은 사용하지 않는다.
- MCP, 신규 endpoint, 다른 컴퓨터/플랫폼, human GUI, clean-machine 및 final RC gate는 이번 목표에서 제외/유예한다.
- TDD와 Layered/Clean Architecture를 유지하고 product behavior 변경은 실패 회귀를 재현한 경우에만 한다.
- 문서/수치의 완료 주장은 current source/artifact identity와 직접 연결한다.
문서 계약:
- `.tasks/plan.md`는 완료 상태이며 11,987자/140줄이다.
- `PROJECT.md`는 요구 상태, `MVP_RELEASE.md`는 receipt identity, README/ROADMAP/SCHEDULE는 범위·계획 상태를 소유한다.
미확정:
- 사람 GUI·production Keychain·clean macOS 26/다른 컴퓨터 설치·서명/공개 final RC는 별도 승인 전 미실행이다.
