# 작업 018: Global Graph query performance gate
Status: Completed

## 목표와 범위
- [x] 1k current documents와 bounded multi-page completion의 반복 측정 fixture를 고정한다.
- [x] authoritative usecase page와 desktop merge completion의 p95 300ms gate를 검증한다.
- [x] 데이터 크기, sample 수, page 크기와 측정 경로를 테스트 출력에 명시한다.
- 제외: 5k/10k renderer evidence, filesystem micro-optimization, UI spinner

## 선행 결과
- Task 017은 controller가 authoritative complete까지 자동 순회한다.
- Rust usecase/snapshot adapter와 TypeScript merge에는 현재 Global 전용 p95 증거가 없다.

## 검증
- [x] BASELINE: deterministic 1k fixture에서 usecase/controller 측정 명령과 결과 확보
- [x] GREEN: nearest-rank p95가 300ms 미만이며 오류와 incomplete 결과가 0인지 검증
- [x] REFACTOR: benchmark helper가 production runtime이나 wall-clock 설정을 변경하지 않는지 확인
- [x] DOCS: Not required - Phase 9 evidence 문서에서 fingerprint와 함께 동기화 예정
- [x] REVIEW: benchmark가 fixture 생성 시간을 query latency에 섞지 않고 조건을 출력하는지 확인

## 결과
- 변경: Rust authoritative page와 TypeScript 10-page completion에 deterministic 1k document 성능 fixture를 추가했다.
- 테스트: Rust 5/5 PASS, p95 1.166ms. TypeScript 1/1 PASS, 10 pages p95 0.595ms. 두 경로 모두 300ms gate를 충족했다.
- 문서: Not required
- 위험/다음: 실제 filesystem cold-read와 5k/10k renderer 성능은 Phase 8에서 별도 검증한다. 다음은 공통 Graph load state와 Sigma 상호작용 경계의 production 연결이다.
