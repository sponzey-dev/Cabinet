# 작업 045: 최신 전체 저장 안전성 A1 gate
Status: Completed

## 목표
- [x] Phase1/A1: 고정 production inventory의 미확인 계약 0과 동일 구현의 전체 port/usecase/adapter 및 Native 소비자 PASS를 실제 종료 근거로 판정한다.
- 인수 기준: task001/042의 고정 entry와 후속 계약을 대조하고 필요한 전체 회귀가 terminal PASS, ignored/filtered의 이유와 실행 근거가 분류되며 source가 일치한다. 실패·미실행은 A1 완료가 아니다.

## 범위
- 새로운 구현/용량 정책 없이 전체 port/usecase/adapter gate와 고정 inventory 요구→계약/test 대응. 현재 문서 publication은043, Graph·Capture control·Root barrier는044를 승계한다.
- 문서 경계: 활성 plan/state의 오래된 현재/다음 checkpoint 표현만 정정한다. 과거 실패 수치·task 증거는 보존하며 production/source index는 실행 중 변경하지 않는다. 실제 종료 뒤 주요5문서와 source index의 현재 A1 상태를 동기화한다.
- Native32089 14suites/242PASS/p95262ms, 20warmup200sample/debug/serial 결과는 동일 compiled source에만 승계한다. 기본 원본 삭제 action과 Phase2는 A1 판정 전 비활성 유지.
- 제외: 재보관/commit, 새 writer inventory 확장, 성능 기준·표본 축소, MCP/API/타 컴퓨터/실사용 profile/GUI 실행.

## 검증
- [x] 전체: `cargo test -p cabinet-ports -p cabinet-usecases -p cabinet-adapters --locked --offline -j 1 -- --test-threads=1`; 기존 target/debug, same-Mac synthetic.
- [x] SOURCE/REVIEW: 고정 매핑과 직접 소비자 포함 확인, 시작/종료 지문·actual counts/ignored/filtered·`git diff --check`를 기록한다. Helper는 부모 실제 실행 여부, 개발 진단은 acceptance와 별도 분류한다.
- [x] A1 판정: 전체 결과+현재 Native 근거+production mapping을 모두 충족해야 완료. Task044 scoped PASS를 전체 gate PASS로 확대하지 않는다.

## 결과
- 전체 gate PASS: Cargo82606와 shim82605 각각 실제 exit0. 종료 감시56517의 두 이벤트 fflags2248146944/raw_wait_status0/exit_status_present=true/exit_code0을 확인했다(도구430203). 감시 자체 exit0와 Cargo exit0를 구분했다.
- 로그: `/tmp/cabinet-a1-full-storage-gate.log`, 296 Running/Doc-test 대상과296 종료 요약 일치, 1649PASS/0FAIL/4ignored/0filtered/0warnings. Adapter896/ports133/usecases620 PASS. Library·integration·doc-test 전체 자동 발견 유지.
- Ignore 분류 완료: 개발용 actual-port/current/create timing 진단3은 인수 gate가 아니다. Helper `workspace_claim_child`1개는 부모 `another_process_holds_the_same_lease_and_process_exit_releases_it` actual PASS와 --ignored --exact/격리 root stdin/ready·경합·child exit·lease 재취득 소스를 대조했다. 누락된 제품 테스트가 아니며 진단 decoder2PASS는 제품 수에 합산하지 않았다.
- SOURCE: 종료 시 adapter7c8b7cc5ab480affcd1dcd7a9bbf1bdc4091c2bd4497383acc00b8667bfbcb0a/Native0f386fa9de3914b36c153d0f27f012581bdb18a0bce92e2128556415122fecd6는 Native32089 시작·종료와 동일. Core4 aggregate d514f7998cc646300c8eb835170e755ed2c8dc749a7e024dccac3b91f5ca6c76/core bfe37771(clean), Cargo.toml fa146d4de43fb5482699e08d17b45fd65353b2549a10a343e7b766a33fce8d99/Cargo.lock73e5f33959987b8c807c039498d53e98cc774bf4ceb7adc263fe403e40ce9703도 재개 시 지문과 동일. Launch 시점에 수집하지 않은 지문을 launch 증거로 주장하지 않는다.
- Native 승계 PASS: `/tmp/cabinet-generation-directory-native.log`,32089 actual exit0/242PASS/14suites/0ignored/0filtered, QuickCapture p95262ms≤300(20warmup200samples/debug/serial). Window p95243/267/263/253/235ms와 max951ms 보존. 이전310/324ms 등 실패는 각 소유 task/log에 보존한다.
- 대기 진단: shim은 출력 전달 전 로그0bytes를 유지했지만 같은 Cargo의 compiler→adapter→ports→usecases→rustdoc 진행을 실제 확인했다. Import31713 sample exit0/86samples/_dyld_start·peak96KiB와 association30461 종료 직전 sample 실패는 과거 관찰이며 테스트 PASS 또는 OS 원인 증거가 아니다. Kqueue decoder 자기 child0/7 진단2PASS는 별도 근거로 유지한다. 재실행·signal·GUI·OS 설정 변경 없음.
- REVIEW/A1 PASS: 고정9 production entry와042의6개 잔여 분류를 아래 전체 gate/Native 계약에 대조했다. 미확인 current publication은043, Graph/control/Root barrier는044에서 닫혔으며 나머지 계약을 재개발하지 않았다. 미확인/실패 매핑0, 최신 전체 회귀와 현재 Native PASS로 Phase1/A1을 완료한다. 이것은 Phase2/3/4 또는 host/power-loss 인증이 아니다.
- 문서: 주요5문서·plan/state·source index의 현재 상태만 동기화. 이전 checkpoint·실패 수치는 보존. 종료 이후 doc-only 변경 전후 Rust/TOML 소스 지문8e1d02ab7f12e6b8ae142e7aeceaa250fd496cd443cd2fdf6ec664d913a7e7f5를 확인하며 aggregate의 문서 변경을 compiled source drift와 혼동하지 않는다.
- 다음: task046의 원본 삭제 preview/command Native 조립과 실제 격리 저장소 검증. 삭제 UI는 Phase2 gate/Phase3 연결 전 계속 비활성.

