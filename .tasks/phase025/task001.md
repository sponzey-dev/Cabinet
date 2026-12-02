# 작업 001: startup import cleanup authority 검증과 완결
Status: Completed

## 목표와 범위
- [x] common lease 아래 authoritative reload/target 검사와 complete current 참조 검증.
- [x] reservation/claim collision/unknown은 metadata와 intent를 보존하고 해제 후 재개.
- 제외: 다른 current writers, 실제 삭제 runtime/Assets/package.

## 방법 선택
- 현재 순간: phase024/task005 RED 승계 후 core 18/native 60 및 공유 package 579 통과.
- 대상 언어·실행 단위: Rust recovery usecase와 native startup temporary storage.
- 지배적 위험: 삭제 예약 metadata 제거 또는 archived Canvas 참조 metadata 유실.
- 선택한 방법론·패턴: 보관된 재현 RED 승계, authority/reload/complete reference ports, focused 및 공유 계약 회귀.
- 검증 근거·종료 기준: core recovery/guard, native import suite와 usecase package 통과, no-write/lease/retry 리뷰.

## 검증
- [x] RED: phase024/task005 startup reserved metadata removal exit 101 기록 승계.
- [x] GREEN: core recovery 10/guard 8, native import/assets/attachment/migration 60 PASS.
- [x] REFACTOR: unused association fake 제거·task 소유 snippet format; 공유 package 579 PASS(exit 0).
- [x] DOCS: source/public 계약과 주요 5개 문서 startup focused/전체 미완료 범위 동기화.
- [x] REVIEW: reload와 complete read/cleanup/CAS까지 동일 lexical lease; no false zero·pending app-start·opaque 오류 확인.

## 결과
- 변경: recovery mandatory claim/deletion journal/current reader DI와 동일 root native 조립; bounded deferred result 계약.
- 테스트: core focused 18/18, native 4 suites 60/60 및 `cargo test -p cabinet-usecases --locked --offline --jobs 2` 579/579 PASS(exit 0, 137 result summaries incl. doc/unit, ignored 0); session88527 최종 종료 확인. 로그는 state 이전 기록의 cabinet-recovery-usecases-all.eiRtym3XoX.
- 문서: 주요 5개/plan/source 3개 및 public constructor 계약 동기화. source index path 119/5/42 검증과 targeted diff --check PASS.
- 위험/다음: Native cancel은 staging/journal을 common claim 없이 쓰므로 publish와 경합 가능; 다음 작은 참여 task로 보호한다. restore startup/current writers와 전체 삭제/UI/package는 미완료.
