# 개발 루프 컨텍스트
Plan-SHA256: 4ccd3167daf289b1127786d8761fa91b158ce23479a1442534b4d56554bc6790
Agents-SHA256: 7a54a829bf9e96f2e548f2d047787fad4e0f376667e2ef2a85d363b5c24d0041
목표: macOS 26 arm64용 unsigned Sponzey Cabinet 1.0 RC의 build, 설치, 핵심 흐름 및 release evidence를 완성한다.
현재 단계: Phase 5 — human GUI acceptance and release closeout
다음 우선순위: clean macOS 26 arm64 machine/VM에서 fresh unsigned DMG의 실제 Finder 설치와 GUI checklist evidence를 수집한다.
인수 기준:
- project-local Tauri가 fresh unsigned arm64 `.app`과 `.dmg`를 생성한다.
- bundle은 macOS 26.0, arm64, 식별자와 release version mapping을 정확히 선언한다.
- stale·수동 교체·잘못된 bundle metadata는 release gate가 거부한다.
- packaged local REST enable/search/read/disable probe의 이전 빌드 pass를 보존하며 최종 RC artifact와 근거를 다시 연결한다.
- DMG mount/extract와 app identity 연결이 read-only probe로 검증됐다.
- clean profile, phase011, legacy authoring roots upgrade가 비파괴적으로 검증된다.
- installed app의 개인 로컬 핵심 journeys와 restart가 통과한다; backup과 Canvas text edit restart readback은 검증됐다.
- standard Markdown current→version/version→version diff와 restore preview, query/Graph/Canvas/REST p95가 명시 fixture에서 300ms 이내다.
- package content, notice와 v1 icon은 수정본 fresh build에서 검증됐다. 이전 aggregate pass와 첨부 미리보기 수정의 focused pass를 구분하고 최종 RC source에 필요한 gate를 확인한다.
- 개발 도구 없는 clean macOS 26 arm64 환경의 DMG→Applications GUI 승인이 남는다.
적용 규칙:
- TDD를 적용하고 tidy/refactor와 기능 변경을 분리한다.
- domain/usecase는 platform, filesystem, environment와 분리하고 config는 bootstrap에서 한 번만 읽는다.
- 기존 dirty worktree와 user data를 보존하고 unrelated 변경을 되돌리지 않는다.
- package runner는 tooling boundary이며 user path, token, document content를 receipt/log에 남기지 않는다.
- macOS 개인 로컬 범위만 구현하며 MCP/shared/remote/write/other platform은 deferred다.
- source.md와 계약 가치가 있는 code documentation을 변경 범위와 함께 동기화한다.
문서 계약:
- Phase 5: README.md, PROJECT.md, ROADMAP.md, MVP_RELEASE.md, SCHEDULE.md 및 관련 source.md
미확정:
- 개발 도구 없는 clean macOS 26 arm64 machine/VM의 최종 GUI evidence
