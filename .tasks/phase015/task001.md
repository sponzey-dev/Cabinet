# 작업 001: 삭제 후 이력·공유 첨부 보존 검증
Status: Pending

## 목표와 범위
- [ ] 현 source에서 기존 expected-version conflict, delete recovery/retry, restart current/history, projection 및 desktop presentation tests를 실행해 실제 baseline을 기록한다.
- [ ] 두 문서가 같은 asset을 참조할 때 한 문서의 current 삭제가 다른 문서 association/원본 bytes·metadata 또는 삭제 문서의 version history를 제거하지 않음을 native runtime fixture로 검증하고, 실패하면 최소 수정한다.
- 제외: 앱 화면 redesign, version history purge, asset 원본 삭제 정책 변경, 사용자의 실제 app-data, packaged smoke 확장(후속 task).

## 방법 선택
- 현재 순간: source에는 delete usecase, expected-version mutation guard, event fan-out retry와 삭제 후 history/pointer 테스트가 있으나 asset association survival은 통합 delete 테스트에서 미확인이다.
- 대상 언어·실행 단위: Rust integration test, cabinet-desktop-shell의 DesktopDocumentMutationRuntime 및 기존 local asset/document adapters.
- 지배적 위험: current document 삭제를 history purge 또는 shared asset 원본 정리와 결합해 다른 살아 있는 문서를 손상하는 것.
- 선택한 방법론·패턴: 기존 focused tests baseline; asset-sharing deletion regression을 RED로 작성; 최소 adapter/runtime correction만 수행; TDD/Tidy First.
- 검증 근거·종료 기준: focused usecase/delete mutation/projection tests와 신규 shared-asset delete regression이 pass하고 restart readback에서 deleted current absent, history retained, surviving association+bytes retained가 관찰된다.

## 검증
- [ ] RED 또는 BASELINE: focused Rust/desktop tests를 current source에서 실행하고 missing behavior를 재현한다.
- [ ] GREEN: 공유 asset+history survival assertion을 통과시키는 최소 변경.
- [ ] REFACTOR: Not required unless the fix exposes local duplication; any cleanup is separated and retested.
- [ ] DOCS: changed Tauri test source index and code-adjacent contract docs only if test/source responsibility or boundary changes.
- [ ] REVIEW: exact expected-version, event/pointer order, storage ownership, privacy, temp-root isolation 및 targeted diff 확인.

## 결과
- 변경: Pending
- 테스트: Not run
- 문서: Pending
- 위험/다음: Existing source-level delete tests may already pass; no defect is assumed until the focused regression shows it.

