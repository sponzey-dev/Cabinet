# 개인 로컬 첨부 삭제 기능 완결과 문서 통일
Status: In Progress

## 1. Goal and Scope

macOS 개인용 로컬 앱에서 첨부 원본 영구 삭제를 안전한 실제 사용자 기능으로 완성하고, 기존 핵심 기능의 회귀 검증과 주요 문서의 상태·근거를 통일한다. 기능 추가 목록이 아니라 하나의 데이터 수명주기 완결을 목표로 한다.

- 포함: REQ-04 삭제의 실제 current 참조 조회, 저장소/Search 검증, 공통 mutation 조정, 재시작 복구, 기존 Assets/Tauri 연결. REQ-02~14 및 기존 opt-in REQ-21 read/search는 변경 영향 회귀만 확인한다.
- 승인 정책 D1: current Document와 current Canvas 참조가 모두 0일 때만 삭제한다. archived Canvas의 current 참조도 포함한다. history는 보존하고 삭제 bytes가 필요한 문서 restore는 `BlockedMissingAssets`로 write 없이 거부한다. 이후 backup은 삭제 bytes를 제외하고 이미 내보낸 backup/export는 바꾸지 않는다.
- 제외: MCP, 신규 REST route/write API, AI/provider, shared/server/SaaS/협업, 새 import/export 형식, 타 플랫폼·다른 컴퓨터, UI 재설계, 실사용 데이터, 사람 GUI 인증, 서명/notarization/최종 RC 승인.

## 2. Current Plan Assessment

- 처리: 사용자가 보관방식의 권장안을 선택하여 Archive and create. 활성 기록 7개를 `.tasks/phase022/`에 이동 보관했고 phase001~021은 유지했다. 이동 보관이며 별도 복제·원격 백업은 아니다.
- 승계 근거: `phase022/task001.md`의 UseCase 기준선 48/48, task002의 command 17/17 및 관련 계약/회귀 25/25, task003의 OS claim 5개와 부모가 실행한 subprocess helper, task004의 durable journal 10/10 기록이 있다. 해당 코드와 테스트 존재를 확인했으나 이번 계획 작성에서는 재실행하지 않았다. 과거 task 완료를 새 phase 완료로 복사하지 않는다.
- 계획 수립 시 기준선: command/claim/journal과 관련 Port/Domain 계약은 존재했다. 이후 Phase 1의 task001/002에서 actual complete reference reader와 exact Search presence를 구현·검증했다. 참여 writer 조립, Tauri/Assets end-to-end 및 최신 packaged evidence는 아직 없다.
- 문서 문제: 기존 plan의 Next Actions와 state/context는 이미 완료된 task를 다음 작업으로 가리킨다. PROJECT/MVP_RELEASE의 일부 “command 미완료/미착수” 표현도 구현 기록과 다르다. 새 계획과 주요 문서에서 현재 구현·기록된 focused 검증·현재 artifact 미검증을 분리한다.
- 마지막 package receipt는 phase020 Task 020의 당시 source/artifact 근거다. 이후 변경된 worktree 또는 새 삭제 flow의 인증이 아니다.
- 가정: 기존 feature/dirty worktree와 모든 사용자 변경은 보존한다. 작업은 1~2개 밀접한 행동의 작은 task로 실행하고 phase는 독립 검증 가능한 경계로 유지한다. 별도 제품 결정은 없다. 독립적인 새 기능 공백은 자동 편입하지 않고 후속 결정 대상으로 남긴다.

## 3. Architecture and Boundaries

Domain은 삭제 자격·상태 전이를, UseCase는 expected version/operation identity/복구 순서를 소유한다. Port는 완전한 참조 조회·claim·journal·object/catalog/Search 계약을 제공한다. Local adapter는 실제 durable I/O를 구현한다. Tauri/React는 기존 Assets action과 확인/결과만 연결한다. current catalog와 일치하는 revision/attachment projection 및 Canvas current record만 참조 authority이며 history, stale projection, UI 목록으로 대체하지 않는다. bootstrap에서 한 app-root/workspace mutation authority를 주입하며 공통 계층에 macOS·프레임워크·경로 타입을 누출하지 않는다.

## 4. Cross-Cutting Rules

