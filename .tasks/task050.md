# 작업 050: 기존 Assets의 원본 삭제 Native 표현 경계
Status: Completed

## 목표
- [x] Phase3/A3: Assets가 backend preview와 guarded deletion command를 별도 호출하고, stable user-facing 상태/오류로 차단·충돌·복구·완료를 구분할 수 있다.
- 인수 기준: 실제 synthetic 원본의 preview는 표시 이름·expected asset version·backend deletion eligibility/reference counts를 반환한다. Command는 exact expected version/동일 operation identity를 전달하고 current Document/archived Canvas·stale version·busy/partial failure를 성공으로 표시하지 않는다. Replayed completion은 새 원본을 삭제하지 않는다. 일반 response/error에 내부 operation/asset ID·절대 경로·snapshot/Git 용어를 노출하지 않는다.

## 범위
- task046~049 runtime/usecase를 그대로 사용하고 Native DTO/response mapper·Tauri 등록·독립 TS transport contract만 추가한다. 예상 경계: original deletion Native presentation module/runtime caller, main setup/commands, focused Native/transport tests와 source index.
- Domain/usecase에 UI/serde/Tauri 타입을 넣지 않는다. 새 REST/MCP/server API나 삭제 자격 정책을 만들지 않는다. 기존 import/link/unlink client 계약과 소비자는 보존한다.
- 제외: 실제 버튼/확인 dialog/controller 연결·route refresh는 다음 task. 이 단계 alone으로 UI action을 활성화하거나 A3를 완료하지 않는다.

## 검증
- [x] RED: 기존 Assets가 실제 unused original preview/command 결과를 표현할 Native 경계가 없음을 실제 행동으로 검출.
- [x] GREEN: advisory preview·expected guard·replay·referenced/stale/busy/recovery response와 malformed transport fail-closed.
- [x] REVIEW: Root authority 재사용·명시적 operation·private IDs/paths 비노출·existing import/link/unlink 회귀·main command 실제 등록.
- 명령: same-Mac synthetic, existing target/debug, Rust --locked --offline -j1/--test-threads=1, TS serial. Phase4 전체 앱/성능 인수는 별도 유지.

