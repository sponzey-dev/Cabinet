# 작업 006: legacy 문서 작성 command의 공통 authority와 old scope
Status: Completed

## 목표와 범위
- [x] Native legacy Create/Update/Rename command가 Root→Doc를 취득하고 complete physical/canonical/legacy-current old scope를 효과 전에 검증한다.
- [x] 작성·이력/pointer/current 변경·파생 handoff와 결과 readback까지 leases를 유지하며, busy/reserved/corrupt/incomplete는 no-write이고 독립 asset은 허용한다.
- 제외: canonical Unknown 승격, constructor/시작 migration, 신규 API/UI, Canvas/Search/backup writer와 원본 삭제 runtime/package. 기존 legacy DTO/version identity와 읽기 경로는 보존한다.

## 방법 선택
- 현재 순간: Root/old-scope RED 뒤 exact borrowed physical/canonical/known legacy scope proof·bounded snapshot 검증·readback과 집중/필수 전체 회귀를 완료했다. constructor migration/canonical promotion은 후속 경계다. 최종 gate는 아래 결과를 따른다.
- 대상 언어·실행 단위: Rust local adapter와 Native legacy authoring composition, actual synthetic stores.
- 지배적 위험: legacy body/history/rename이 예약과 canonical current를 우회, Root↔Doc 역순·nested claim, incomplete old refs를 empty로 처리, read-only query까지 잠금/쓰기 확대.
- 선택한 방법론·패턴: Root-held actual commands·reserved old scope·corrupt/complete limits RED; exact issuing origin/local namespace의 borrowed proof로 효과 lifetime을 묶는다.
- 검증 근거·종료 기준: Create/Update/Rename Root contention no-write/restart retry, physical/canonical/legacy old-target 예약 거부/독립 asset 허용, 손상/초과 no-write, foreign proof guard, 기존 legacy DTO/version/body/title/history·restore/첨부/capture/delete 회귀. 새 public adapter boundary의 계약과 전체 package를 검증한다.

## 검증
- [x] RED: actual legacy Root-held create/update/rename, old-reference 예약 및 redirected/oversized source의 실패 확인.
- [x] GREEN: scoped authorization·command/handoff/readback 구현; authority7 및 Native6 suites77 terminal PASS(exit0). 전체 adapter package gate는 아직 실행 중이다.
- [x] REFACTOR: 별도 구조 정리는 불필요; 기존 private scope helper를 재사용했고 새 module/test 및 version-store helper만 targeted format했다.
- [x] DOCS: module/public/index·major5·plan/context/state의 구현/실행 중/미완료 경계를 동기화; 6 indexes324 paths 누락·중복0.
- [x] REVIEW: Root→Doc→state 순서, proof lease lifetime·scope/readback·path-free 오류 및 immutable policy를 source로 확인; 환경/새 로그/DTO 변경 없음, diff-check PASS. Canonical 승격·migration은 후속 경계다.

