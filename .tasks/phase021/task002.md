# 작업 002: D1 현재 참조 삭제 guard 도메인 계약
Status: Completed

## 목표와 범위
- [x] 삭제 허용은 current Document 참조 수와 current Canvas 참조 수가 모두 0일 때만 참임을 pure domain API로 표현한다.
- [x] 과거 version 참조를 이 eligibility value에 포함하지 않고, query/error/lock 책임을 domain 밖에 둔다.
- 제외: repository query, mutation locks, physical deletion, runtime/UI.

## 방법 선택
- 현재 순간: D1은 확정됐다. Document current attachment는 canonical revision에서 파생되고 Canvas current record는 archived 상태에서도 asset node를 보존한다.
- 대상 언어·실행 단위: Rust domain crate, `cabinet-domain` asset values와 독립 integration tests.
- 지배적 위험: 과거 version과 current references를 혼동하거나 domain에 storage/runtime state를 새는 것.
- 선택한 방법론·패턴: 실패하는 pure domain contract test → immutable count value → 정리/회귀; no I/O.
- 검증 근거·종료 기준: zero/Document-only/Canvas-only/both reference cases deterministically map to deletion eligibility; layer/source index checks pass.

## 검증
- [x] RED: `cargo test -p cabinet-domain --test asset_deletion_policy_tests`가 새 타입 부재를 `E0432`로 드러냄.
- [x] GREEN: focused domain contract test 통과.
- [x] REFACTOR: pure immutable count value만 추가; 추가 정리 없음.
- [x] DOCS: domain `source.md`, state/context, this task.
- [x] REVIEW: public contract documents current-only scope; no repository/framework dependencies or history-count input.

## 결과
- 변경: `CurrentAssetReferenceCounts`와 네 가지 참조 조합 eligibility test를 추가했다. history count 및 I/O 책임은 Domain에 넣지 않았다.
- 테스트: RED `cargo test -p cabinet-domain --test asset_deletion_policy_tests` — expected compile failure (`CurrentAssetReferenceCounts` absent). GREEN same target — 1/1 PASS. 회귀 `asset_tests` 3/3, `asset_lifecycle_tests` 2/2 PASS. `rustfmt --edition 2024 --check ...` PASS.
- 문서: `crates/cabinet-domain/src/source.md`에 value와 계약 test 책임을 기록했다.
- 위험/다음: 실제 current reference query completeness/error와 shared mutation claim은 다음 계약 작업 및 후속 구현에서 다룬다.