- C1 경계/설정: Layered/Clean, port 기반 외부 I/O와 명시적 DI. 환경은 bootstrap에서 1회만 읽고 검증 객체를 주입한다. 새 수동 설정이나 설치 앱의 외부 서버/Git CLI/Node 요구를 만들지 않는다.
- C2 TDD/Tidy: 실패 테스트→최소 구현→정리→회귀. 동작 없는 정리와 기능 변경을 분리하고 기존 dirty 변경을 덮어쓰거나 일괄 정리하지 않는다.
- C3 삭제/복구: expected version과 완전한 current 참조를 claim 안에서 재검증한다. stale/unknown/limit/query/conflict는 fail-closed. 첫 destructive write 전에 durable reservation을 저장하고 resolve 전에는 새 참조·불일치 backup·stale Search 재등장을 막는다. 부분 실패는 exact checkpoint `RecoveryRequired`, 같은 operation 재시도는 idempotent다. 성공은 object/internal metadata/catalog/Search의 정확한 absence readback과 reservation resolve 뒤에만 반환한다.
- C4 참여 경계: attach/import/link/unlink/restore, Canvas current mutation, asset metadata/archive 변경, asset Search worker/rebuild, backup 생성·적용과 삭제의 모든 production 진입점을 같은 claim/reservation 정책으로 조립한다. lease 중첩·다른 프로세스·재시작도 검증한다. metadata writer 포함 근거는 task002의 재시도 version drift 테스트다.
- C5 로그/상태: 순수 명시적 상태머신과 안정적인 오류 코드. Product/Field Debug/Development Log를 구분하고 원문·bytes·제목·원본 경로·credential을 남기지 않는다. 일반 UI에 내부 ID/Git 용어를 노출하지 않는다.
- C6 검증/성능: fake 계약과 실제 adapter/runtime/package 증거를 구분한다. synthetic 같은-Mac profile만 사용하며 영향 경계의 focused suites를 실행한다. current 조회·history·검색·링크·첨부 metadata·표준 diff/restore preview p95 300ms 목표의 회귀는 host/데이터 크기/sample을 기록한다. 조회는 body/history 전체 scan을 기본으로 하지 않는다.
- C7 문서: PROJECT=요구/지원 상태, README=사용자 기능/실행, ROADMAP=장기 방향/유예, SCHEDULE=현재 우선순위, MVP_RELEASE=artifact별 evidence, plan=실행 범위. 영향 source/test의 `source.md`, 조건부 module header와 public 계약을 같은 task에서 동기화한다. 인덱스는 탐색 캐시이며 실제 source/test로 검증하고 path/link/누락/중복을 확인한다. generated/vendor/build output은 제외한다.

## 5. Implementation Phases

### Phase 1 — 실제 current 참조와 삭제 검증 adapter
Status: Complete — task001 current reference + task002 exact Search presence/cleanup; focused and release p95 evidence verified

- 목표/경계: complete current Document/Canvas reference reader와 exact Search presence adapter를 완성한다. current 문서 존재·version·revision·attachment marker의 일치, archived Canvas current 참조, workspace 격리와 bounded complete query를 Port/Local adapter에서 보장한다.
- TDD/검증: zero/referenced, history-only, stale/applying/missing marker, 잘못된 schema/손상, 상한 초과 및 Search positive/error를 실제 synthetic 저장소에서 테스트한다. 관련 `cabinet-adapters` focused suites와 기존 preview/command 계약을 `--locked --offline`로 실행한다.
- 완료: 불완전한 조회는 0으로 바뀌지 않고 완전한 참조 수만 반환한다. Search exact identity absence와 오류를 구별하며 이력/본문 전체 scan에 의존하지 않는다. C1–3, C6–7.
- 중단 조건: authority 간 계약 불일치가 제품 정책 변경을 요구하면 해당 결정만 요청한다. 임시 느슨한 fallback으로 삭제를 허용하지 않는다.

### Phase 2 — 공통 mutation 조립과 재시작 복구
Status: In Progress — shared mutation/reservation participation integration begins

- 목표/경계: 기존 claim/journal adapter를 C4의 실제 runtime 경로에 조립한다. 미완료 reservation과 exact checkpoint를 startup/명시 재시도에서 안전하게 읽고 삭제를 수렴시킨다. 백업 적용이 journal/claim authority를 덮어쓰거나 잠금을 바꾸지 않도록 경계를 명시한다.
- TDD/검증: object/catalog/Search 및 journal 경계마다 중단/ambiguous commit을 주입한다. attach/restore/Canvas/metadata/Search rebuild/backup과 삭제 interleaving, 독립 process claim, restart readback, nested lease 충돌을 deterministic integration tests로 실행한다.
- 완료: 모든 참여 writer가 동일 authority를 사용한다. pending reservation 중 새 참조·불일치 backup·stale Search 재등장이 없고, 같은 operation은 중복 효과 없이 수렴한다. history/다른 asset/기존 export는 보존된다. 삭제 뒤 backup과 missing-asset restore는 D1을 따른다. C1–7.
- 중단 조건: 누락된 참여 경로 또는 복구 불확실성이 있으면 기능을 성공/완료로 승격하지 않는다.

### Phase 3 — 기존 Assets 연결과 같은-Mac 기능 회귀
Status: Not started

