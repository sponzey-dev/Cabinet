# 작업 044: 불변 문서 생성 시각 projection
Status: Completed

## 목표와 범위
- [x] current document record가 검증된 최초 생성 시각을 선택적으로 보유하고 local metadata에 영속화한다.
- [x] revision 1 projection은 version 생성 시각을 채우고 이후 revision은 기존 최초 생성 시각을 보존한다.
- [x] legacy metadata는 생성 시각 unknown으로 읽고 임의의 파일/현재 시각으로 보정하지 않는다.
- 제외: Graph DTO 전파, time-lapse controller와 UI.

## 검증
- [x] RED: 새 record API 부재로 ports 테스트 컴파일 실패를 확인했다.
- [x] GREEN: ports 5, usecases 5, adapters 10개 집중 테스트를 통과시켰다.
- [x] REFACTOR: optional metadata parser/merge helper를 정리하고 rustfmt와 같은 테스트를 재실행했다.
- [x] DOCS: PROJECT.md 불변식과 plan 구현 증거를 동기화했다.
- [x] REVIEW: 내부 ID/경로 노출, 숨겨진 시각 조회와 계층 역전이 없음을 확인했다.

## 결과
- 변경: current record optional 생성 시각, local 영속/legacy read, projection 불변 보존.
- 테스트: ports 5, usecases 5, adapters 10 PASS; Rust workspace test summary 356 PASS/0 FAIL; rustfmt/diff check PASS.
- 문서: PROJECT.md, .tasks/plan.md 동기화.
- 위험/다음: legacy unknown은 유지된다. Graph node output과 desktop transport를 다음 작업에서 연결한다.
