# 작업 048: 전체 원본 삭제 journal startup 복구 연결
Status: Completed

## 목표
- [x] Phase2/A2: 앱 시작에서 current catalog가 비어도 남은 deletion journal의 모든 workspace를 발견하고 task047의 guarded recovery를 실행한다.
- 인수 기준: 여러 workspace의 original/catalog가 이미 제거된 journal-only 중단 상태가 새 bootstrap 호출 뒤 복구되며 반복 실행은0이다. 전체 발견은 같은 app-root exclusive 권한 아래 complete-or-error이고 busy/corrupt/redirect/limit에서 partial 성공이나 canonical write가 없다. 미완료가 있으면 앱 초기화를 성공으로 보고하지 않는다.

## 범위
- 예상 파일: durable deletion repository의 complete workspace discovery와 집중 adapter tests, Native original runtime startup 조립/실제 synthetic tests, main bootstrap 호출부와 source index/주요5문서.
- 기존 Root exclusive/borrowed workspace authority와 journal 검증·bounded reader·task047 usecase 재사용. 문서/metadata 목록으로 journal-only workspace를 누락시키지 않는다.
- 제외: 새 API/MCP/UI 활성화·삭제 정책·스케줄러·실사용 profile·OS 설정. Missing-original restore/future backup gate는 후속 task로 유지.

## 검증
- [x] RED: 두 workspace의 journal-only interrupted records가 bootstrap 복구로 완료되는 실제 실패부터 확인.
- [x] GREEN: 여러 workspace/반복0/전체 발견 오류·상한·redirect·Root busy·미완료와 실제 main 호출 순서 검증.
- [x] REVIEW: discovery부터 mutation/readback까지 Root authority, journal gate와 borrowed workspace의 잠금 순서, canonical no-write·stable errors·source identity.
- 명령: 직접 adapter/usecase/Native 소비자 --locked --offline -j1/--test-threads=1, 동일 target/debug·same-Mac synthetic.

