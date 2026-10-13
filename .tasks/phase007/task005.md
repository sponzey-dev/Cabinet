# 작업 005: Workspace Graph snapshot port
Status: Completed

## 목표와 범위
- [x] workspace graph snapshot identity를 열고 두 catalog를 같은 snapshot에서 읽는 port를 정의한다.
- [x] session 종료 전 snapshot validity를 다시 검증할 수 있는 명시적 결과를 정의한다.
- 제외: durable adapter, global graph usecase 교체, transport/UI

## 선행 결과
- Task 004에서 독립 document/relation cursor와 revision guard의 pure session을 완료했다.
- 기존 두 reader는 같은 cursor를 공유하며 atomic revision 범위를 표현하지 못한다.

## 검증
- [x] RED: fake port로 open/read/verify가 대체 가능하고 잘못된 snapshot identity가 거부되는 테스트의 예상 실패 확인
- [x] GREEN: ports 계층의 snapshot value, page request와 port/error 계약 최소 구현
- [x] REFACTOR: port가 concrete adapter, filesystem, DB 또는 UI 타입을 import하지 않는지 확인
- [x] DOCS: Not required - 외부 동작을 아직 변경하지 않음
- [x] REVIEW: snapshot identity는 opaque하며 log/display DTO가 아닌 usecase input으로만 전달 가능한지 확인

## 결과
- 변경: opaque snapshot value와 open/list-documents/list-relations/verify port를 추가했다.
- 테스트: unresolved import RED 확인 후 snapshot contract 2개와 graph projection 회귀 1개 통과
- 문서: Not required
- 위험/다음: durable adapter는 아직 없다. 다음 작업은 새 port를 소비하는 authoritative page usecase다.
