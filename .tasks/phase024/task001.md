# 작업 001: 직접 Assets mutation guard 기준선 확정
Status: Completed

## 목표와 범위
- [x] 보관된 task004의 direct Assets link/unlink guard가 actual pending/conflict/corrupt 상태에서 no-write인지 현재 소스로 검증한다.
- [x] lease/error mapping 계약과 source index 및 제품 상태를 실제 결과로 정리한다.
- 제외: canonical revision coherence와 나머지 writer 조립은 다음 작업; UI/package 완료 주장 금지.

## 방법 선택
- 현재 순간: 기존 guard 및 RED 테스트가 소스에 있지만 phase023/task004 결과는 미확인이다. 실행 중인 이전 suite는 현재 process에 없다.
- 대상 언어·실행 단위: Rust cabinet-desktop-shell focused native Assets/attachment/import suites.
- 지배적 위험: 코드 존재를 검증으로 오인하거나 legacy association 변경을 current coherence 완료로 승격.
- 선택한 방법론·패턴: 기존 재현 테스트의 baseline/green 재검증, exact target scope와 caller-held lease 검토.
- 검증 근거·종료 기준: 3 focused suites PASS, direct guard 코드/source documentation 일치.

## 검증
- [x] BASELINE: 기존 native pending/conflict/corrupt/unrelated 테스트와 guard 소스 대조.
- [x] GREEN: native 3 suites 37/37 PASS.
- [x] REFACTOR: task-owned 신규 구간 공백만 정리; 동작 변경 없음, 재실행 불필요.
- [x] DOCS: native source/test index, PROJECT 검증 상태 및 계획 진행 상태.
- [x] REVIEW: lexical lease는 association readback/Graph handoff까지 유지; stable 오류와 경로 미노출, diff check.

## 결과
- 변경: 기존 guard 계약 검증 및 신규 구간 공백 정리; canonical coherence 완료 아님.
- 테스트: `cargo test -p cabinet-desktop-shell --test document_assets_runtime_tests --test document_attachment_mutation_runtime_tests --test asset_import_operation_runtime_tests --locked --offline` exit 0; 13/8/16 PASS.
- 문서: native source/test index 및 PROJECT 검증 상태, plan 진행 상태.
- 위험/다음: direct link/unlink는 아직 canonical revision/Ready marker coherence를 보장하지 않는다.
