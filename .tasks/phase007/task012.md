# 작업 012: Graph load and refresh state machine
Status: Completed

## 목표와 범위
- [x] global/local/home이 공유할 framework-independent `GraphLoadState`와 event/transition을 정의한다.
- [x] complete, next page, snapshot change, capacity, refresh failure, retry, dispose 전이를 명시한다.
- [x] failure와 restart가 마지막 verified graph 보존 여부를 command로 표현한다.
- 제외: mutation 발행 port, React/Tauri wiring, 사용자 문구

## 선행 결과
- Task 011은 authoritative page의 complete/source revision과 revision-safe merge를 검증한다.
- 기존 controller surface state는 pagination/refresh lifecycle을 명시적으로 구분하지 않는다.

## 검증
- [x] RED: 정상 완료, snapshot restart, incomplete capacity, stale refresh, retry, dispose 및 late event 무시 테스트
- [x] GREEN: 순수 state/event/transition result와 stable error code 최소 구현
- [x] REFACTOR: React/Sigma/Tauri import가 없는지 확인하고 중복 transition을 table/policy로 정리
- [x] DOCS: Not required - 내부 application 계약이며 기준 문서 목표와 일치
- [x] REVIEW: boolean flag 조합, I/O, 설정 조회, 사용자-facing 내부 ID가 없는지 확인

## 결과
- 변경: generation 기반 Graph load/refresh pure transition과 실행 command 추가
- 테스트: Graph/topology TypeScript 회귀 86/86 PASS
- 문서: Not required
- 위험/다음: mutation 결과를 상태머신 입력으로 바꾸는 typed refresh 계약이 필요하다.
