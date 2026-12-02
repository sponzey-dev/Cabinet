# 작업 066: unified Graph requirement evidence와 완료 감사
Status: Completed

## 목표와 범위
- [x] Phase 9와 Definition of Done의 자동 검증 항목을 실제 current test 및 package evidence에 연결한다.
- [x] PROJECT, README, ROADMAP과 plan 체크박스를 현재 구현·검증 사실로 동기화한다.
- 제외: Computer Use가 필요한 macOS 수동 UX 승인과 유예 플랫폼 검증.

## 검증
- [x] RED: unified Graph evidence가 누락되거나 stale test 이름을 가리키면 실패하는 audit test를 작성한다.
- [x] GREEN: current test 이름과 package/scale evidence만 사용하는 최소 catalog를 구현한다.
- [x] REFACTOR: 중복 evidence helper를 정리하고 focused/full desktop test를 재실행한다.
- [x] DOCS: PROJECT.md, README.md, ROADMAP.md, .tasks/plan.md를 입증된 상태로 갱신한다.
- [x] REVIEW: 수동 미검증을 완료로 표시하지 않았고 내부 ID·경로·문서 원문이 evidence에 없는지 확인한다.

## 결과
- 변경: Graph 자동 완료 조건 26개를 current TypeScript/package/benchmark evidence에 연결했다.
- 테스트: evidence audit 6/6, desktop 전체 923/923, current release package initial/restart/scale 통과.
- 문서: PROJECT.md, README.md, ROADMAP.md, .tasks/plan.md를 current fingerprint와 수동 보류 상태로 갱신했다.
- 후속 상태: task070-task072에서 macOS Accessibility/CGEvent 기반 실제 release 앱 승인을 완료했고, startup preference 경쟁과 WebView 기본 context menu 노출을 수정·재검증했다.
