# 작업 051: Assets 원본 삭제 확인·재시도·refresh 사용자 흐름
Status: Completed

## 목표
- [x] Phase3/A3 UI 연결: 기존 Assets에서 backend preview→사용자 확인→동일 operation의 guarded command→차단/실패/재시도 또는 성공 후 refresh가 일치한다. 실제 앱/restart A3 판정은 후속 task052와 Phase4에서 수행한다.
- 인수 기준: referenced/stale/unknown preview는 command를 실행하지 않는다. Pending/Failed/RecoveryRequired 중 selected asset·route context·표시 이름을 보존한다. Retry는 동일 operation/expected version이다. Completed 뒤에만 selection/detail/preview를 지우고 목록·검색 표시를 refresh한다. 비동기 stale 응답은 새 선택·route에 적용하지 않는다. Unlink와 원본 삭제는 별도 action이며 내부 ID/path와 원문 내용은 normal UI에 노출하지 않는다.

## 범위
- 기존 desktop_asset_controller snapshot/React Assets surface/root composition에 task050 독립 deletion client와 명시적 operation identity provider를 주입한다. 예상 파일: 삭제 presentation state/controller tests、기존 asset controller/caller、React Assets 확인/접근성 tests、root refresh와 직접 route/source index.
- 기존 스타일·미리보기 geometry·import/link/unlink·root recent shortcuts·document resume 계약을 유지한다. UI는 backend eligibility만 표현하며 current 참조를 재계산하지 않는다.
- 제외: UI 재설계/새 삭제 정책/새 REST/MCP/타 컴퓨터/실사용 데이터. 실제 same-Mac app/performance/전체 gate는 Phase4로 유지.

## 검증
- [x] RED: explicit preview/confirmation 없이 command 실행 금지、failure selection 보존、same operation retry、success-only clear/refresh、stale response 무시를 기존 surface/controller 입력으로 검출.
- [x] GREEN: pure state transitions/fake transport와 기존 React/root 호출 실제 연결、keyboard/focus/aria/confirm/cancel、route 회귀.
- [x] REVIEW: backend authority、명시적 DI/operation、로그/ID/path 비노출、현재 styles/geometry·사용자 변경 보존、관계 없는 기능 변경 없음.
- 명령: TS serial focused suites→impact route suites. Native는 task050 최신 source 근거를 승계하고 실제 same-Mac app IPC는 Phase4에서 판정한다.

