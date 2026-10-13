# 작업 002: 원본 삭제 command와 fail-closed 재시도
Status: Completed

## 목표와 범위
- [x] command를 public usecase로 연결하고 no-write guards, reservation-first 순서와 absence readback을 검증한다.
- [x] side-effect/journal/readback 실패는 같은 operation/checkpoint의 RecoveryRequired로 재개하며 완료 replay는 추가 write를 하지 않는다.
- 제외: 실제 local adapter, Tauri/UI, package.

## 방법 선택
- 현재 순간: phase021 task010이 남긴 source와 네 guard tests가 있으나 lib module 미등록으로 컴파일 실패한다.
- 대상 언어·실행 단위: Rust cabinet-usecases, Domain lifecycle 및 fake ports.
- 지배적 위험: journal write 실패 뒤 checkpoint 건너뜀, incomplete read 또는 stale retry의 파괴적 write.
- 선택한 방법론·패턴: 기존 RED 재현을 사용한 TDD, 순수 상태 전이와 durable compare-and-replace.
- 검증 근거·종료 기준: delete_original_asset_tests의 guard/order/replay/fault/resume/readback matrix, 관련 preview/lifecycle/port 회귀 PASS.

## 검증
- [x] RED: current baseline가 missing module로 실패했다.
- [x] GREEN: command 17/17 PASS; behavioral RED 3개가 journal uncertainty, retry version drift, finalization readback을 재현했다.
- [x] REFACTOR: write success 전 메모리 checkpoint 전진 금지 및 미연결 helpers 제거; 집중 회귀 PASS.
- [x] DOCS: source index와 command/repository 계약, PROJECT 및 주요 상태 요약 동기화.
- [x] REVIEW: claim lifetime/immutable replay/static logging, core external-I/O 금지 검사, rustfmt/git diff --check PASS.

## 결과
- 변경: public command 연결, 예약 후 journal 오류를 RecoveryRequired로 전달, durable state 재로드, retry catalog/version 검증과 finalization 직전 absence readback 추가.
- 테스트: `cargo test -p cabinet-usecases --test delete_original_asset_tests --test preview_original_asset_deletion_tests --test asset_detail_unlink_tests --locked --offline` -> 17+3+6 PASS. Domain lifecycle/policy 8+1, Port repository/reference/claim/Search presence 2+2+2+1 PASS (총 42).
- 문서: command source/tests index, public command 및 repository ambiguous-write/completion contract, 주요 문서 상태 반영.
- 위험/다음: local durable reservation/claim/reference readers와 참여 writer 조립은 Phase 3에 남는다.
