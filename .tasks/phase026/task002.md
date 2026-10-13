# 작업 002: 일반 문서 복원의 common mutation authority
Status: Completed

## 목표와 범위
- [x] standalone 및 Native 일반 restore가 same-root Root→Doc lease와 전체 old/new 참조 scope를 effects/compensation/readback/handoff까지 유지한다.
- [x] borrowed guards는 실제 취득한 claim origin·local namespace·workspace/document를 검증하고 nested acquisition을 피한다.
- 제외: normal create/update/delete/capture/migration, legacy import, Canvas/Search/backup writer, 삭제 runtime/UI/package.

## 방법 선택
- 현재 순간: 일반 Local/Native restore의 Root→Doc·전체 참조 scope와 exact borrowed origin을 구현했다. 501개 baseline 및 shared package 전체 회귀까지 terminal exit0로 통과했다.
- 대상 언어·실행 단위: Rust common guard/local claim/restore adapter 및 Native restore composition, actual synthetic 저장소.
- 지배적 위험: 삭제 예약 중 과거 원본 재연결, Root 없이 borrowed Doc로 쓰기, foreign-root guard와 nested lease.
- 선택한 방법론·패턴: actual OS claim/reservation no-write RED, origin-bound borrowed authority, complete physical/version scope와 기존 restore 보상 재사용.
- 검증 근거·종료 기준: busy/reserved/corrupt/foreign authority no-write, old/new targets·unrelated reservation, expected-version/replay/compensation/restart와 lease-held handoff; shared/public 변경 영향 회귀 및 문서.

## 검증
- [x] RED: 실제 Root lease 중 restore가 Fresh revision4를 생성하는 FAIL(exit101); borrowed origin API 미존재 compile RED도 확인.
- [x] GREEN: Root→Doc·complete scope·exact origin/local namespace, busy/target/previous/corrupt no-write 및 unrelated 허용; adapter24/core8/Native30 집중 통과. 501-baseline 포함 adapter470/usecase579 전체 PASS(exit0).
- [x] REFACTOR: 별도 구조 정리 불필요; 기존 restore 보상/상태 흐름을 보존하고 borrowed/owned 진입만 조립했다. 최종 shared 회귀 PASS.
- [x] DOCS: common/local/public/source indexes·주요5개와 plan/context/state 동기화; index230 paths·주요 문서67 links 유효.
- [x] REVIEW: 이전 current/history 보존·legacy unknown no false-empty·compensation/replay·origin·전체 효과 lifetime을 실제 source와 대조; diff check 및 대상 debug/TODO 검사와 전체 회귀 통과.

## 결과
- 변경: exact issuing-port identity와 local namespace 비교, standalone Root→Doc 및 complete physical/version/preimage scope, Native outer Root/borrowed guards; 검증 완료.
- 테스트: RED cabinet-normal-restore-root-red.v4jrJvorOP; origin core8·adapter24·Native30 집중 PASS. Native log cabinet-normal-restore-native-canonical.GVks1L4pzw. `cargo test -p cabinet-usecases --locked --offline --jobs 2` 579 PASS/failed0/ignored0(exit0), log cabinet-normal-restore-usecases-all.ksXT7VwV4N. adapters 동일 명령 470 PASS/failed0/ignored1(exit0), log cabinet-normal-restore-adapters-all.Al11MQ2H57; ignored workspace_claim_child는 부모가 실행하는 helper다. 501-baseline 및 기존 restore 보상 unit9 포함 PASS, warnings0.
- 문서: common guard/local namespace/normal restore module·public API·4 source indexes와 주요5개 동기화, path/link 및 diff check PASS.
- 위험/다음: Phase1 다른 writers와 실제 원본 삭제는 미완료; task001 shared467/Native29는 변경 전 기준선이다. 다음 create/update는 Doc-only이고 본문 projection만 갱신한다. update의 승계 attachment_state와 Ready marker 새 version 일치도 다음 task 인수 기준이다. exact-origin API는 주소를 비교하므로 provenance adapter는 현재 Local claim처럼 non-zero-sized여야 한다.
