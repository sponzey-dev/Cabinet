# 개발 루프 컨텍스트
Plan-SHA256: a594bf6f0c84eab8ad4a5beeebd6233af6a269c49d28812a2470639a5faf307c
Agents-SHA256: 7a54a829bf9e96f2e548f2d047787fad4e0f376667e2ef2a85d363b5c24d0041
목표: 개인 로컬 첨부 수명주기와 실제 원본 삭제 완결
현재 단계: Phase 1 — 복구 진행 작업 정리와 문서 writer 완결
다음 우선순위: task008 constructor/시작 migration의 common authority 참여와 no-write 유예/재시도
인수 기준:
- startup 각 journal stage는 Root→Doc lease와 authoritative reload·전체 old/new scope를 사용한다.
- busy/reserved/corrupt/unknown/missing required bytes는 no-write 유예하며 false-empty/success를 반환하지 않는다.
- current catalog 없는 문서를 pointer/history로 재노출하지 않으며 newer-current를 되돌리지 않는다.
- derived handoff는 같은 lease 안에서 실행하고 실패는 성공으로 보고하지 않는다.
- capture Root collision은 private draft를 보존하고 lifecycle/canonical mutation 전에 실패하며, pre-/ambiguous commit retry는 같은 facts/operation의 문서·version을 중복 생성하지 않는다.
- normal current/restore/legacy import 및 모든 Canvas/metadata/Search/backup writer가 같은 authority에 참여한다.
- 실제 삭제는 complete current Document/archived 포함 Canvas 참조0·durable reservation/absence/resolve 뒤에만 성공한다.
- history·타 참조·기존 export를 보존하고 missing-asset restore no-write·미래 backup 제외를 검증한다.
- 기존 Assets 흐름과 최신 같은-Mac source/app/DMG·restart·영향 기능/성능을 검증한다.
적용 규칙:
- Layered/Clean·명시적 DI·boundary I/O; Markdown canonical·Milkdown presentation.
- TDD·Tidy First 분리·작은 task; dirty worktree 보존·자동 commit 없음.
- 환경 bootstrap1회·불변 config; 기본 로컬 자동 초기화·수동 설정 불필요.
- 상태/guard/idempotency/readback·로그3종·원문/secret 비노출.
- complete reader·expected version·Root→Doc·borrowed guard·효과/handoff까지 lease.
- 같은-Mac synthetic만, 다른 컴퓨터/MCP/신규 API/AI/서버/사람 GUI/최종RC 제외.
문서 계약:
- 변경 source/test source.md와 public/module contract 같은 task에서 동기화한다.
- PROJECT 요구상태·README 동작·ROADMAP 유예·SCHEDULE 순서·MVP_RELEASE identity를 통일한다.
- plan 변경 시 해시 갱신; context60줄/8KB·state20줄·task80줄 이내.
미확정:
- task007 canonical bridge·조회·Rename handoff·deleted identity no-write는 Native98/adapter491로 검증했다. 다음은 constructor/시작 migration의 실제 mutation 경계다. 조회의 private stale fallback은 금지한다.
- task008 store/journal gate·constructor defer/retry·warm read-only restart를 focused32/Native111로 검증했다. Full package/최종 리뷰 후 닫는다. Canvas/metadata/Search/backup·삭제 runtime/Assets·최신 app/DMG 검증은 남았다.
- legacy Unknown은 과거 snapshot을 보존한 새 Known version으로만 승격한다. Complete baseline/required bytes·identical journal identity·current/Ready 일치 없이 인증하지 않는다. 준비가 없는 Claimed 재시도만 fresh guard로 재구성한다.
- 제품 정책 decision gate와 외부 차단은 없다. 현재 source 전체 회귀·artifact evidence는 별도 검증한다.
