# 작업 008: Asset 미리보기와 외부 열기 경계
Status: Completed

## 목표와 범위
- [x] 미리보기는 요청한 stable asset identity에 해당하는 현재 metadata/object만 bounded readback하고, unsupported/missing/corrupt 상태를 명시적으로 반환한다.
- [x] 외부 열기는 선택된 asset capability와 시스템 opener 경계만 사용하며 path, raw bytes 또는 내부 storage locator를 UI/응답에 노출하지 않는다.
- [x] 닫기·선택 전환·필터 변경 중 늦게 도착한 preview 응답이 다른 asset 선택이나 문서 inline preview를 되살리지 않는다.
- 포함: REQ-04 asset preview/open usecases, local adapters, Tauri runtime/transport, desktop state/presentation contracts.
- 제외: CSS/layout 재설계, 새로운 preview 포맷/OCR, 명시적 asset 원본 삭제, 외부 서비스, 실제 사용자 파일·Keychain, package/RC·사람 GUI 인증.

## 방법 선택
- 현재 순간: Task 006/007 current-source import/unlink checks are closed; Phase 4 remains active. Owning indexes are usecase `source.md`, adapter `source.md`, Tauri shell and native test `source.md`, desktop source and test indexes.
- 대상 언어·실행 단위: Rust usecase/local adapter/Tauri boundary and TypeScript desktop controller/presenter with synthetic image/text/pdf inputs.
- 지배적 위험: wrong-identity/stale readback, oversized payload, sensitive path/bytes leakage, unsafe external open, unsupported formats presented as usable previews.
- 선택한 방법론·패턴: compare current code/tests with exact source identities; only uncovered contract gaps receive RED→GREEN→REFACTOR. Keep presentation cleanup separate from behavior changes.
- 검증 근거·종료 기준: matching identity, bounded payload, unavailable/unsupported/corrupt errors, stale completion safety, path-free IPC and external opener isolation; synchronize owning indexes and PROJECT REQ-04, without claiming package certification.

## 검증
- [x] BASELINE: preview/open usecases, local storage/opener adapters, Tauri command/runtime and desktop state owners inspected.
- [x] GREEN: usecase 5/5, adapter 4/4, Tauri asset runtime 9/9, desktop preview/presentation 90/90 passed.
- [x] REFACTOR: no behavior-preserving cleanup was required; no production behavior changed.
- [x] DOCS: owning usecase/adapter/Tauri test indexes and PROJECT REQ-04 synchronized.
- [x] REVIEW: path/storage locators remain private, current identity is exact, responses are bounded, late readbacks cannot resurrect stale selection; `git diff --check` is recorded in active state.

## 결과
- 변경: 기존 preview/open behavior는 green. Native Tauri suite에 bounded preview success/error와 path-free DTO regression 2개 추가. Product behavior 변경 없음.
- 테스트: 2026-10-02 current-source: usecase 5/5, adapter 4/4, Tauri 9/9, desktop TypeScript 90/90 — 108/108.
- 문서: usecase/adapter/Tauri test source indexes와 PROJECT REQ-04 동기화. Actual built CSS inspector geometry test도 headless Chromium에서 통과. 새 package receipt는 없음.
- 위험/다음: explicit physical asset deletion은 이 범위 밖이며 현재 별도 product lifecycle이 없다. Phase 4 첨부 기본 lifecycle source verification은 완료; 다음 Phase 5 Graph/Canvas currentness와 persistence를 확인한다.
