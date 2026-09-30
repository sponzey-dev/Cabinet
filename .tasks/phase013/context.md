# 개발 루프 컨텍스트
Plan-SHA256: e81b7a5cf29974e092b1f2cb31c4773abbd7514d34ead6dd4bf417415458fef1
Agents-SHA256: 7a54a829bf9e96f2e548f2d047787fad4e0f376667e2ef2a85d363b5c24d0041
목표: 문서·구현·검증을 일치시키고 macOS unsigned RC evidence를 완성한다.
현재 단계: Phase 5 local package/UI/P1 gates and task027 Quick Capture Home recent handoff are complete on the latest receipt. task028 reconciles task022's old remote next step as deferred, not completed. Other-computer acceptance remains deferred by user request.
다음 우선순위: Await explicit user choice on internal Git backend RC requirement; do not change implementation or product scope docs before approval.
인수 기준:
- final receipt source/app/DMG identity is exact and stable through same-receipt probe.
- same-receipt local packaged initial/restart/REST and synthetic search/read body readback pass.
- same-receipt topology 1k/5k/10k passes with zero findings.
- Tauri and TypeScript regressions pass; task027 current-source selected desktop-v2 and actual loopback REST local-10k p95 gates pass.
- Packaged initial/restart covers Quick Capture input/save/handoff, Inbox completion, Home recent inclusion, same-identity Search lookup, and durable body readback.
- Workspace aggregate is not claimed while MCP is excluded.
- Other-computer clean-machine/user GUI acceptance is not executed until user reopens scope.
적용 규칙:
- macOS personal-local release only; MCP excluded.
- Preserve dirty worktree/user changes; no remote computer use under current scope.
- Quick Capture/Inbox additions are enabled only by explicit packaged-smoke mode and synthetic profile.
- In-memory REST smoke credential is isolated; production app uses macOS Keychain.
- Real-user Keychain behavior and clean macOS 26 installation are not certified by local tests.
- DOC-09 Git-engine scope needs a user decision before final RC sign-off.
- task022 remains partially complete for separate clean-target/user acceptance; do not auto-resume while deferred.
문서 계약:
- `.tasks/task022.md` retains historical remote evidence and deferred status; `.tasks/task023.md`–`.tasks/task028.md` own local test, decision, and deferral records.
- `MVP_RELEASE.md` owns artifact-specific identities and package results.
- `PROJECT.md` owns requirement status; README/SCHEDULE mirror current scope concisely.
- `.tasks/state.md` reflects task027 local evidence complete, pending DOC-09 user decision, and deferred other-computer release gates.
미확정:
- Whether to resume separate clean macOS 26 installation and human GUI acceptance.
- DOC-09 internal Git-engine RC scope decision.
- Full workspace aggregate remains unclaimed because MCP targets are excluded.
