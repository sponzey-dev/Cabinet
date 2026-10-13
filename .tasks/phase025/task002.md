# 작업 002: Native import cancel의 staging mutation authority
Status: Completed

## 목표와 범위
- [x] 취소가 common workspace claim을 실제로 보유한 뒤 operation/staging을 변경한다.
- [x] busy claim은 staging bytes와 operation을 보존하고 해제 후 동일 요청으로 취소/terminal replay가 가능하다.
- 제외: 다른 current/restore writers, 원본 삭제 runtime/Assets/package.

## 방법 선택
- 현재 순간: Native cancel은 same-root common lease 안에서 staging/journal 변경; actual busy/corrupt namespace no-write와 재개/replay 검증 완료.
- 대상 언어·실행 단위: Rust Tauri Native cancellation과 actual temporary staging/journal.
- 지배적 위험: 준비/게시 중 다른 취소가 파일 삭제와 operation 상태 변경을 수행.
- 선택한 방법론·패턴: actual OS lease 경합 TDD; same-root common authority를 UI boundary에서 명시적으로 조립.
- 검증 근거·종료 기준: busy cancel no-write, lease 해제 후 same operation cancel와 terminal replay; native import/첨부 영향 회귀.

## 검증
- [x] RED: 실제 claim 충돌에도 취소가 성공/상태 변경; targeted exit101 재현.
- [x] GREEN: lease 적용 후 targeted1 PASS; import23/assets16/attachment13/migration9 =61 PASS(exit0).
- [x] REFACTOR: Not required: 작은 composition wrapper만 추가, helper 추출/공통 usecase 동작 변경 없음. 추가 fixture parent 누락을 수정 후 전체 영향 회귀.
- [x] DOCS: public cancel/staging ownership 및 source3개/주요5개/plan 동기화.
- [x] REVIEW: empty root 거부·validated workspace·claim-before-repository·lexical lease; staged-only empty scope는 false-zero 참조 추정이 아님.

## 결과
- 변경: Native cancel same-root common authority와 path-free typed guard 오류, 원본/metadata/association 변경 없음.
- 테스트: native 4 suites61/61 PASS; cabinet-import-cancel-final.UWW7NakAhl. task001 usecase579는 선행 공유 계약 근거이며 이번 Native-only 동작에서 다시 실행하지 않음.
- 문서: public2/source3/주요5개/plan; targeted diff --check PASS.
- 위험/다음: staged-only cleanup은 원본/metadata/association 제거가 아니다. 전체 participating writer/삭제 기능 완료로 혼동하지 않는다.
