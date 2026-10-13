# 작업 003: 참여 mutation의 target-aware claim/reservation guard
Status: Completed

## 목표와 범위
- [x] mutation writer가 shared workspace lease를 얻은 뒤 complete active reservations와 정확한 대상 충돌을 확인한다.
- [x] unrelated asset mutation은 허용하지만 backup/rebuild workspace snapshot은 any pending deletion에 차단된다. 실패/lease 종료는 claim을 해제한다.
- 제외: 모든 production writer 연결, 삭제 runtime, startup recovery, Tauri/Assets/package.

## 방법 선택
- 현재 순간: actual claim/journal/reference/Search adapter는 있고 참여 writer용 공통 reservation guard는 없다.
- 대상 언어·실행 단위: Rust UseCase/Port 계약과 actual local claim/journal integration.
- 지배적 위험: 공통 잠금만 적용하고 pending deletion target에 새 참조나 불일치 backup을 허용.
- 선택한 방법론·패턴: TDD, caller-held RAII lease, target set과 whole-workspace snapshot scope, complete bounded journal reads.
- 검증 근거·종료 기준: order/no-write, conflict/error/drop, target independence, backup blocking, corrupt reservation tests와 real journal/lease integration PASS.

## 검증
- [x] RED: actual adapter integration unresolved mutation guard module 확인.
- [x] GREEN: UseCase 7/7, actual claim/journal integration 3/3 PASS; claim-before-read, affected-only conflict, workspace snapshot guard and drop/error release.
- [x] REFACTOR: foreign/duplicate/terminal/unreserved/over-limit facts 거부; command 17/17, journal 10/10, claim 5 PASS + parent-executed child helper.
- [x] DOCS: UseCase/adapter source index, public complete scope/expected-version/lease lifetime 계약.
- [x] REVIEW: ports only, no canonical/journal writes/config/log payload, stable codes; git diff --check PASS.

## 결과
- 변경: AcquireWorkspaceAssetMutationGuardUsecase와 explicit Targets/WorkspaceSnapshot 정책. 반환 lease는 effects/readback 끝까지 보유하고 current-derived targets는 exact expected version/revision을 lease 안에서 재검증해야 한다.
- 테스트: fake guard 7 + command 17, real guard 3 + journal 10 + claim 5 = 42 PASS. claim child helper는 parent test에서 실행되며 독립 ignored test를 완료 근거로 세지 않는다.
- 문서: source indexes/public scope 및 lease 계약. production 참여 연결은 아직 완료 아님.
- 위험/다음: 각 writer가 current+new asset set을 제공하고 lease를 모든 effects/readback까지 보유해야 한다.