- 목표/경계: preview와 별도 command를 기존 Tauri/Assets action에 연결한다. 명시적 원본 삭제 확인, 정확한 expected version/operation identity, 참조 차단과 재시도 결과를 표시한다. 화면 재설계나 신규 API를 추가하지 않는다.
- TDD/검증: Rust/Tauri/TypeScript 영향 suites와 packaged smoke 계약을 검증한다. 같은 source identity의 fresh unsigned app/DMG를 synthetic 같은-Mac profile에서 initial→삭제→restart로 실행하고 object/catalog/Search/current refs/history readback을 확인한다. 문서 저장/첨부/diff/restore/Graph/Canvas/Search/Inbox/backup/migration 및 기존 opt-in REST read/search의 영향 회귀와 C6 성능을 확인한다. MCP workspace aggregate는 gate가 아니다.
- 완료: 미사용 원본 삭제 성공, current Document/Canvas 참조 거부, stale/conflict no-write, 중단 후 recovery, missing-asset restore no-write와 미래 backup 제외가 실제 앱 경로에서 검증된다. source/app/DMG identity와 종료 상태가 receipt로 대응한다. 다른 컴퓨터·사람 GUI·최종 RC 통과를 주장하지 않는다. C1–7.
- 중단 조건: hang/timeout은 성공으로 간주하지 않고 stage와 종료 원인을 진단한다. 잠긴 세션이나 artifact 변경이면 해당 검증을 미확인으로 남긴다.

### Phase 4 — 주요 문서와 최종 완료 감사
Status: Not started

- 목표/경계: PROJECT/README/ROADMAP/SCHEDULE/MVP_RELEASE를 각 소유 역할에 맞춰 최종 동기화한다. 기준선은 phase022 근거, 새 결과는 실제 새 task/receipt로 연결하며 상세 로그를 복제하지 않는다.
- 검증: REQ ID, active/archive 링크, 구현/검증/유예 용어, 날짜·source/artifact identity를 교차 확인한다. `git diff --check`, source index path/누락 검증 및 `plan_workspace.py validate`를 실행한다.
- 완료: 같은 기능을 한 문서에서는 완료, 다른 문서에서는 미착수라고 하지 않는다. 부분 구현/미확인 항목과 historical evidence를 명시하며 모든 Definition of Done을 실제 근거로 감사한다. C7.

## 6. Risks and Decisions

| 위험/결정 | 통제 |
| --- | --- |
| truncated association listing을 complete로 오인 | current revision/marker와 complete bounded query를 결합, 초과/불일치 오류 |
| 참여 writer 누락·중첩 claim·다른 process | production entry 목록을 task 근거로 대조하고 interleaving/child-process 검증 |
| journal 손상/부분 효과/backup apply 충돌 | fail-closed exact checkpoint, immutable CAS, authority 보존 및 restart readback |
| 삭제 asset을 history에서 복원 | D1의 BlockedMissingAssets no-write 유지; history 재작성 금지 |
| 옛 테스트 수치와 package 인증 혼동 | source-focused, historical, packaged evidence를 구분하고 receipt identity 대조 |
| 조사 중 독립 기능 공백 발견 | 별도 결정 대상으로 기록; 현재 목표 자동 확장 금지 |

## 7. Definition of Done

- actual current 참조 guard, shared claim/reservation, exact absence readback과 모든 중단 지점의 idempotent recovery가 source/계약/통합 테스트에 일치한다.
- current 참조가 남은 원본은 지워지지 않으며 history·다른 참조/asset·기존 export를 보존한다. 미래 backup 제외와 missing-asset restore no-write가 검증된다.
- 기존 Assets 앱 경로와 영향받은 개인 로컬 핵심 기능이 latest-source focused 및 같은-Mac synthetic package/restart에서 통과한다. 미검증을 완료로 표시하지 않는다.
- 주요 문서·source indexes가 실제 결과와 일치하고 유예 범위를 release gate로 만들지 않는다.
- 계획은 Unicode 12,000자·200줄 목표 이내이며 모든 phase의 완료 근거가 있다. 계획 작성 완료와 기능 개발 완료는 별개다.

## 8. Next Actions

1. Phase 1의 actual current 참조/Search 계약 결과를 사용하되 아직 앱 삭제 flow 인증으로 승격하지 않는다.
2. Phase 2에서 참여 production writer 목록을 source 근거로 확정하고 공통 claim/reservation을 연결한다. 첫 task는 target-aware reservation guard와 실제 claim/journal 경계다.
3. Phase 3의 실제 앱/회귀 검증 뒤 Phase 4에서 문서와 완료 조건을 최종 감사한다. 현재 실행은 사용자의 run-development-loop 목표에 따르며 commit/배포 승인은 포함하지 않는다.
