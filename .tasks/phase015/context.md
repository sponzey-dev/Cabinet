# 개발 루프 컨텍스트
Plan-SHA256: 5f47875239130a9ace44f89ced2d28552c8ee24ee6515b32fe0874b611061dd6
Agents-SHA256: 7a54a829bf9e96f2e548f2d047787fad4e0f376667e2ef2a85d363b5c24d0041
목표: macOS 로컬 문서 완전 삭제가 current 조회·projection에서 제거되면서 version history와 다른 문서가 공유하는 asset을 보존하고 재시작 후에도 일치하게 한다.
현재 단계: Phase 1 — 삭제 계약·검증 공백 고정
다음 우선순위: 현 source의 삭제 유스케이스·mutation runtime·projection·desktop UI focused tests를 실행하고 누락된 공유 asset 보존 assertion을 추가한다.
인수 기준:
- 저장된 exact current version이 아닌 삭제 요청은 write 없이 conflict다.
- 삭제 성공 후 current projection/pointer가 사라지고 재시작 current query가 not-found다.
- DocumentDeleted fan-out 실패는 RecoveryRequired이며 동일 expected version 재시도는 멱등하다.
- deleted document history와 다른 문서가 공유하는 asset 원본/association은 보존된다.
- 성공 뒤에만 exact authoring state를 닫고 Home/recent/tree/Graph를 갱신한다.
- temporary synthetic profile의 packaged delete/restart 증거가 동일 source/app/DMG receipt에 연결된다.
- README, PROJECT, ROADMAP, SCHEDULE, MVP_RELEASE 및 변경 범위 source.md가 같은 상태를 나타낸다.
적용 규칙:
- Domain/UseCase는 framework·filesystem을 몰라야 하며 외부 I/O는 ports/adapters 경계에 둔다.
- TDD: 실패 테스트 먼저, 최소 구현, 정리 후 재검증. Tidy와 기능 변경은 분리한다.
- delete는 expected-version guard, durable event handoff, pointer 정리 순서와 RecoveryRequired retry를 유지한다.
- history와 공유 asset 원본을 delete path에서 제거하지 않는다.
- synthetic 임시 root만 사용하고 본문/파일명/경로/secret을 로그·UI에 노출하지 않는다.
- 현재 플랫폼은 macOS personal-local desktop이며 MCP·다른 컴퓨터 검증은 제외/유예한다.
- 의미 있는 source/test 책임 또는 경계가 바뀌면 source.md를 동기화하고 실제 code/test가 최종 권위다.
문서 계약:
- PROJECT.md REQ-08은 기능 상태, README/ROADMAP/SCHEDULE은 현재 범위·순서, MVP_RELEASE.md는 source/artifact 증거를 소유한다.
미확정:
- 기존 runtime source tests의 current fingerprint 실행 결과.
- current document delete 뒤 shared asset association/reference-count semantics의 actual durable behavior.
- packaged delete/restart를 기존 smoke entrypoint에 통합할 수 있는지.

