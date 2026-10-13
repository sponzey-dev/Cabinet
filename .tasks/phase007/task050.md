# 작업 050: topology lifecycle probe 수집기
Status: Completed

## 목표와 범위
- [x] 1k/5k/10k 각각 20회 session에서 resize 전후 stage·position·camera를 결정적으로 비교한다.
- [x] 모든 정상·실패 session을 dispose하고 종료 자원 수를 실제 snapshot에서 집계한다.
- 제외: Sigma/WebView 실제 adapter, query/layout 시간과 packaged 수동 검증.

## 검증
- [x] RED: module 부재로 lifecycle probe test가 실패함을 확인했다.
- [x] GREEN: session factory port를 사용하는 순수 async collector를 구현했다.
- [x] REFACTOR: 입력·snapshot·resource 검증을 순수 helper로 분리하고 재검증했다.
- [x] DOCS: 동작 계약 변경 없음. plan은 Task 049에서 collector 잔여를 이미 명시했다.
- [x] REVIEW: 외부 I/O·환경·UI 타입 의존이 없고 실패 session도 dispose함을 확인했다.

## 결과
- 변경: 60-session route/resize/resource 측정 collector와 fail-closed 입력 검증을 추가했다.
- 테스트: collector/scale 7/7, desktop asset build, diff check PASS.
- 문서: Not required; 공개 제품 동작과 아키텍처 계약은 바뀌지 않았다.
- 위험/다음: 실제 Sigma/WebView session adapter와 현재 source의 측정 evidence가 남았다.
