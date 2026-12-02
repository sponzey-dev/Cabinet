# 작업 004: 공유 첨부 연결 해제의 소유권·재시작 보존
Status: Completed

## 목표와 범위
- 한 문서의 첨부 연결 해제가 다른 문서/Canvas 참조를 유지하고 asset metadata/object 원본을 삭제하지 않는지 검증한다.
- 같은 operation retry/restart 뒤 문서 revision, association count, linked document readback이 일치하는지 확인한다.
- 제외: asset 원본의 명시적 complete removal 정책, 새 API, 실제 사용자 자료/Keychain, MCP/다른 플랫폼.

## 방법 선택
- 현재 근거: AGENTS와 Phase 1은 unlink와 original asset removal을 분리하며 공유 asset 참조 보존을 요구한다. `document_attachment_mutation_runtime_tests` 및 shared restore/backup E2E는 이를 주장하지만 최신 dirty source 기준 focused 재실행이 필요하다.
- 대상: unlink usecase, durable association/metadata/object adapters, attachment mutation journal, Canvas durable reference.
- 위험: 마지막 한 연결만 풀어도 되는 unlink가 공유 canonical metadata/object를 지우거나 재시도에서 revision을 중복할 수 있다.
- 방법: 기존 격리 filesystem fixtures와 deterministic operation IDs를 재사용하고 실패/재시작 경로를 확인한다. Gap이 이미 닫혀 있으면 source evidence만 기록한다.

## 검증
- [x] Evidence gap: shared 2-document + Canvas reference unlink/retry/restart coverage exists in the current source and was re-run.
- [x] Evidence: unlink retry/reopen preserves one current revision, another document and Canvas reference, metadata, and exact object bytes.
- [x] REFACTOR: existing unlink usecase remains separate from explicit complete removal and keeps operation identity/ownership guards.
- [x] DOCS: existing source indexes accurately describe the verified runtime contract; no doc change was needed.
- [x] REVIEW: focused tests, restart readback and `git diff --check` pass; compared the full Phase 1 criteria.

## 결과
- 변경: existing implementation verified; no additional production changes required
- 테스트: native attachment mutation/assets 14/14 and usecase unlink/detail 6/6 PASS; shared test reads linked document, Canvas, metadata and object bytes after reopen
- 문서: current test source index already matches the checked behavior
- 위험/다음: Phase 1 failure/cancel/recovery evidence is closed; Phase 2 begins with current document authoring/save contract review
