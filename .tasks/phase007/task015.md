# 작업 015: Graph refresh coordinator
Status: Completed

## 목표와 범위
- [x] injected executor를 통해 Global, Local, Home refresh 결정을 실행한다.
- [x] 연속 요청을 coalesce하고 stale generation 완료가 최신 queue를 제거하지 못하게 한다.
- [x] 실패 결과가 stable code/retryability와 last verified graph 보존 명령을 반환한다.
- 제외: desktop_entry mutation call-site, React state 문구, Tauri 구현

## 선행 결과
- Task 013은 immutable refresh queue와 target decision을 제공한다.
- Task 014는 projection 완료 뒤 durable source revision을 반환한다.

## 검증
- [x] RED: 세 surface 실행, same revision dedupe, in-flight newer request, failure, dispose 테스트
- [x] GREEN: injected executor 기반 coordinator 최소 구현
- [x] REFACTOR: queue policy를 복제하지 않고 framework 및 environment 의존을 제거
- [x] DOCS: Not required - application orchestration 내부 계약
- [x] REVIEW: request의 revision/document identity가 오류 메시지나 로그에 노출되지 않는지 확인

## 결과
- 변경: coalesced executor coordinator, stale completion guard, safe failure와 dispose 추가
- 테스트: projection/Graph/topology 회귀 114/114 PASS
- 문서: Not required
- 위험/다음: desktop composition root와 durable mutation call-site 연결이 필요하다.
