# 작업 045: Graph 생성 시각 DTO 전파
Status: Completed

## 목표와 범위
- [x] Global/Local native Graph의 document node가 current projection의 optional 최초 생성 시각을 반환한다.
- [x] desktop transport가 positive safe integer 또는 absent만 수용하고 client-core 계약으로 전달한다.
- [x] 공통 Graph presenter가 생성 시각을 보존하되 화면 label/accessibility text에는 노출하지 않는다.
- 제외: timeline 상태머신, visibility animation과 legacy backfill.

## 검증
- [x] RED: global/local transport가 생성 시각을 버리고 invalid 값을 수용하며 presenter가 값을 보존하지 않는 실패를 확인했다.
- [x] GREEN: native DTO와 TypeScript 계약의 최소 변경으로 Rust 12개, TypeScript 16개 집중 테스트를 통과시켰다.
- [x] REFACTOR: optional timestamp 검증을 공통 validator로 추출하고 같은 테스트와 desktop asset build를 재실행했다.
- [x] DOCS: 별도 사용자 기능은 없으며 기존 PROJECT.md authority 계약이 Graph 전파까지 명시함을 확인했다.
- [x] REVIEW: version history scan, 내부 ID/경로 노출, non-document timestamp 추정이 없음을 확인했다.

## 결과
- 변경: native Global/Local document node DTO, client-core, transport와 presenter에 optional 최초 생성 시각을 전파했다.
- 테스트: Rust Global 7/7, Local 5/5 PASS; TypeScript 16/16 PASS; desktop asset build와 diff check PASS.
- 문서: 기존 PROJECT.md의 current projection 생성 시각 authority 계약을 재검증했다.
- 위험/다음: legacy unknown node는 시각을 추정하지 말고 timeline의 명시적 baseline 정책으로 처리해야 한다.