## 고정 inventory의 gate 대응

Task001의9개 entry와 task042의6개 잔여 분류를 유지한다. 아래 대응은 source/index 및 실제 Native 로그와 대조한 검증 범위이며, 최신 전체 gate와 동일 source Native를 모두 확인하여 A1 PASS를 판정했다. Current publication은043, Graph/control/Root barrier는044로 닫았고 동일 계약을 재구현하지 않는다.

| 기존 production entry | 전체 adapter/계약 대상 | 같은 source Native32089 소비자 |
| --- | --- | --- |
| Authoring/canonical mutation | create/update/restore revision runtime, document repository/current revision/catalog/pointer, journal, guarded commit 및 Root→Doc authority | authoring41/mutation17 PASS |
| Document asset link/unlink | mutate attachments/current attachment projection/reference reader/asset mutation guard; Ready·exact version·공유 원본 보존 | document_assets17/attachment17 PASS |
| Canvas mutation/startup Graph | durable/guarded Canvas repository, archived-inclusive reference reader/graph handoff | Canvas16/global Graph7 PASS |
| Import execute/inline/status/cancel/startup | durable import journal/owned metadata/live epoch/linker/source/object publisher; candidate leased reload | import28 PASS; archived Canvas·old owner·reserved bytes·busy status 포함 |
| QuickCapture/Inbox | Capture store/index/runtime의 borrowed exact authority/control completion, root generation barrier | QuickCapture18/Inbox11 PASS; p95262ms/20warmup200sample |
| Projection worker/reindex/reconcile/cold Search/repair | durable work/repair/search generation, composite/Graph store, current catalog; selected FTS5 whole-store/no-active journal/sidecar는 Native 경계 | projection38/repair12 PASS; cold/busy/read-only/sidecar 포함 |
| Backup create/confirm/run/restore/cancel/startup | backup package/store/restore store와 retained WorkspaceSnapshot, cleanup/rollback/status durable readback | backup5/recovery6 PASS |
| Bootstrap document migration | migration/current repository/catalog/version store; whole-store+journal snapshot 유지 | migration9 PASS |
| Preferences/credentials/private intent/diff/query | task001의 payload 밖·비참조 authority 분류 승계. Diff/query는 writer authority 아님; hidden repair는 위 entry의 guard 검증에 포함 | global Graph/projection/Inbox/import 소비자에 포함; 새 inventory 추가 없음 |

- Ignore 분류 SOURCE: adapter의3개 library ignore는 current/create/capture 단계 timing 진단으로 인수 gate가 아니며, Native 전체 성능 표본을 대체하지 않는다. Integration의 `workspace_claim_child`1개는 부모 `another_process_holds_the_same_lease_and_process_exit_releases_it`가 `--ignored --exact`로 자기 격리 root를 stdin 전달하고 ready→경합→child exit→lease 재취득을 assertion한다(소스267–316/423–438). 부모의 이번 전체 실행 actual PASS를 종료 로그에서 확인하여 최종 분류를 완료했다.
- Native 로그 재대조: actual242PASS/0FAIL/0ignored/0filtered/14summaries. Window p95243/267/263/253/235ms, max951ms를 보존한다. 이 검증은 현재 A1 소비자 범위이며 Phase2 삭제 runtime 또는 Phase4 앱·host 안정성 인증이 아니다.
