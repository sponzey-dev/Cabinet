# 작업 010: fail-closed 원본 삭제 command usecase
Status: In Progress

## 목표와 범위
- [ ] expected asset version과 stable operation ID를 받는 original-delete command usecase를 추가한다.
- [ ] shared workspace claim 아래 metadata/current refs를 재검증하고 active reservation을 만든 뒤 object→catalog→Search→readback→finalize를 실행한다.
- [ ] active ref/stale/query/claim/reservation error는 destructive write 전에 거부하고 partial side effect는 `RecoveryRequired`로 같은 checkpoint에서 재개한다.
- [ ] safe product events만 남기고 실제 경로·원문·내부 ID는 로그/결과에서 제외한다.
- 제외: local adapter/OS lock, cross-operation writer wiring, Tauri/UI, packaged flow.

## 방법 선택
- 대상: `cabinet-usecases` command input/output/error/state orchestration와 deterministic fake-port tests.
- 위험: preview 권한 오인, reservation 전에 object write, stale operation replay, partial delete false-success.
- TDD: no-write guards와 operation replay/side-effect ordering tests를 먼저 쓴 뒤 minimal orchestration.
- 종료: completion은 asset object/internal metadata, catalog metadata와 exact Search projection absence readback 및 reservation release 후에만 반환한다.

## 검증
- [ ] RED: command contract tests가 missing usecase로 실패.
- [ ] GREEN: no-write/failure/replay/success fake-port matrix PASS.
- [ ] REVIEW: claim은 전체 workflow 동안 유지, `RecoveryRequired`는 reservation을 유지, stale preview는 다시 검증한다.
- [ ] DOCS: usecase `source.md`, state/context, this task 갱신.

## 결과
- 변경: Pending
- 테스트: Pending
- 문서: Pending
- 위험/다음: Phase 3는 이 usecase를 실제 atomic journal, lock, current reference reader와 local stores에 연결한다.
