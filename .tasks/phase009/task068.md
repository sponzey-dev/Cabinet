# 작업 068: P1 승인된 라이선스 호환성 기록
Status: Completed

## 목표와 범위
- [x] approved GPLv3/별도 서면 commercial policy를 typed candidate compatibility record로 고정한다.
- [x] actual candidate decision assembly가 caller-supplied compatibility boolean 대신 이 record를 요구하게 한다.
- 제외: 상용 계약서 작성, dependency/composition 제거, network deployment.

## 방법 선택
- 현재 순간: task067이 배포 정책을 정렬했지만 hard-gate derivation은 임의 boolean으로 license compatibility를 받는다.
- 대상 언어·실행 단위: feature-gated platform candidate decision contract and focused integration test.
- 지배적 위험: 테스트의 `true` literal이 저작권자 정책이나 candidate license evidence를 대신하는 것.
- 선택한 방법론·패턴: RED compile contract; pure typed record maps each fixed candidate's audited dependency-license family to both approved distribution paths.
- 검증 근거·종료 기준: decision assembly cannot receive a bare boolean and FTS5/Tantivy records explicitly pass both GPL and separate-commercial paths with Rust compatibility.

## 검증
- [x] RED: missing `p1_candidate_license_compatibility` import failed to compile.
- [x] GREEN: candidate-bound record replaces the boolean at both derivation entry points.
- [x] REFACTOR: matching-engine check keeps the gate fail-closed.
- [x] DOCS: platform source index and P1 decision record synchronized.
- [x] REVIEW: no third-party license or commercial agreement is inferred beyond the approved policy.

## 결과
- 변경: typed dual-license compatibility record and derived hard-gate wiring.
- 테스트: RED compile failure; focused record test and `cargo check --locked --offline -p cabinet-platform --features p1-candidates` -> PASS. Workspace-wide `cargo fmt --check` remains blocked by pre-existing unrelated formatting drift.
- 문서: `crates/cabinet-platform/src/source.md` synchronized.
- 위험/다음: same-fingerprint actual decision and selected-composition cleanup.
