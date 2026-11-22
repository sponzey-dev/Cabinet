# 작업 047: Workspace 원본 삭제 operation 자동 복구
Status: Completed

## 목표
- [x] Phase2/A2: 한 workspace의 완전한 active-operation 목록을 같은 Root 권한 아래 조회·재검증하고 기존 guarded command로 남은 단계를 자동 재개한다.
- 인수 기준: synthetic 실제 journal/bytes/catalog/SQLite에서 여러 중단 operation이 새 runtime의 복구 호출로 완료되고 예약·검색·metadata·원본 부재가 일치한다. Busy/corrupt/limit/incomplete evidence는 zero-work 성공이 아니며 canonical no-write 또는 명시적 deferred/recovery 결과다. 같은 복구 재호출은 새 operation/중복 효과를 만들지 않는다.

## 범위
- 기존 list_active complete-or-LimitExceeded 계약과 immutable operation facts/reload, task046 guarded deletion/presence/같은-root lifetime admission을 재사용한다.
- 예상 경계: recover-original-deletions usecase/DTO 및 집중 fake-port tests, Native original runtime 조립과 actual-store tests/source index. 순서/오류 판단은 usecase, SQLite/파일 연결은 Native/adapter에 둔다.
- 제외: 새 삭제 정책/작업 큐 fairness/서버/API/MCP/UI 활성화. 전체 startup의 모든 persisted workspace discovery/main bootstrap 연결과 missing-original restore·future backup 인수는 후속 task로 분리하되 전체 plan 요구에서 제외하지 않는다.

## 검증
- [x] RED: manual retry 없이 workspace recovery로 multiple interrupted records가 완료되는 실제 행동부터 실패 테스트를 확인한다.
- [x] GREEN: retained Root→complete list→exact identity reload/guard→same operation remaining effects와 repeat recovery를 검증한다.
- [x] REVIEW: partial lists/unknown evidence의 false-empty 금지, 관련/독립 참조와 metadata drift, claim lifetime, path-free stable 결과·로그 및 startup 후속 범위를 확인한다.
- 명령: 집중 usecase/Native suites를 --locked --offline -j1/--test-threads=1로 순차 실행. 현재 target/debug와 같은 Mac synthetic만 사용.

## 결과
- 선행: task046 원본 preview/command 조립은 actual Native126 PASS, adapter library167/catalog19와 private completion4 PASS로 scoped 완료했다. Startup 또는 Phase2 전체 완료로 확대하지 않는다.
- 현재 근거: repo list_active는 모든 active record를 반환하거나 LimitExceeded/CorruptedRecord를 반환하며 prefix를 성공으로 내보내지 않는다. Task046의 search-trigger partial failure→same-operation manual replay는 실제 재시작 근거다. 다음은 이를 workspace recovery usecase로 자동화하는 RED다.
- RED: Session15920 actual exit101, 0PASS/1FAIL/10filtered. 실제 SQLite trigger로 original2개를 RecoveryRequired로 만든 뒤 workspace recovery가 unavailable로 실패했다. /tmp/cabinet-original-deletion-workspace-recovery-red.log. Compile 실패가 아닌 기대 행동 실패이며 Startup/UI 연결은 없다. 전체 A1~A4 목표는 Active 유지.
- GREEN 중간: pure recovery/usecase 직접 session28192 actual exit0, 삭제24+preview3=27PASS/0ignored/0filtered. Single claim·repeat0·busy·corrupt/storage/limit/schema error·전체 reload 뒤 effects·중복 reservation·Document/Canvas/unknown/version drift deferred·zero limit을 검증했다. 로그 /tmp/cabinet-original-deletion-workspace-recovery-usecases.log.
- Native 첫 GREEN: session67246 actual exit0, 13PASS/0ignored/0filtered, /tmp/cabinet-original-deletion-workspace-recovery-native.log. 기존 command10 + multiple-operation recovery + 실제 limit/corrupt canonical 보존 + busy-before-missing-index. 대기 뒤 정상 종료했으며 host 장애 원인 또는 안정성을 입증한 것은 아니다.
- 확인된 대기: session67246 재poll에서 terminal 결과 없음. Cargo93312 및 자식 rustc94956은 실제 live이며 최근 대기 상태/CPU0이다. 원인 확인용 sample57368은 이후 exit0로 종료했고 rustc main은 compiler worker pthread join 대기다. 수집된 상위55줄로 worker 대기의 최종 원인이나 syspolicyd 인과를 확정할 수 없다. 빈 출력만으로 hang/종료를 단정하지 않으며 중복 빌드·재시작·프로세스 종료를 하지 않았다. 다음 턴은 같은 Native67246 handle을 먼저 확인한다.
- 최종 GREEN/review: test-only 보강 뒤 usecase92059 actual exit0/29PASS(26삭제+3preview), Native30280 actual exit0/13PASS/0ignored/0filtered. 재조회 version/state drift·foreign workspace·다른 operation의 duplicate asset은 no-write; 실제 Search failure가 계속되면 completed0/deferred2로 예약을 보존하고 trigger 제거 후 completed2/반복0이다. 로그 /tmp/cabinet-original-deletion-workspace-recovery-{usecases,native}-final.log.
- 고정 production source: recovery usecase bcca72327f5dc01338164f5c942773ec9868eebfee2da5cad86f78ea2eb8638f, Native runtime c218ffb8fe7fda5b28cce291a915f0638900faa2370dca9ce34a3a8e02c5319e, 최종 Native test 7e1b6be0120ce55a9475795068634d04340906aa66ee287c5aa1e11098d31f9e. Root acquisition precedes selected connection, borrowed leases cannot outlive owner, all-list validation/reload precedes effects, core contains only ports/domain and stable errors. 신규 환경/정책/API/UI 없음. `git diff --check` PASS. 기존 target/debug 재사용, 추가 산출물/삭제 없음.
- 완료 경계/다음: task047 workspace recovery만 완료. 다음 task048은 journal-only workspace를 포함하는 전체 startup discovery/wiring이며 backup/restore·Assets·앱 인수는 별도 남은 목표다. 전체 A1~A4 목표 Active, Phase2 전체 완료 아님.
