# 작업 016: Desktop durable mutation refresh wiring
Status: Completed

## 목표와 범위
- [x] projection durable completion을 typed refresh request로 바꿔 root coordinator에 전달한다.
- [x] create/save/restore 및 asset association call-site가 정확한 cause를 전달한다.
- [x] 현재 route에 맞는 Global/Local/Home executor를 실행하고 unmount에서 dispose한다.
- 제외: document deletion command 신설, React 사용자 문구, 별도 surface cache

## 선행 결과
- Task 015는 injected executor와 revision coalescing을 제공한다.
- 현재 root는 visible route 하나만 직접 갱신하는 임시 callback을 사용한다.

## 검증
- [x] RED: root import/coordinator lifecycle/cause mapping/legacy callback 제거 wiring contract 실패 확인
- [x] GREEN: coordinator ref/executor와 synchronize call-site 최소 연결
- [x] REFACTOR: route 판정은 executor 경계에 모으고 duplicate global query를 방지
- [x] DOCS: Not required - 사용자 기능/문구 변화 없이 기존 freshness 목표 구현
- [x] REVIEW: durable Completed 이전 request 금지, dependency array와 unmount late result 확인

## 결과
- 변경: root coordinator lifecycle과 create/save/restore/asset durable cause wiring
- 테스트: desktop asset build PASS, Graph/projection/topology/route 회귀 136/136 PASS
- 문서: Not required
- 위험/다음: Global query가 아직 complete까지 자동 pagination하지 않는다.
