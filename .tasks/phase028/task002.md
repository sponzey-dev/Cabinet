# 작업 002: complete recovery discovery와 durable readback
Status: Completed

## 목표
- [x] 복구 목록의 누락·namespace 손상·한도 초과는 효과 전에 실패하고, 복구·임시 정리 성공은 durable publication 및 정확한 readback 뒤에만 반환한다.

## 범위
- LocalBackupRestoreStore startup discovery, operation/temp preflight, status publication/readback와 해당 adapter 테스트·source index·주요 현재 요약.
- 먼저 bounded 전체 namespace 목록을 수집·검증한 뒤 cleanup/operation별 복구를 수행한다. Entry 오류·비UTF8·alias·redirect를 empty나 누락으로 바꾸지 않는다. 기존 corrupt operation별 격리·prepared 보존은 유지한다.
- 기존 immutable package policy와 private 검증 함수를 사용한다. 공통 atomic helper/public port/package schema 변경, Native handoff·import·삭제 action·앱 인증은 제외한다.

## 검증
- [x] RED: redirect RED1, 한도·alias·unknown hidden·Unicode RED4를 실제 재현했다. Late nested temp 손상·exact bound도 회귀한다. macOS 비UTF8 생성 불가는 pure name 오류 테스트로 검증하며 enumeration I/O 오류는 entry.map_err의 효과 전 반환 경계로 검토했다.
- [x] GREEN: complete bounded discovery → 전체 temp 검증 → cleanup·operation 복구; status directory sync 및 exact readback.
- [x] REVIEW: 정리 대상 exact 경로, 기존 operation 격리 계약, no-write·durability·직접 영향 회귀. 공개 계약/설정/로그/공통 atomic helper 변경 없음; 기존 dirty 변경 보존.

## 결과
- 최종 완료 근거: adapter90605 terminal PASS63/exit0(단위10+package16+restore37), Native73873 terminal PASS23/exit0(backup operation5/recovery6/migration9/upgrade1/cross-surface1/shared attachment1). 두 명령 ignored0/filtered0이며 경고·실패 진단 없음. 로그 `/tmp/cabinet-task002-final-focused.log`, `/tmp/cabinet-task002-native.log`; production SHA256 `40d9491c297eb68cba6e08735ab6a3c638bc1e53a3ef33d76823aee6dd489c61` 불변·diff check PASS. 아래 pending은 중간 기록이다. 전체 adapter587은 task001 source 증거이며 이번 private restore 경계는 직접 영향 회귀로 검증했다. 전체 목표·앱 인증 완료는 아니다.
- 변경: task001 전체 회귀 terminal 뒤 착수했다. Directory entry 오류·UTF8·plain directory 검증을 완료한 목록을 수집하고 양 namespace/temp tree 검증 뒤에만 cleanup한다. 정리마다 부모 directory sync와 exact absence 확인을 수행한다. 목록 한도·alias/숨김 entry·operation status durability는 아직 미완료다.
- 근거: startup은 임시 삭제 뒤 filter_map(entry.ok/UTF8)으로 목록을 읽는다. write_status는 atomic file sync/rename·decode readback만 하고 directory sync가 없다. 원인 경계 안에서 수정한다.
- 테스트: 비UTF8 fixture 생성은 macOS Illegal byte sequence로 실패해 제품 RED 근거에서 제외했다(session33011 exit101). 실제 redirect RED24980 FAILED1/exit101은 staging 파일 소실로 재현했다(`/tmp/cabinet-task002-discovery-redirect-red.log`). 최소 구현 GREEN25300 PASS1/exit0(filtered30), 정리 후 전체 집중 adapter83439 진행 중(`/tmp/cabinet-task002-discovery-focused.log`). Native 회귀는 아직 실행하지 않았다.
- 다음: 집중 회귀 종료 확인 후 bounded 목록·alias/숨김 entry 실패 조건을 추가하고 durable status/readback을 완결한다.
- 최종 문서 정합성: 검증 종료 뒤 source header만 완료/미완료 경계로 정정했다. 행동 변경 없이 새 SHA256은 `184629b9b51bb147450d192eca6516257f66ffd558b5257eeae5745461365b1b`다. Source index와 주요 5문서는 task002 완료/task003 미완료로 맞췄다.
- 현 검증: 집중83439 terminal PASS47/exit0(backup package16+restore31, ignored0/filtered0), 기존 prepared/corrupt-operation 격리·rollback 중단 재개 포함. Source header만 진행 상태로 정정했으며 실행 중 행동 변경은 없었다. `git diff --check` PASS. 이 집중 결과는 목록 한도·durable status·Native handoff 또는 전체 계획의 완료 근거가 아니다.
- 추가 RED/GREEN: test compile44624는 private policy getter 접근 오류로 제품 RED에서 제외했다. fixture의 명시적 100-file 설정을 사용한 실제 RED91730 FAILED4/exit101(한도 초과·대문자 alias·unknown hidden에서 staging 소실, Unicode byte boundary panic). GREEN37560 PASS5/exit0(filtered30). 두 namespace를 동일 immutable tree-policy 한도로 bounded 수집하고 canonical ID/허용 temp 이름을 effects 전에 검증한다. Status atomic rename 뒤 directory sync 후 exact decode readback을 수행한다. Exact bound 허용·late nested temp symlink no-write·재시작 RolledBack readback, filesystem 생성 없는 nonUTF8 name 단위 검증을 추가했다. 최종 adapter90605·Native73873 실행 중; source SHA256 `40d9491c297eb68cba6e08735ab6a3c638bc1e53a3ef33d76823aee6dd489c61` 고정.
