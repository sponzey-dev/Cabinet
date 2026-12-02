# 개발 루프 컨텍스트
Plan-SHA256: 2b60b24b08c28027f7a02f6c8726668ad3146df657f80463934bed86e8384f85
Agents-SHA256: b95fcaefb1d3d473881fa8eef1319c075e1acc019ef9167c9aec59459bcdbacd
목표: macOS 실행 중 빠른 입력을 일반 Markdown 문서와 Inbox metadata로 안전하게 저장한다.
현재 단계: Phase 5. Release Evidence and Documentation 완료
다음 우선순위: 없음. 후속 개발은 새 plan 수립이 필요하다.
인수 기준:
- CaptureNote는 기존 canonical document와 document-linked metadata를 idempotent하게 만든다.
- operation은 document ID, captured_at, origin을 claim 뒤 재시도해도 유지한다.
- 빈 입력·UTF-8 65,536 bytes 초과·잘못된 origin은 실패한다.
- commit 전 cancel은 canonical write를 만들지 않는다.
- post-commit 실패는 RecoveryRequired이며 중복 문서/metadata가 없다.
- Inbox는 current catalog와 metadata를 join하고 stale/deleted를 노출하지 않는다.
- metadata는 backup/restore에 보존하고 draft는 temporary로 분리한다.
- `⌥⌘N`, status bar, single capture window, main hide와 explicit quit가 unsigned macOS package에서 사용자 확인을 통과했다.
- capture UI는 plain text·명시 paste만 사용하고 accessibility/background clipboard 권한이 없다.
- durable handoff·Inbox 10k은 p95 300ms, warm panel은 150ms, search freshness는 1초를 충족한다.
적용 규칙:
- Domain은 framework·filesystem·clock·Tauri를 모른다; usecase는 port만 사용한다.
- Markdown source가 content authority이고 Inbox facts는 document-linked metadata authority다.
- 상태는 typed lifecycle/guard/error로 표현하고 partial success를 성공으로 반환하지 않는다.
- clock/ID/config는 bootstrap 또는 port로 주입하고 런타임 환경 조회를 금지한다.
- Product/Field log, UI, DTO에 body/draft/clipboard/URL/path/internal ID를 노출하지 않는다.
- 변경 동작은 RED→GREEN→정리와 focused test를 거친다.
- 플랫폼 기능에는 capability matrix와 smoke test를 함께 갱신한다.
- 파일/책임 변경 때 가장 가까운 source.md를 동기화한다.
- 현 release scope는 macOS personal-local이며 shared/API/MCP write는 제외한다.
문서 계약:
- 완료 시 PROJECT.md, README.md, ROADMAP.md, SCHEDULE.md의 P2 상태를 동기화한다.
- capability matrix와 dependency/license 표는 native host 도입 시 갱신한다.
미확정:
- 없음. P3 REST/MCP listener/server, signing/notarization 및 타 플랫폼 인증은 새 범위 승인 전까지 제외다.
