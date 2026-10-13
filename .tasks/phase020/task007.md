# 작업 007: 첨부 연결 해제와 공유 Asset 원본 보호
Status: Completed

## 목표와 범위
- [x] 문서 연결 해제는 exact association/version을 guard하고 stale 입력에서 원본 bytes·metadata·다른 association을 변경하지 않는다.
- [x] shared asset은 다른 문서/Canvas 참조를 유지하고, last-reference unlink도 별도 원본 삭제 동작 없이 metadata 및 원본 bytes를 보존한다.
- [x] 같은 operation retry는 revision을 중복 생성하지 않으며 Graph projection은 현재 association과 재시작 후 일치한다.
- 포함: REQ-04 unlink, metadata reference-count gate, 문서·Canvas 공유 참조, asset search/Graph projection 후속 작업과 durable readback.
- 제외: 명시적 asset 원본 삭제 제품 동작(현재 별도 usecase/runtime/UI가 없음), preview/open presentation 재검증, OCR·외부 import, UI 재설계, 실제 사용자 자료·Keychain, package/RC·사람 GUI 인증.

## 방법 선택
- 현재 순간: Task 006 closed with current-source import evidence; Phase 4 still active. `asset_detail_unlink_tests.rs`, `mutate_document_attachments_tests.rs`, adapter/runtime indexes list unlink and reference owners.
- 대상 언어·실행 단위: Rust usecase/local adapters/Tauri mutation runtime over isolated synthetic documents, assets and Canvas references.
- 지배적 위험: unlink가 원본 삭제로 오해되거나 shared object가 유실됨, stale expected identity가 write를 허용함, association과 Graph projection이 어긋남.
- 선택한 방법론·패턴: inspect authoritative current association/reference owners and existing test identities first; uncovered behavior uses RED→GREEN→REFACTOR. Keep tidy-only changes separate.
- 검증 근거·종료 기준: stale no-write, zero/one/multiple references, Canvas ownership, exact object bytes, Graph projection, same-operation retry and restart readback; update owning indexes and PROJECT REQ-04 without claiming a package receipt. Explicit original deletion remains a separate unimplemented lifecycle and is not inferred from unlink.

## 검증
- [x] BASELINE: usecase/adapter/Tauri ownership, tests and failure/retry boundaries inspected.
- [x] GREEN: focused usecase 13/13, adapter 13/13, Tauri unlink/association 15/15, desktop asset lifecycle 52/52. The zero-reference runtime contract was strengthened to assert original bytes remain after unlink and restart, then rerun 1/1.
- [x] REFACTOR: no behavior-preserving cleanup was required; no production behavior changed.
- [x] DOCS: owning source indexes and PROJECT REQ-04 synchronized.
- [x] REVIEW: unlink changes association only; original deletion is separate and unimplemented, not silently coupled to unlink. Stale/shared references preserve canonical data; `git diff --check` is recorded in active state.

## 결과
- 변경: 2026-10-02 current-source unlink behavior는 green. Zero-reference unlink 뒤 metadata와 synthetic object bytes가 재시작 뒤에도 남는 native regression assertion 추가. Product behavior 변경 없음.
- 테스트: unique focused cases 93/93 passed — usecase 13, adapter 13, Tauri 15, desktop TypeScript 52. 강화된 zero-reference test 재실행 1/1 passed (위 15개 안에 포함).
- 문서: usecase/adapter/Tauri test source indexes와 PROJECT REQ-04 동기화. 현재 패키지 receipt 없음.
- 위험/다음: 명시적 원본 삭제는 별도 user-facing lifecycle/usecase로 구현돼 있지 않으며 unlink는 이를 대신하지 않는다. Task 008에서 preview/open readback과 safe presentation 경계를 검증한다.
