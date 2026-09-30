# 작업 027: Quick Capture를 Home 최근 문서에 연결
Status: Completed

## 목표와 범위
- [x] Quick Capture 성공 후 생성 문서가 durable root-owned Home 최근 문서 목록에 나타나고 프로세스 재시작 후에도 유지된다.
- [x] Home projection 쓰기 실패는 성공으로 보고되지 않으며, 같은 캡처 복구 재시도로 목록이 중복 없이 갱신된다.
- 제외: 개인 workspace 데이터 변경, 다른 컴퓨터/clean-machine 검증, DOC-09 backend scope 결정.

## 방법 선택
- 현재 순간: 일반 문서 변경은 `DesktopDocumentChangeSink`의 `UpdateWorkspaceHomeProjectionUsecase`로 최근 목록을 갱신하지만 `LocalCaptureNoteExecutionRuntime::handoff_projection`은 no-op이다.
- 대상 언어·실행 단위: Rust `cabinet-adapters` capture handoff, `cabinet-desktop-shell` local integration tests, and the receipt-bound packaged restart UI oracle.
- 지배적 위험: document commit 이후 Home projection 실패가 캡처를 성공으로 오인시키거나 재시도 때 중복 최근 항목을 만드는 것.
- 선택한 방법론·패턴: Home readback 통합 회귀를 먼저 추가해 RED 확인, capture의 기존 RecoveryRequired handoff와 멱등 UpsertRecent를 활용해 최소 구현한다.
- 검증 근거·종료 기준: Quick Capture 저장→Home runtime/UI readback/restart 성공, Home 쓰기 실패→process restart 후 같은 요청 복구 성공 및 단일 항목 유지, related Rust/TypeScript contracts and latest local package receipt pass.

## 검증
- [x] RED: packaged-shell runtime test에서 Quick Capture 문서가 Home recent에 빠지는 현재 결함을 재현한다.
- [x] GREEN: projection handoff가 canonical current document를 확인해 root-owned recent projection을 durable/idempotent하게 갱신한다.
- [x] REFACTOR: 별도 리팩터링은 필요하지 않았고, 관련 회귀를 재실행했다.
- [x] DOCS: adapter source index, plan Phase 5 evidence/remaining gates, release requirement/evidence, task/state/context를 최신 receipt에 맞춘다.
- [x] REVIEW: capture state/retry semantics, route authority, privacy, local-only scope, targeted diff와 `git diff --check` 확인.

## 결과
- 변경: Quick Capture의 no-op Home handoff를 canonical current readback과 root-owned `UpsertRecent`로 연결했다. 검증은 메모리 전용 본문 대신 durable pending draft를 사용해 process restart recovery도 지원한다. Packaged restart UI smoke는 Inbox 비어 있음 이후 Home 최근 문서에서 캡처 문서를 열고 Search의 document ID와 동일한지 및 본문 readback까지 확인한다.
- RED/GREEN: Home 목록이 비어 있는 상태를 새 runtime 회귀로 먼저 재현(실패), handoff/readback 구현 후 성공. Home projection을 파일 장애로 막은 복구 회귀도 처음에는 동일-process 기대값이 RAM에만 있어 재시작 복구에서 실패했고, durable draft readback으로 수정 후 재시작 복구 및 단일 항목 유지 통과.
- 테스트: `quick_capture_runtime_tests` 10/10, `workspace_home_runtime_tests` 4/4, `local_workspace_home_mutation_tests` 4/4; 전체 `apps/desktop/src-tauri` Cargo suite(모든 일반 실행 대상 통과); 전체 desktop TypeScript 1,030/1,030; packaged smoke TypeScript 45/45; packaged UI contract 38/38. 관련 명령과 범위는 `.tasks/state.md`에 기록.
- 최신 로컬 receipt: `.tasks/task027-final-local-ui-recent-receipt.json`; source 1,379 files `f8e9e8824fea65c4ed98bac8404d896c37932a85a2e5ba7144af73f0a0c75768`, app `efccaa15957fc5fe2d1e32375b2532e13b4c71fec715d72fe2f78c0c0cf9e372`, DMG `92bdd7d4962fcf583bb721144bedd014b6453691a76f3b019efc00bc35105396`. Same receipt packaged `initial,restart,rest` probe and topology (1k/5k/10k: 3 profiles, 0 findings) passed. See `MVP_RELEASE.md` for exact digests and local-only qualifications.
- P1 local-10k on this latest source: selected desktop-v2 search p95 15.269ms (≤150ms); actual loopback REST search/read p95 14.617/8.856ms (≤300ms), 10,000 documents, 20 warm-up/200 samples, macOS 27.0 arm64 developer host.
- 문서: `PROJECT.md`, `MVP_RELEASE.md`, `README.md`, `SCHEDULE.md`, `.tasks/plan.md`, source index와 loop state/context에 최신 receipt 및 Home recent 결과 반영.
- 위험/다음: 로컬 자동 테스트 범위의 완료다. 열려 있던 native 앱은 실제 사용자 문서가 있는 workspace였으므로 이번 확인은 화면 read-only로 제한했고 문서·설정은 변경하지 않았다. packaged UI 검증은 별도 synthetic temporary profile을 사용했다. 다른 컴퓨터/clean-machine 검증은 사용자 요청으로 제외했다. MCP 제외 workspace aggregate는 미실행이며 전체 제품의 모든 기능을 테스트 완료한 의미가 아니다. DOC-09 backend scope 결정과 별도 최종 RC sign-off는 남아 있다.
