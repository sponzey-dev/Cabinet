# 작업 020: Sigma transient interaction event bridge
Status: Completed

## 목표와 범위
- [x] Sigma node enter/leave를 공통 hover event로 변환한다.
- [x] right-click node를 safe context request로 변환한다.
- [x] stage click을 background activation으로 변환한다.
- 제외: drag threshold, keyboard command, context UI

## 선행 결과
- Task 001의 renderer contract에는 필요한 event가 있으나 Sigma adapter는 selection/activation/camera/position만 방출한다.
- authoritative delete는 revision pointer 생명주기 설계가 없어 별도 후속 작업으로 유지한다.

## 검증
- [x] RED: fake Sigma runtime의 hover/context/background callback이 adapter event로 전달되지 않는다.
- [x] GREEN: vendor event를 internal key와 finite point만 가진 공통 event로 매핑한다.
- [x] REFACTOR: vendor payload type이 renderer port와 orchestrator 밖으로 누출되지 않는다.
- [x] DOCS: Not required - 계획에 이미 interaction contract가 정의되어 있다.
- [x] REVIEW: dispose 후 callback이 전달되지 않고 hover가 layout/camera를 변경하지 않는다.

## 결과
- 변경: Sigma enter/leave/right-click/stage click을 vendor-neutral renderer event로 변환하고 dispose 시 listener를 해제한다.
- 테스트: Sigma adapter 4/4 PASS, desktop asset build PASS, diff check PASS.
- 문서: Not required
- 위험/다음: orchestrator가 transient event를 아직 소비하지 않는다. 다음 작업에서 pure interaction policy와 연결한다.