## 결과
- 선행: task047 usecase29/Native13 actual PASS, workspace batch·deferred·repeat·complete-list guards 확인. Startup 전체 연결/Phase2 인증 아님.
- 확인된 누락: 현재 main은 Document migration 뒤 projection open/recovery로 진행하며 삭제 startup 호출이 없다. Current document+asset catalog union은 bytes/catalog 제거 후 남은 journal-only workspace를 발견할 수 없다. 삭제 journal의 workspace identity를 검증해 발견해야 한다.
- 다음: 실제 startup RED 테스트→complete discovery/borrowed Root 조립→main wiring과 직접 소비자 검증.
- RED85618 actual exit101/1FAIL/13filtered: 두 workspace의 original/catalog 제거·RecoveryRequired를 확인한 뒤 bootstrap unavailable로 행동 실패했다. /tmp/cabinet-original-deletion-startup-recovery-red.log. 전체 catalog에 남은 문서/asset 없이 journal로만 복구해야 한다.
- Tidy First 경계: 기존 whole-store journal 검증 loop를 private visitor seam으로 추출하여 migration의 no-active guard와 recovery discovery가 동일 검증을 재사용한다. 기존 오류·limit·staging 처리와 순서는 보존한다. 먼저 직접 repository suite 기준선을 실행하며 기능 추가와 구분한다.
- Tidy 기준선5339 및 동작 보존 추출62050 actual exit0/각14PASS/0ignored/0filtered. /tmp/cabinet-original-deletion-startup-discovery-{baseline,tidy}.log. 기능 추가와 별도 단계로 검증했다.
- 구현 중: 동일 scanner의 전체 schema/checksum/경로·member-limit 검증에서 active workspace만 추출하고 duplicate active asset은 오류다. Native는 app-root exclusive→전체 발견→같은 guard의 borrowed workspace→task047 recovery로 조립하며 scan journal gate는 child 앞에서 해제한다. Main은 migration/projection 전 호출하고 deferred를 초기화 성공으로 보고하지 않는다. 직접 repository23642 GREEN 실행 중; Native 추가 오류/호출 순서와 회귀는 아직 미검증.
- Adapter23642 actual exit0/15PASS/0ignored/0filtered. Main journal-member budget은 기존 migration snapshot의10,000을 유지하고 외부 설정/제품 데이터 상한을 추가하지 않는다. Native48325 실행 중: 전체14기존+empty/redirect/main-source 순서 계약3=17 tests, completed/deferred·busy/limit/corrupt·journal-only2 workspace·반복0을 검증한다. Main-source 계약은 호출 순서 증거이지 GUI 앱 인증이 아니며 실제 앱 인수는 Phase4에 남긴다.
- Native48325 actual exit0/17PASS/0ignored/0filtered. /tmp/cabinet-original-deletion-startup-recovery-green.log. 원본/catalog가 없는 두 workspace도 복구·반복0이며 persistent Search failure는 deferred2다. Empty는 Search를 생성하지 않고 busy/limit/corrupt/redirect는 canonical/foreign bytes를 보존한다. Main source 순서 계약 PASS. Main binary unit·migration/projection/backup 직접 소비자 회귀를 추가로 실행 중이며 완료 표시는 그 결과/review 이후다.
- 소비자97557 actual exit101: main8PASS/1FAIL, 후속 Native suites는 NOT RUN. `packaged_upgrade_fixture_migrates_and_preserves_current_document`가 authoring-versions 존재 precondition에서 실패했다. Seed 함수/해당 assert는 task048 전부터 현재 작성 API를 사용했으며 이 테스트는 새 startup 호출을 실행하지 않는다. 원인은 canonical API로 legacy migration fixture를 만들려 한 불일치다. /tmp/cabinet-original-deletion-startup-native-consumers.log.
- 범위 보완 근거: 현재 main startup/migration 직접 회귀를 마감하려면 기존 upgrade fixture의 실제 old layout을 복구해야 한다. 이미 document_store_migration_tests의 old-layout port fixture를 기준으로 smoke 전용 seed만 수정하고 existing storage는 거부·보존한다. Assertion을 canonical 경로로 바꾸거나 migration 검증을 면제하지 않는다. 일반 작성/runtime/storage 정책은 변경하지 않는다. 이 실제 실패를 별도 RED로 보존한다.
- Corrected 소비자22908 actual exit0/84PASS/6summaries/0ignored/0filtered: main9·original17·backup operation5·backup recovery6·migration9·projection38. 실제 legacy seed→migration→authoritative current readback가 PASS. /tmp/cabinet-original-deletion-startup-native-consumers-corrected.log. 이전8PASS/1FAIL·후속 NOT RUN을 보존한다. 이후 test-only existing-store 보존1개를 추가했으며 production seed/startup 로직은 변경하지 않았다. 최종 core29 및 main10 직접 검증은 아직 실행/수집 중이다.
- 최종: core98456 actual exit0/29PASS와 main48222 actual exit0/10PASS/0ignored/0filtered. /tmp/cabinet-original-deletion-startup-{usecase-regression,main-final}.log. Existing canonical fixture sentinel은 unchanged이며 legacy roots를 생성하지 않고 거부한다. 보강은 test-only, corrected84 이후 production logic 변경 없음.
- Review/source: scanner1fd3ff65·core516a88e3·Native2629162a·Native tests0609ee96 유지. Corrected84 당시 main7b1f72b3 뒤 test-only 보강 최종 main4c8d923d. Root exclusive→complete discovery→borrowed workspace→operation reload/effects/readback, 별도 journal gate는 child 전에 해제한다. 제한10,000은 기존 migration scan과 같으며 truncation/false-empty 없이 오류다. Core I/O·환경·concrete adapter 없음, main 오류와 Product events는 stable code뿐이다. Source indexes/주요5문서 상태 연결, `git diff --check` PASS. 기존 target/debug 재사용·GUI/Docker/배포 산출물 추가 없음.
- 완료 경계/다음: startup journal discovery/wiring만 scoped 완료. Phase2 전체 gate·삭제 후 restore/backup 인수·Assets·동일 Mac 앱/성능/문서 인수는 미완료다. 다음 task049에서 D1 missing-original restore no-write 및 미래 backup 제외/기존 export 보존을 실제 runtime으로 검증한다. UI 삭제 action 비활성, 전체 A1~A4 Active 유지.
