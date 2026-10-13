# 작업 072: Graph preference 시작 복원 동기화
Status: Completed

## 목표와 범위
- [x] 앱 시작 시 저장된 Global/Local query preference를 첫 graph query에 적용한다.
- [x] preference load와 초기 Home query의 완료 순서가 바뀌어도 저장 필터가 기본값으로 되돌아가지 않게 한다.
- 제외: preference schema 변경, 새 설정, node pin 영속화.

## 검증
- [x] RED: preference load 완료가 authoritative query 재실행으로 이어져야 한다는 composition 계약 테스트를 추가하고 실패를 확인했다.
- [x] GREEN: loaded/defaulted preference를 query patch로 명시해 mode별 graph를 다시 조회한다.
- [x] REFACTOR: preference/controller 35/35와 desktop 전체 925/925 회귀를 통과시켰다.
- [x] DOCS: 기존 재시작 복원 계약의 결함 수정이므로 최종 gate 문서에 증거를 반영한다.
- [x] REVIEW: release 앱 재시작 후 Global `첨부 포함`이 활성화되고 10-node graph가 복원됨을 확인했다.

## 결과
- 변경: preference load/default 완료가 저장 mode의 query patch를 사용해 authoritative graph query를 다시 실행한다.
- 테스트: RED 확인, focused 2/2, module 35/35, desktop 925/925, asset/release build PASS, release restart PASS.
- 문서: 최종 gate 문서 동기화 대상으로 기록했다.
- 위험/다음: task070 최종 문서·전체 gate를 완료한다.
