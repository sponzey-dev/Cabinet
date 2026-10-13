# 개발 루프 컨텍스트
Plan-SHA256: 57e2adf0d10d95b48f55fb425ba99e6c1386ca3cb00ee34088cf5b0d5790d69e
Agents-SHA256: 7a54a829bf9e96f2e548f2d047787fad4e0f376667e2ef2a85d363b5c24d0041
목표: REQ-04 원본 삭제와 첨부 수명주기를 실제 macOS 로컬 앱에서 완결한다.
현재 단계: Phase 1 — startup 복구와 문서 current 계약 완결
다음 우선순위: task003 restore startup recovery의 common claim/reservation 참여와 유예.
인수 기준:
- startup cleanup은 common lease에서 operation reload/전체 target scope 검증을 수행한다.
- 예약·busy·incomplete 참조는 metadata/intent를 보존하고 앱 시작을 허용한다.
- current Document/archived Canvas 참조가 있으면 metadata를 보존한다.
- 동일 intent 재시도는 예약 해제 후 수렴한다.
- 남은 current/restore/startup projection/legacy import도 authority에 참여한다.
- 전체 Canvas/metadata/Search/backup writer 보호 이후 삭제 runtime과 Assets를 연결한다.
- 삭제는 전체 current 참조 0, exact durable absence와 reservation resolve로 검증한다.
- missing-asset restore는 no-write, 미래 backup은 삭제 bytes 제외; history/기존 export 보존.
- 최신 같은-Mac source/app/DMG 회귀와 성능 근거 및 주요 문서 일치.
적용 규칙:
- Layered/Clean, port와 명시적 DI; 환경은 bootstrap 1회 불변 설정.
- TDD/Tidy First; 기존 dirty 변경 보존, 임의 commit/일괄 format 금지.
- complete-or-error/no false zero, old/new scope, 효과/readback/handoff까지 lease.
- 복구 exact checkpoint/idempotent identity, 로그 원문/경로/secret 금지.
- MCP/신규 API/AI/타 플랫폼·컴퓨터/실사용 데이터/최종 RC 제외.
문서 계약:
- 관련 source.md/public 선언 계약과 PROJECT/README/ROADMAP/SCHEDULE/MVP_RELEASE 동기화.
- plan 목표 고정; historical receipt와 latest evidence 구분.
미확정:
- focused core 18/native 60 및 공유 usecase package 579 PASS(exit 0/ignored 0); startup task001 완료.
- Native cancel common lease와 staged-only no-write/replay는 task002/native61 PASS; 다음은 restore startup.
- restore startup busy claim RED 확인; committed replay의 missing current catalog fallback도 재노출 위험이며 재현 필요.
- 전체 참여 writer와 최신 삭제 runtime/Assets/package는 미완료.
