# 작업 076: 최신 앱 원본 삭제·중단 재시도와 restart 저장 인수
Status: Completed

## 목표
- [x] Phase4/A4: task074 최신 동일 artifact에서 공유 원본 차단·미사용 원본 삭제의 실제 중단→기존 UI 재시도→재시작 뒤 exact 저장 상태를 증명한다.
- 인수 기준: 실제 initial/restart exit0·필수 marker·same receipt, current 삭제 원본/metadata/search 부재와 preserved shared 원본·document/Canvas 참조 보존, 동일 operation 중복 없음. 원본 stdout/저장 readback 없이 일반5stage PASS나 과거 task054만으로 대체하지 않는다.

## 범위
- 최신 fixed app/receipt의 기존 synthetic initial/restart만 사용하고 원본 삭제 private fault/readback 계약을 먼저 읽는다. 신규 UI/API/서명/OS 설정/소스 변경 없음.
- Existing `verifyPackagedUnusedAssetDeletion(..., true)`의 retry 경로와 Native fault stage가 실제 조립되는지 확인하고 격리 profile에서 이를 관측한다. 저장 위치/identity는 현행 runtime을 authority로 삼고 추정하지 않는다.
- 원래 keyboard focus/marker timeout·warmup/sample·300ms·durability를 유지한다. 실패는 보존하고 원인을 좁히며 통과할 때까지 무작정 반복하지 않는다.
- 실패 profile1개는 원인 확인까지 보존; 성공 뒤 exact ownership 확인/정리한다. 실사용 profile/타 컴퓨터/MCP/새 binary copy 제외.

## 검증
- [x] 실제 latest source retry/fault/storage wiring·task054 판정 계약 확인. Initial mode/approved temporary prefix/plain DB·exact unused ID trigger만 사용하고 finally disarm한다. Actual caller1665는 true이며 dialog의 selection 유지/locked cancel/same-request retry와 backend absence/preserved version/reference를 검사한다.
- [x] Same receipt pre/post·owned profile·bounded process initial72722/restart98701 actual exit0·원본 stdout/stderr/필수 marker PASS.
- [x] Exact original/metadata/search/operation/공유 참조 durable readback 및 restart hash snapshot deepEqual PASS.
- [x] Canonical/dev/ino와 terminal readback을 확인한 뒤 synthetic profile1개 삭제/ENOENT, post receipt PASS·own app 없음·diff check PASS.
- 변경 없는 인수이므로 새 RED는 불필요하며 실제 FAIL 발생 시만 해당 경계의 RED를 추가한다.

## 결과
- 변경: 없음. Task074 공식5stage/075 actual topology는 same artifact scoped 완료다. 재개 시 기존 helper1451~1523의 실제 UI RecoveryRequired/locked cancel/selection 유지·동일 요청 retry·NotFound와 preserved expected version/reference readback을 확인했다. Actual caller1665는 retryInterrupted=true다. Native fault 파일은 출력이 일부 잘려 완독/namespace 확인이 남았고, task054는 journal operation1개/Completed·원본/metadata 부재·FTS/key0·trigger0을 추가 판정했으므로 같은 최신 저장 readback이 필요하다. 일반 probe의 profile은 이미 정리됐으므로 task074 PASS만으로 이 추가 저장 검증을 대체하지 않는다.
- Initial actual72722 exit0/137actions71readbacks/200samples/p9532ms/error0·receipt pre/post PASS. `.tasks/task076-initial-{runner,stdout,stderr}.log`; stderr의 started→recovery_required→retry_started→completed 각1회 확인. Own synthetic profile `.tasks/task076-owned-profile.json`에 canonical/dev/ino를 기록하고 restart/readback까지1개만 보존한다. Initial storage snapshot/readback PASS: exact checksum journal1개/version1/completed, unused object/metadata absence·FTS/key0·trigger0, preserved object SHA256/metadata version1·Ready current Document reference1와 archived current Canvas attachment reference1. SQLite -readonly/quick_check=ok. `.tasks/task076-initial-storage-{snapshot.json,readback.log}`. Task-owned runner/readback scripts는 재현 가능한 인수 도구이며 release source/앱을 변경하지 않는다.
- 위험: 단위/일반 marker로 실제 삭제 중단/restart 저장 인수를 대체하지 않는다. Host 안정성은 인증하지 않는다.
- Restart actual98701 exit0/attachment·Canvas text·QuickCapture·Inbox readback true/error0·same receipt PASS, `.tasks/task076-restart-{runner,stdout,stderr}.log`. Storage verifier actual exit0와 `.tasks/task076-restart-storage-readback.log`: checksummed journal1개/completed·unused original/metadata absence·FTS/key0·trigger0·preserved SHA/version/current Document1/archived current Canvas1 및 initial snapshot 전 항목 동일. Complete journal은 nonterminal reservation이 없음을 증명한다. `.tasks/task076-cleanup.log` actual exit0/profile1개 삭제/ENOENT/post receipt PASS. 이 profile은 테스트 데이터이며 삭제 뒤 재사용할 수 없고 영구 증거 logs/snapshots/ownership record는 보존한다.
- 최종: task076 scoped Completed. 이전 실패/OS 인과·host 안정성은 별도이며 새 source 인수를 과거 실패 원인 확정으로 확대하지 않는다. 다음은 task077 주요5문서/인수 기준·자원 최종 audit다.
