# 작업 050: Additive Desktop V2 Current Read and Related IPC
Status: Completed

## 목표와 범위
- [x] local `ReadCurrentKnowledgeUsecase`/`ListRelatedKnowledgeUsecase`를 desktop runtime-owned trusted context와 compose한다.
- [x] additive Tauri DTO/command는 shared public v1 current/related safe fields와 stable errors만 직렬화한다.
- [x] existing legacy document/navigator commands and React flow remain unchanged.
- 제외: React screen migration, listener/shared server, handle-to-route UI navigation.

## 방법 선택
- 현재 순간: local v2 search/read/related ports have implementations, but desktop IPC exposes only v2 search.
- 대상 언어·실행 단위: Rust desktop shell runtime and contract tests.
- 지배적 위험: public command leaking internal handle resolution, raw markdown outside current-read boundary, or constructing authority from IPC payload.
- 선택한 방법론·패턴: runtime-owned trusted context plus additive DTO mapper.
- 검증 근거·종료 기준: safe current/related JSON allow-list, scope/error mapping, legacy search regression.

## 검증
- [x] RED: desktop v2 read runtime contract test
- [x] GREEN: additive runtime and Tauri command composition
- [x] REFACTOR: source index/docs
- [x] DOCS: state/task synchronized
- [x] REVIEW: no legacy UX replacement or listener expansion

## 결과
- 변경: `DesktopV2KnowledgeAccessRuntime` and additive read/related Tauri commands compose local adapters with runtime-owned desktop trusted context. Current and related JSON map only public v1 safe fields.
- 테스트: v2 desktop current-read allow-list -> PASS (1); `cargo check -p cabinet-desktop-shell --locked --offline`, `cargo fmt`, `git diff --check` -> PASS.
- 문서: desktop Tauri source index를 갱신했다.
- 위험/다음: TypeScript transport currently consumes v2 search only. task051 should add strict current/related transport validators without migrating legacy UI.