## 결과
- 변경: Legacy mutating command는 Root→Doc와 exact borrowed old-scope proof를 효과 전 검증하고 handoff/readback까지 보유한다. Snapshot metadata/body 입력은 크기·symlink/ancestor 검증으로 fail-closed한다. GetCurrent/history 읽기는 Root를 취득하지 않는다. canonical 승격 인증은 아니다.
- 테스트: actual legacy Root-held RED3/기존 migration1 PASS(exit101, filtered18), cabinet-legacy-root-red.oHOvWu7mq5. 첫 GREEN update/rename/migration3 PASS, create는 command 이전 fixture Root 취득 Conflict(exit101, cabinet-legacy-root-green.HnVEPq2c2P)였다. 새3 테스트의 동일 temp label/clock nonce 의존을 kind별 label로 분리해 focused 재검증한다. 이는 scope completion 증거가 아니다.
- 문서: Native source/test indexes의 실제 Root 경계와 major5의 task006 부분 상태를 반영했다. 전체 task DOCS/완료 판정은 scope 구현과 최종 회귀 후 수행한다.
- 위험/다음: constructor migration과 canonical promotion은 계속 미완료다. 이 task를 완료해도 current reference 전체 일치/전체 writer/원본 삭제 기능 완료라고 부르지 않는다.
- 집중 GREEN: fixture label 분리 후 Root3/기존migration1=4 PASS/failed0/ignored0(exit0, filtered18), cabinet-legacy-root-isolated.DruDRS1FQu. authoring 전체 영향22도 terminal PASS로 종료됐다.
- Root 영향 회귀: authoring22 PASS/failed0/ignored0(exit0), cabinet-legacy-root-authoring-all.I340bwDije. 추가 physical old-scope RED3도 확인했다(exit101, filtered22), cabinet-legacy-old-scope-red.aA554vQo8T. 이는 과거 RED 기록이며 현재 source 결과와 구분한다.
- 최신 집중: cabinet-legacy-final-focused.CxNl2dCTTr 로그 authority6/version14/guard5 성공. canonical-only 참조 보강 후 authority7 PASS(exit0), cabinet-legacy-canonical-scope.5RWgP9k7ce. 이전 authority6 결과를 중복 합산하지 않는다.
- Native: cabinet-legacy-native-final.FFqmrtBM8K의 6 suites는 첨부14/authoring26/mutation17/Inbox4/capture15/roundtrip1=77 성공/failed0/ignored0 결과를 남기고 실제 cargo27339가 종료됐다. 이전 tool session handle 유실로 shell exit 회수는 미확인이며 로그의 성공 결과와 구분한다. perf1은 기존 release serial gate와 별개로 제외했다.
- 전체 회귀: `cargo test -p cabinet-adapters --locked --offline --jobs 2` 실행 중(session28177, cargo56289). 최종 종료/집계 전 task 완료로 올리지 않는다. 변경 source indexes의 신규 module/test와 Native 경계는 동기화했고 현재3 indexes147 paths의 누락/중복0 및 diff-check를 확인했다.
- 후속 계약: 현재 legacy proof는 canonical 참조를 scope에 포함하지만 canonical pointer와 legacy expected version을 합치거나 canonical projection을 승격하지 않는다. Canonical newer-current no rollback 및 constructor migration Root 보호는 다음 구현 경계로 남기며 삭제 action은 계속 비활성이다.
- 다음 근거: Native authoring/projection constructor의 revision migration은 common claim 밖이고 document-store migration은 marker 이전 전체 legacy roots를 복사한다. 기존 migration은 source/history 보존·partial publish 재개를 유지해야 한다. Root 보호와 canonical 명령 일치 작업에서 이 entry들을 함께 확인한다.
- Terminal 인증: 이전 Native cargo27339가 실제 종료됐음을 확인했지만 shell exit handle이 유실돼, 동일6 suites의 terminal 인증을 session84061로 실행한다. 성공 로그만으로 gate 완료를 추정하지 않으며 살아 있는 adapter session28177은 재시작하지 않는다.
- Terminal 결과: session84061은 exit0, Native77 PASS/failed0/ignored0로 종료됐다(cabinet-legacy-native-certified.mPTJ6V4QTh, warnings0). 기존77 로그를 대체하며 중복 합산하지 않는다. Adapter session28177은 실제 suite 실행 중이다.
- 최종 gate: adapter session28177 terminal exit0, 488 PASS/failed0/ignored1/109 summaries/warnings0, cabinet-legacy-adapters-all.LggxSxFlLy. 새 authority7 target이 포함됐고 ignored는 부모 subprocess가 실행하는 workspace_claim_child다. focused/Native/source 계약과 필수 package 회귀를 확인해 task006을 완료했다. 다음은 canonical/legacy 명령 일치이며 전체 Phase1/삭제 제품 흐름은 미완료다.
