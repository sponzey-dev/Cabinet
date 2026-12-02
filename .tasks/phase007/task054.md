# 작업 054: packaged scale evidence provenance
Status: Completed

## 목표와 범위
- [x] scale report가 packaged macOS WebView의 measured 결과만 허용하게 한다.
- [x] current source와 app artifact fingerprint가 모두 일치해야 통과하게 한다.
- 제외: WebView collector 실행과 evidence 파일 생성.

## 검증
- [x] RED: simulated/stale report가 통과해 6개 중 1개 실패함을 확인했다.
- [x] GREEN: immutable provenance field와 stable finding ID를 구현했다.
- [x] REFACTOR: source/app fingerprint 형식 검증을 공통 helper로 정리했다.
- [x] DOCS: `.tasks/plan.md`에 packaged-only evidence 규칙을 기록했다.
- [x] REVIEW: fixture 수치만으로 release gate를 우회할 수 없음을 확인했다.

## 결과
- 변경: packaged runtime/measured mode/current source+app fingerprint gate를 추가했다.
- 테스트: scale/profile/packaged evidence 14/14, desktop asset build, diff check PASS.
- 문서: `.tasks/plan.md` current assessment와 Phase 9 규칙을 동기화했다.
- 위험/다음: packaged WebView collector 실행과 current report 생성이 남았다.
