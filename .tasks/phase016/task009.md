# 작업 009: 첨부 취소·실패 및 복구 경계
Status: In Progress

## 목표와 범위
- [ ] import 취소와 startup recovery가 staging bytes를 정리하고 terminal/RecoveryRequired 상태를 정확히 돌려준다.
- [ ] staging, object publish, metadata persist, guarded association 단계의 실패가 durable operation에 정확히 기록된다.
- [ ] association 실패가 새 고아 metadata/참조를 남기지 않으며 이미 공유 중인 asset 원본·metadata를 잘못 제거하지 않는다.
- [ ] 같은 operation 재시도와 재시작 repair가 version, association, object를 중복 생성하지 않는다.
- 제외: retry UI 시각 변경, 실제 사용자 파일/Keychain, OCR/추출 기능 확대, full-package release receipt(Phase 7 gate).

## 방법 선택
- 현재 순간: task007/008은 import idempotency와 shared ownership을 확인했다. 남은 위험은 import 중간 실패 후 상태와 생성된 durable artifacts가 어긋나는 경우다.
- 대상 언어·실행 단위: `ImportAssetUsecase`, import state/repository, staging/publisher/metadata/association ports 및 desktop import/cancel/recovery runtime tests.
- 지배적 위험: 링크 실패 후 metadata/object orphan, 취소 후 남은 staging, 혹은 retry가 association/version 중복을 만들고도 성공으로 보고하는 것.
- 선택한 방법론·패턴: TDD fault injection. 각 boundary failure 뒤 state, current/history, metadata, association, object bytes와 operation replay/restart 결과를 먼저 검증한다.
- 검증 근거·종료 기준: 모든 in-scope failure는 실제 저장 상태를 반영한 실패/RecoveryRequired 결과를 내고, 새로운 고아 metadata/association을 남기지 않는다. 기존 shared references는 보존되며 repair/retry 뒤 단일 결과만 남는다.

## 검증
- [ ] BASELINE: import operation, stage/recovery, desktop cancel/startup recovery 및 attachment mutation tests를 current source에서 실행한다.
- [ ] RED: metadata/orphan 및 취소·실패 경계의 durable assertion을 추가해 결함/공백을 확인한다.
- [ ] GREEN: 재현된 경계에 최소 포트/adapter/runtime 변경만 적용한다.
- [ ] REFACTOR: Tidy First; unrelated import refactor와 기능 변경을 섞지 않는다.
- [ ] DOCS: domain/usecase/adapter/desktop contract가 변하면 해당 source indexes와 PROJECT 요구상태를 함께 갱신한다.
- [ ] REVIEW: failure state/error code, cleanup idempotency, shared-asset safety, no user files/Keychain, `git diff --check`.

## 결과
- 변경: Pending
- 테스트: Not run
- 문서: Pending
- 위험/다음: Phase 3 전체 성공 뒤에만 status/artifact 문서를 동기화하고 다음 Graph feature phase로 이동한다.
