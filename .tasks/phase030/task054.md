# 작업 054: 원본 삭제 중단 후 기존 Assets UI 재시도 인수
Status: Completed

## 목표
- [x] Phase3/A3: 같은 Mac synthetic 앱에서 원본 삭제 실패/RecoveryRequired 이후 기존 Assets selection/context와 operation identity를 유지하고 기존 재시도 action으로 완료한 뒤 재시작 readback이 backend와 일치한다.
- 인수 기준: 실제 backend의 부분 실패를 성공으로 표시하지 않으며 성공 전 selection/context 보존. 동일 operation 재시도가 다른 원본·공유 참조를 변경하지 않고 목록/선택/metadata/search 부재와 재시작 결과를 일치시켜야 PASS. Fake-only·source-only 증거는 actual 앱 인수를 대체하지 않는다.

## 범위
- 기존 `report_packaged_ui_smoke_progress`의 initial/synthetic-only 경계에서 고정 stage 두 개만 SQLite fault fixture 설치/해제로 연결한다. 별도 command/API·동적 SQL·asset ID 입력은 추가하지 않는다. 고정 unused PNG hash/workspace만 `asset_projection_keys` DELETE trigger 대상으로 삼고 원본/metadata 삭제 이후 실패를 재현한다. 해제는 exact trigger만 제거하며 실제 DB/profile은 제외한다. Native private module·직접 integration tests·main 조립·기존 smoke/test가 변경 경계다.
- 기존 dev rusqlite와 같은 locked bundled 버전을 Native smoke 경계 의존성으로 이동한다. 기본 실행은 fault stage를 호출하지 않아 효과가 없다. Trigger는 Native tests에서 설치→실제 DELETE 실패→다른 asset 유지→해제→DELETE 성공, 비활성 mode/no-root/symlink 거부를 먼저 검증한다. UI 연결 후 실패 terminal에서도 trigger 해제 확인을 인수에 포함한다.
- 기존 deletion runtime/journal/controller/dialog/packaged smoke와 synthetic 실패 주입 확장 지점을 먼저 확인하고 새 public API 없이 기존 UI retry를 검증하는 최소 경로를 확정한다.
- 기존 고정 Debug artifact와 synthetic profile 경로 재사용. Failure injection은 소유권이 확인된 격리 데이터에만 한정하고 적용 전 구체적 경계와 복구 방법을 기록한다.
- 제외: 삭제 정책/guard 완화, timeout 완화, 새 product UI/API, 실제 사용자 profile, OS 설정, 다른 컴퓨터, signing/MCP, A4 전체 인증.

## 검증
- [x] RED: 실제 interrupted command와 현재 UI retry 인수의 부족분 검출.
- [x] GREEN: 실패 시 selection/context 보존→같은 operation retry→authoritative readback.
- [x] REVIEW: 기존 직접 소비자와 같은 앱 initial/restart, 공유 원본 보존, source/artifact identity, 테스트 자원 정리.

## 결과
- 최종 actual 인수 PASS: build52066 exit0/dev2m18s, executable `85764ad5b539caeb818c28d775db74be435c34c1bc52dc1d42a79e2aca760920`, frontend `b2707214a2620ceb89e47ae324d282154ac5ee620d7491fa096ec1dc54d5e6f4`. App92753 CanvasDocument prerequisite FAIL/unused NOT REACHED(`/tmp/cabinet-interrupted-delete-app-initial.log`)을 보존했고 해당 synthetic profile을 recoverable Trash `.interrupted-canvas-prerequisite`로 이동했다. 같은 artifact app44845 Native initial passed/action137/readback71/error0, `asset.original_delete.recovery_required→retry_started→completed` 확인. Restart84533 passed/attachment·Canvas text·QuickCapture·Inbox readback true/error0(`/tmp/cabinet-interrupted-delete-app-{retry,restart}.log`). Restart 뒤 exact unused journal checksum valid·operation1개/expected version1/Completed, 원본/metadata 부재·FTS0/keys0·fault trigger0(`/tmp/cabinet-interrupted-delete-storage-readback.log`, exit0). 기존 UI의 selection/context 유지와 locked cancel/same-request retry를 실제 backend로 검증했고 별도 destructive IPC로 대체하지 않았다. Diff check PASS, 고정 app/dist만 사용, 자체 build/GUI 모두 terminal. 이전 task053 verified profile은 Trash `.task053-verified-restart`에 비교 증거로 보존하며 전체 A4 인수 종료 뒤 정리한다. task054/A3 완료는 A4 전체/host 안정성 인증이 아니며 앞선 Canvas 실패 원인을 해결했다는 주장도 하지 않는다.
- Namespace direct RED1FAIL/3PASS/exit101(`/tmp/cabinet-deletion-fault-namespace-red.log`)→canonical system temporary parent와 고정 synthetic profile prefix만 허용→GREEN4PASS/0ignored/0filtered/exit0(`/tmp/cabinet-deletion-fault-namespace-green.log`). 환경 값을 런타임 조회하지 않고 `/tmp`와 canonical macOS per-user temporary parent 구조만 인정하며 일반 profile/이름은 mutation 없이 거부한다. 기존 Native runtime23PASS 및 TS74PASS는 유지한다. build33943 exit0/dev2m57s의 executable `5e63f0b2a1857623d01fc2f36ec1f3a1a652645e8ae7f56ccc3ee4ed0b3aef6e`/frontend `b2707214a2620ceb89e47ae324d282154ac5ee620d7491fa096ec1dc54d5e6f4`는 namespace 보완 이전이다. 이 artifact를 최신 source 또는 실제 retry 인수로 취급하지 않는다. task054 actual UI retry/restart는 NOT RUN이며 다음은 최신 동일 app 갱신 후 synthetic 실행이다. 자체 GUI는 실행하지 않았고 이전 실패/verified profiles는 비교·인수 종료까지 보존한다.
- Native fixture actual RED2FAIL/exit101(`/tmp/cabinet-deletion-fault-native-red.log`)→fixed initial stage/SQLite exact trigger→GREEN2PASS; duplicate/missing target/idempotent disarm 추가 후 review3PASS와 기존 deletion runtime23PASS/0ignored/0filtered/exit0(`/tmp/cabinet-deletion-fault-native-review.log`). Native false-positive stub로 gate를 통과하지 않았고 root/DB symlink와 mode gate를 유지한다.
- UI retry actual RED1FAIL(`/tmp/cabinet-interrupted-deletion-ui-red.log`)→기존 dialog의 RecoveryRequired message·enabled same-request retry·cancel locked·Workspace selection 유지 조건→관련23PASS. Actual workflow opt-in 연결 RED1FAIL→GREEN73PASS, false-success/selection-loss/unlocked recovery 거부 추가 후 review74PASS/0skip/exit0(`/tmp/cabinet-interrupted-deletion-workflow-{red,green,review}.log`). 실패 terminal에서도 finally로 exact trigger를 해제한다. 기존 normal helper는 fault disabled, 실제 opt-in smoke만 interrupted retry를 활성화한다. 실제 앱은 아직 NOT RUN; Debug app33943 build 진행 중이며 completed로 판정하지 않는다.
- 선행: task053 actual unused UI deletion initial136/readback71/error0 및 동일 artifact restart PASS. task052 참조 차단·취소 인수와 A2 Native recovery 계약 승계.
- 다음: 기존 synthetic 실패 경계/재시도 action 조사 후 실제 scenario 확정. 아직 actual 중단 UI retry는 NOT RUN이다.
