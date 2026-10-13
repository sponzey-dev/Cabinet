# 작업 006: 첨부 선택·import와 내구성 있는 연결
Status: Completed

## 목표와 범위
- [x] File selection은 경로를 public DTO로 드러내지 않고 cancel/unsafe source를 no-write 결과로 끝낸다.
- [x] `Selected → Validating → Staging → Storing → Associating → Completed`가 asset bytes, metadata, document association을 분리해 기록하며 stale document guard는 association 전에 실패한다.
- [x] 중복 operation replay, durable 경계 실패, runtime/process restart 뒤에도 같은 operation이 metadata·association을 중복 생성하지 않고 완료되거나 명시적 recovery 상태로 남는다. Staged bytes는 취소/실패 시 정리하고, content-addressed object는 공유 가능하므로 association 실패 compensation이 원본을 삭제하지 않는다.
- [x] 완료된 association은 required Graph/search handoff와 asset/current/history readback에서 같은 identity를 가리킨다.
- 포함: REQ-04 asset import/select, staging/object/metadata publish, expected-current attachment commit, idempotency·failure/recovery.
- 제외: unlink/asset removal(다음 Task), preview/open presentation, OCR·external imports, Graph/Search 전체 기능, 실제 user files/profile·Keychain, package/RC·사람 GUI 인증.

## 방법 선택
- 현재 순간: Phase 3 confirmed current/history/delete authority; Phase 4 source index lists selection, durable import operation, asset catalog/object, attachment mutation and recovery owners.
- 대상 언어·실행 단위: Rust usecase/local adapters/Tauri import runtime with isolated synthetic source files and temp stores; no normal app-data.
- 지배적 위험: import cancellation/failure leaks staged bytes or metadata, stale guards create association, or retry duplicates asset/revision/projection work.
- 선택한 방법론·패턴: existing green evidence는 current test/source identity와 비교해 필요한 것만 실행; uncovered behavior follows failing regression → minimal fix → refactor, with no UI restyling.
- 검증 근거·종료 기준: safe selection, size/handle validation, cancellation cleanup, stale no-write, durable object/metadata association, same-operation replay/restart and projection handoff; owning indexes and PROJECT REQ-04 are synchronized.

## 검증
- [x] BASELINE: usecase/adapter/Tauri source indexes, import state transitions, current test identities and crash boundaries inspected.
- [x] GREEN: focused import/staging/recovery usecase, adapter and Tauri suites; current-source restart evidence where owned.
- [x] REFACTOR: no behavior-preserving cleanup was required; no production behavior changed.
- [x] DOCS: owning source indexes and PROJECT REQ-04 synchronized; README/ROADMAP/SCHEDULE unchanged because Phase 4 remains active.
- [x] REVIEW: no path/body/bytes leakage, no stale writes, idempotent retry/restart; content-addressed shared object is not removed during association compensation. Final `git diff --check` is recorded in the active state after this task.

## 결과
- 변경: 기존 import behavior는 green이었고 신규 native Tauri inline-image import 회귀 테스트 1개 추가. Product behavior 변경 없음.
- 테스트: domain 8/8; usecase staging/recovery/import 15/15; adapter durable-operation/source 11/11; Tauri selection/operation 18/18; desktop transport 16/16 — 총 68/68.
- 문서: `PROJECT.md` REQ-04와 usecase/adapter/Tauri source indexes를 현재 source 기준으로 갱신. 새 package receipt는 없음.
- 위험/다음: 각 테스트는 synthetic input/temp store 및 현재 소스 기준이며 package·실사용 파일 인증이 아니다. Task007에서 unlink/asset removal과 공유 document/Canvas reference 보존을 검증한다.