## 결과
- 선행: Phase2/A2 gate 완료. Task049 actual D1 Native88/core43/adapter246 PASS. Ignore4는 개발 timing3+parent가 직접 실행한 helper1로 분류했다. UI action 비활성 상태 유지.
- 확인된 경계: DesktopAssetImportPickerClient는 detail/preview/list/link/unlink를 제공하지만 original delete가 없다. 기존 Assets snapshot/controller에는 삭제 상태가 없고 Tauri main에는 get_desktop_asset_detail만 있으며 guarded original deletion command는 등록되지 않았다. 새 독립 transport는 기존 다수 fake client를 깨뜨리는 required-method 확장을 피하고 다음 UI DI 경계로 주입한다.
- 다음: Native DTO/mapper의 actual RED→preview/command guarded 결과→Tauri/TS contract 검증.
- RED 준비: Native Assets-only DTO/response와 unavailable shell만 추가하고 actual unused original preview/command·serialized private ID/path 비노출·replay 행동 테스트2개 작성. Session19697, /tmp/cabinet-assets-original-deletion-presentation-red.log. 기존 Core preview/command/복구는 그대로이며 Tauri/UI 등록 없음. 실제 실패 확인 전 source 고정.
- RED19697 actual exit101/2FAIL/19filtered: unavailable response로 실제 unused original preview/guarded command 표현이 실패했다. DTO와 native composition만 추가한 compile-success 행동 실패다.
- 최소 구현: Native DTO를 명시적 Core input으로 검증 후 기존 Root-held preview/delete에 전달한다. Preview는 canonical 표시 이름/version/backend eligibility/counts만 반환하고 command는 Completed/replayed 또는 stable Conflict/BlockedReferenced/RecoveryRequired/Busy/Failed 상태를 매핑한다. Core rule/I/O 순서는 변경하지 않았다. Native21 suite49205 GREEN 실행 중(/tmp/cabinet-assets-original-deletion-presentation-green.log); Tauri 등록·TS transport·실제 실패 상태 보강은 미완료다.
- 첫 GREEN49205 actual exit0/21PASS/0ignored/0filtered. Actual unused preview의 표시 이름/version/eligibility와 exact command/replay, serialized ID/path 비노출 및 기존19 Native 회귀 PASS. 전체 A3 완료 아님. 다음은 실제 block/conflict/busy/recovery response와 malformed input 보강, Tauri/TS 연결이다. 현재 자체 실행 모두 terminal, `git diff --check` PASS.
- Native 등록 RED96757 actual exit101/3PASS/1FAIL/19filtered: stale/busy/malformed/recovery/reopen/replay는 PASS, main의 handler/runtime 등록 누락이 FAIL. /tmp/cabinet-assets-original-deletion-registration-red.log. Current Document·active/archived Canvas wire block과 새 동일-hash 원본의 old wire replay 보존도 기존 actual fixtures에 추가했다.
- TS 초기 harness FAIL: parameter property는 Node strip-only에서 미지원이어서 명시적 readonly field/constructor assignment로 수정했다. 원래 실패는 /tmp/cabinet-assets-original-deletion-transport-red.log에 보존. 이후 실제 behavior RED는 별도 transport-behavior-red.log로 수집했다. 최소 parser/transport 후 직접7+기존 import/drop/controller 회귀79055 actual exit0/54PASS/0skip. /tmp/cabinet-assets-original-deletion-transport-consumers.log. Backend eligibility를 그대로 전달하고 malformed reply·raw invoke error는 path-free COMMAND_BRIDGE_FAILED, command uncertainty는 RecoveryRequired/retryable로 반환한다. 기존 import/link/unlink interface를 변경하지 않았다.
- Tauri Native19725 compile FAIL/exit101: borrowed State 입력의 async command는 Result를 요구한다(E0277/E0597). Spawn-blocking I/O·owned immutable-root clone과 stable uncertain fallback은 유지하고 Result<DTO,static code>로 수정했다. /tmp/cabinet-assets-original-deletion-native-bridge-green.log. Corrected 실제 main+original/document-assets/import 회귀 실행 중이며 컴파일 실패를 행동 PASS로 취급하지 않는다.
- Corrected75557 actual exit0/78PASS/4summaries/0ignored/0filtered: main10、import28、original23、document-assets17. /tmp/cabinet-assets-original-deletion-native-bridge-corrected.log. Current Document·active/archived Canvas의 wire preview/command 차단·no-write、stale/zero version、Root busy、SQLite partial failure→RecoveryRequired→같은 operation reopen retry、new same-hash original의 old wire replay 보존과 Tauri handler/root state 등록 모두 PASS.
- 최종 TS66865 actual exit0/54PASS/0skip: original transport7+import/drop/controller47. /tmp/cabinet-assets-original-deletion-transport-final.log. Input invalid0/overflow/NaN/null은 invoke 전 실패하고 retries는 같은 operation/expected version을 유지한다. Malformed success/status/data/extra path 및 raw error는 정규화된 오류로 fail-closed, command outcome unknown은 recovery/retry이며 참조 count로 UI eligibility를 재계산하지 않는다.
- Review/source: presentation d4868ac3、runtime e1190b7a、main28427dcd、Native tests c583ecda、TS2ed01ec5. 같은 bootstrap-owned root의 runtime을 startup 후 manage하고 worker는 immutable-root clone을 사용한다. I/O는 spawn_blocking으로 UI thread 밖에 두고 join failure도 command 성공으로 보고하지 않는다. Root/guard/usecase/port 계약 변경 없음. 일반 응답에는 private ID/path/operation 없음, 새 환경/REST/MCP/listener/라이브러리 없음. `git diff --check` PASS. Existing target/debug만 재사용, synthetic fixtures는 owned Drop 정리. 이전 RED/harness/compile FAIL 모두 보존.
- 완료 경계/다음: task050 Native/Tauri/독립 transport 경계만 완료. 실제 Assets controller/dialog/button/refresh는 task051로 이어가며 UI action은 아직 미연결이다. 전체 A3·A4/목표는 Active, 최신 앱·성능 인수는 미완료다.