## 결과
- 선행: task050 Native78/4suites、TS54 actual PASS. Root-held guarded command/partial recovery/replay와 Tauri 등록·독립 transport가 준비됐다. 실제 UI/A3 완료 아님.
- 다음: task052에서 기존 실제 앱 smoke에 참조 차단·취소 인수를 연결한다. 미사용 원본 실제 삭제·중단/restart·전체 기능/성능·동일 package identity는 계속 필수이며 이번 scoped 완료로 면제하지 않는다.
- 확인된 호출 경계: desktop_asset_controller는 immutable snapshot+명시적 async client 함수다. clearDesktopAssetSelection과 load generation을 보존하며 새 삭제 상태를 분리해야 한다. React DesktopAttachments는 기존 callbacks와 detail pane를 사용하고 root desktop_entry는 assetSnapshotRef/commit·generation check 및 bootstrapUuidSource를 이미 제공한다. 기존 unlink/current-document mutation과 original deletion은 다른 action이어야 한다.
- UI skill: ui-styling의 접근성 reference에 따라 새 라이브러리/테마 없이 기존 button/dialog 스타일에서 semantic dialog·initial focus/trap/return·Escape/Tab·live status를 구현·검증했다.
- Controller RED actual exit1/4FAIL: Previewing/blocked/confirm/version·same-op retry·stale response/cancel generation 계약이 기존 snapshot에 없음을 검출했다. /tmp/cabinet-assets-original-deletion-controller-red.log. 명시적 presentation phase/context/generation과 injected client/operation ID source로 최소 구현 후 기존 controller 포함33PASS actual exit0.
- Dialog/root RED actual exit1/3FAIL: accessible confirmation/progress와 root callback/transport 연결 누락을 확인했다. /tmp/cabinet-assets-original-deletion-dialog-red.log. Existing dialog CSS/keyboard policy 재사용, root의 exact merge 뒤 Completed에서만 asset query refresh를 연결했다. Actual UI source/render/route4 suites44626 exit0/62PASS.
- 보강 RED: selection away→back에서 old preview가 되살아나는 실제 failure1(6PASS/1FAIL)을 확인했다. /tmp/cabinet-assets-original-deletion-selection-red.log. selectDesktopAsset도 deletion view를 clear하고 monotonic generation을 유지하도록 보완했다. Selection/controller/dialog47986 exit0/39PASS. Stale completed/new route·Conflict new preview·unknown error의 private-free RecoveryRequired/same request·pending cancel 금지 PASS.
- 접근성: 실제 React/happy-DOM dialog5PASS actual exit0: cancel initial focus、Tab/Shift-Tab trap、Escape cancel/trigger return、deleted trigger의 search fallback focus. /tmp/cabinet-assets-original-deletion-dialog-dom.log. ui-styling 지침으로 적용했으며 테마/라이브러리/preview geometry 변경 없음. Native/API/Domain 정책은 변경하지 않았다.
- 선행 UI gate: `/tmp/cabinet-assets-original-deletion-ui-consumers.log` actual exit0/116PASS/0skip. 이후 source 변경이 있으므로 최신 판정은 아래 gate를 따른다.
- Context 보강: old Applying/RecoveryRequired가 새 route를 잠그는 실제 RED7PASS/1FAIL을 current-context guard로 수정했다. Controller/dialog shared predicate는 workspace/document/scope/list/deletion generation 모두 비교한다. Dialog stale-context RED5PASS/1FAIL 및 stale Assets action RED를 보존했다. UI119 이후 action 보완 gate120PASS actual exit0/0skip(`/tmp/cabinet-assets-original-deletion-final-ui-consumers.log`).
- 실제 DOM click7PASS: 확인 전 command0, pending selection 보존/버튼 비활성, RecoveryRequired 뒤 같은 request 재시도/identity1회, 완료 뒤 dialog/selection 제거. `/tmp/cabinet-assets-original-deletion-dialog-click-flow.log`. Refresh 직접9PASS: 기존 metadata loader로 authoritative page 재조회, query/media filter 유지, 삭제 asset 제외/다음 선택. `/tmp/cabinet-assets-original-deletion-refresh-readback.log`. 기존 동작 인수 보강은 즉시 PASS했으므로 가짜 RED를 만들지 않았다.
- 최신 통합: controller9/dialog7 포함11 TS 소비자 suites121PASS/0skip actual exit0(`/tmp/cabinet-assets-original-deletion-current-ui-gate.log`). 기존 `apps/desktop/dist` 재사용 최신 frontend build actual exit0(`/tmp/cabinet-assets-original-deletion-current-build.log`). `git diff --check` PASS; 새 production controller/dialog의 TODO/FIXME·console debug·runtime env 조회 없음. 실제 앱 IPC/restart·성능·전체 기능은 미실행이며 A3/A4 완료로 확대하지 않는다.
- 독립 진단(2026-10-12): WindowServer 권한 대기 기록과 Cargo/security wait를 확인했으나 Cabinet 인과는 미입증. 일반 실행/패키징의 병렬도 강제 누락, hidden window/shortcut 잔류와 hidden graph suspension 검증 누락은 별도 후보이며 이 task에서 OS 설정·단축키 정책·빌드 운영을 변경하지 않았다.
- 최종 review: 실제 filter 계약은 `image`다. Refresh fixture의 잘못된 `images`를 정정 후 동일11 suites121PASS/0skip actual exit0(`/tmp/cabinet-assets-original-deletion-task051-review.log`). 기존 root/home/import의 타 작업 변경은 보존했고 task051 변경은 deletion state/selection invalidation/dialog/root/직접 소비자·source index에 한정했다. 정상 UI에 operation/version/asset identity를 새로 출력하지 않는다. 기존 dist 하나만 재사용했고 app/DMG를 새로 복제하지 않았다. 기준별 PASS는 controller9/dialog7 및 직접 route/transport gate에 귀속하며 packaged IPC/restart는 NOT RUN으로 후속에 유지한다.
