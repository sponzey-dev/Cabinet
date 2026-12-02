# 작업 056: packaged topology scale lifecycle profiles
Status: Completed

## 목표와 범위
- [x] 1k/5k/10k node와 정확히 2E edge를 가진 결정적 sanitized fixture를 생성한다.
- [x] fixture별 20회 packaged DOM session과 지정 viewport를 lifecycle collector로 실행한다.
- 제외: operation percentile, heap 측정과 Rust smoke stage.

## 검증
- [x] RED: packaged scale lifecycle module 부재로 test가 실패함을 확인했다.
- [x] GREEN: model cache와 packaged session factory를 연결했다.
- [x] REFACTOR: fixture 생성과 collector orchestration을 분리했다.
- [x] DOCS: 공개 동작 변경 없음. 주요 문서 동기화는 불필요하다.
- [x] REVIEW: fixture label/결과에 사용자 데이터·path·제품 ID가 없음을 확인했다.

## 결과
- 변경: deterministic 2E scale fixture와 60-session packaged lifecycle profile collector를 추가했다.
- 테스트: packaged scale/lifecycle 8/8, desktop asset build, diff check PASS.
- 문서: Not required; smoke fixture이며 공개 제품 동작은 바뀌지 않았다.
- 위험/다음: packaged scale stage, operation 측정과 current report가 남았다.
