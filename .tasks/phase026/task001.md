# 작업 001: 승계 restore startup 계약 완결
Status: Completed

## 목표와 범위
- [x] phase025/task003 부분 구현을 재검증해 claimed/pending/committed 복구의 Root→Doc·exact reload·전체 old/new scope를 완결한다.
- [x] required asset 누락/예약/잠금 충돌은 no-write 유예하고, derived handoff와 재시도도 같은 authority를 유지한다.
- 제외: normal current/restore writer, Canvas/Search/backup writer, 삭제 runtime/Assets/package.

## 방법 선택
- 현재 순간: 승계 코드에 lease/reload/scope/preflight/handoff가 존재한다. 이전 실행 handle46750은 실제 terminal이며 availability4/restore6/recovery9, 총19 PASS다.
- 대상 언어·실행 단위: Rust local recovery adapter, journal/Doc lock, Native startup composition, synthetic integration.
- 지배적 위험: 부분 복구의 scope 누락·원본 없는 재연결·삭제 current 재노출·handoff 밖 lease 해제.
- 선택한 방법론·패턴: 기존 actual claim/missing-original RED 승계, 부족한 경계 characterization와 invalid bootstrap RED, borrowed authority.
- 검증 근거·종료 기준: 모든 journal stage 충돌/유예·handoff 실패/retry·current absence·required bytes를 actual 저장소로 검증하고 shared adapter/Native 영향 회귀와 문서를 동기화한다.

## 검증
- [x] BASELINE: 승계 RED와 terminal GREEN19 확인; source/기록 불일치를 완료로 간주하지 않음.
- [x] RED/GREEN: empty success RED(exit101)→InvalidPolicy; focused21 및 최종 예약 fixture 포함 adapter467/Native29 PASS.
- [x] REFACTOR: task-owned recovery 파일/test 포맷·module/public 계약 정리 후 shared 회귀 통과.
- [x] DOCS: recovery/public/source indexes3·주요5개·plan/context/state; index path 및 주요 문서 링크 PASS.
- [x] REVIEW: scoped lease/reload·physical+version/preimage·required bytes·newer/deleted current·handoff; diff/check·경계·필수 회귀 PASS.

## 결과
- 변경: 빈 app root/limit 거부, claimed/committed Root·Doc 충돌, legacy missing/corrupt preimage와 required bytes 유예, derived handoff 실패/retry 검증 추가.
- 테스트: focused21 및 Native29 PASS(exit0). `cargo test -p cabinet-adapters --locked --offline --jobs 2` PASS(exit0): 467 passed/0 failed/1 ignored(부모 subprocess가 실행하는 workspace_claim_child), 108 summaries/no warnings. 로그 cabinet-restore-startup-adapters-all.v2DynpN4jQ; session77550 terminal.
- 문서: module/public·source indexes3·주요5개·plan/context/state; path/link·diff-check PASS. package certification 아님.
- 위험/다음: 현재 task 완료와 전체 Phase 완료를 구분; normal writer·전체 삭제는 남음.
