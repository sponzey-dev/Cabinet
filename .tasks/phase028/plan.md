# 개인 로컬 첨부 수명주기 완결
Status: In Progress — task001~002 완료, task003 Native projection handoff 실행
작성: 2026-10-07 / macOS personal-local / Archive and create

## 1. Goal and Scope

목표는 하나다. 사용자가 기존 Assets 화면에서 미사용 첨부 원본을 안전하게 영구 삭제하고, 중단·재시작·복원·백업 후에도 현재 데이터와 검색이 모순 없이 동작하게 한다.

- 포함: backup apply/rollback/recovery 안전성, old import compensation 소유권, 전체 production writer 참여 확인, 실제 삭제·재시도 runtime, 기존 Assets action, 같은 Mac 앱·성능 검증, 주요 문서 통일.
- 고정 정책 D1: current Document와 archived 포함 current Canvas 참조가 모두 0일 때만 삭제한다. History와 기존 backup/export는 보존한다. 필요한 원본이 없으면 문서 restore는 `BlockedMissingAssets`로 no-write 실패한다. 이후 backup은 삭제된 bytes를 제외한다.
- 제외: MCP, 신규 REST/write API, AI/provider, 서버·협업·SaaS·조직 UI, 신규 import/export 형식, UI 재설계, 타 컴퓨터, 실사용 데이터, 사람 GUI 인증, signing/notarization·최종 RC 승인. Web/iOS/Android/Windows/Linux 구현·인증은 `deferred_future`다. 기존 opt-in REST read/search는 영향 회귀만 수행한다.
- 실행 크기: task 하나는 밀접한 행동 1~2개와 독립적으로 관찰 가능한 완료 조건으로 제한한다. 독립 기능 공백은 후속 후보로 기록하고 이 목표에 자동 편입하지 않는다.

## 2. Current Plan Assessment

- 사용자 보관방식·권장안에 따라 활성 항목 18개를 `.tasks/phase027/`에 이동했다. phase001~026 및 기존 소스 변경은 보존했다. 이동 보관은 별도 복제본이나 원격 백업이 아니다.
- 기준선: [직전 계획](phase027/plan.md)의 task001~014는 각 경계의 scoped 완료다. Migration, 문서/첨부/startup, Canvas, metadata, Search recovery/rebuild/repair, backup snapshot 보호의 구현·증거를 승계하고 다시 개발하지 않는다. 상세 실행 근거는 보관 task가 소유한다.
- 미완료: [직전 task015](phase027/task015.md)는 retained admission, 경로/status/checksum 검증, before/after checkpoint를 구현했다. 그러나 rollback의 target 제거 → preimage rename → marker 정리 중단 복구, recovery discovery/readback, Native projection handoff는 남았다.
- 실패 증거: `restore_checkpoint_resumes_rollback_after_target_removal_or_preimage_rename`는 기록상 FAILED1/exit101이다. 기록상 adapter43 PASS는 이 테스트 1개를 제외한 결과이며 전체 suite PASS가 아니다. Native9 PASS도 해당 source의 영향 회귀일 뿐 현재 앱 인증이 아니다. 이번 계획 작성에서 기능 테스트를 다시 실행하지 않았다.
- 문서 문제: 주요 문서에 오래된 활성 task 링크와 이미 완료된 경계를 미완료로 서술한 반복 요약이 있다. 현재 요약은 통일하고 상세 과거 근거는 보관 기록으로 연결한다. 이전 package receipt는 변경된 worktree 인증으로 승격하지 않는다.
- 직전 계획의 update-mode 문장은 이전 결정의 기록이다. 이번 결정은 archive-and-create이며 목표·D1은 유지한다. 새로운 비가역 제품 정책 결정은 없다.
- task001은 rollback 소유권·재개를 완료했고 당시 고정 source 전체 adapter587 PASS/exit0(ignored helper1), Native23 PASS다. Task002는 complete bounded discovery·검증 전 cleanup 방지·durable status/readback을 adapter63·Native23 PASS/exit0으로 완료했다. Task003은 confirm 반환~projection enqueue의 Native admission gap을 소유한다. 이후 Phase2~4와 앱 인증은 미완료다.

## 3. Architecture and Boundaries

Domain은 자격·상태 전이, UseCase는 expected version/operation identity·실행·복구, Port는 complete 참조/claim/journal/storage/search 계약, Adapter/Infrastructure는 durable I/O와 DTO 매핑을 소유한다. React/Tauri는 backend 결과를 표현하고 UI에서 참조 자격을 재계산하지 않는다.

같은 bootstrap app-root authority를 주입한다. 일반 writer는 shared store gate → workspace exclusive claim → Doc lock 순서를 따른다. Whole-store 변경은 exclusive store/journal authority를 유지한다. authoritative reload부터 효과·readback·파생 handoff까지 lease를 유지하고 nested 재획득 대신 exact issuer/root를 검증한 borrowed proof를 사용한다. Lock/journal은 backup payload로 교체하지 않는다.

current catalog·exact version·Ready association·archived 포함 Canvas current를 authority로 사용한다. History/stale projection/남은 pointer/화면 일부는 현재 참조 증거가 아니다. 문서 current 삭제, 첨부 연결 해제, 원본 삭제는 별도 유스케이스다. Markdown canonical/Milkdown presentation/CodeMirror 원문 modal 계약을 유지한다.

## 4. Cross-Cutting Rules

- C1 경계/설정: Layered/Clean·명시적 DI. 외부 I/O는 port 뒤의 adapter만 수행한다. 환경은 bootstrap에서 1회 읽어 불변 config로 전달한다. 기본 실행은 외부 서버/DB/Git CLI/Node 설치·수동 설정 없이 자동 초기화한다.
- C2 TDD/Tidy: 실제 실패 테스트 → 최소 구현 → review → 직접 영향 회귀. 정리와 동작 변경은 별도 작업/커밋이다. 기존 dirty 변경 보존, 일괄 포맷·자동 commit 금지. Core 테스트는 fake port/config/clock/logger를 주입한다.
- C3 fail-closed/복구: complete-or-error, expected version, exact operation identity, durable checkpoint·readback을 적용한다. busy/reserved/corrupt/redirect/limit/drift는 canonical no-write 또는 명시적 RecoveryRequired다. 소유권을 증명하지 못하는 오래된 cleanup은 최신 변경이나 실제 삭제를 되돌리지 않는다.
- C4 상태/로그: 첨부·복원·삭제의 상태/이벤트/guard/실패/종료와 비중복 재시도를 테스트한다. Product/Field Debug/Development를 분리하고 원문·bytes·제목·경로·secret 비노출. Field Debug는 승인·범위·만료, Development는 production 기본 비활성이다.
- C5 증거/성능: 같은 Mac synthetic profile만 사용한다. command/final exit/fixture/host/source·artifact identity와 excluded/ignored를 기록한다. timeout·출력 없음·옛 receipt는 PASS가 아니다. 데이터 크기/warmup/sample을 명시해 current/history/search/link/attachment metadata와 표준 diff/restore preview p95 300ms를 측정한다. 기본 조회에 body/history 전체 scan 금지.
- C6 문서/UX: PROJECT=요구·지원, README=사용 안내, ROADMAP=장기·유예, SCHEDULE=실행 우선순위, MVP_RELEASE=artifact 증거, plan=활성 범위. 상세 수치·명령은 task/receipt가 소유한다. source.md·계약 header·링크를 변경과 함께 검증한다. root-owned recent shortcuts·마지막 문서 재개·내부 ID 비노출을 유지한다.

## 5. Implementation Phases

### Phase 1 — backup 복원·롤백 중단 안전성
Status: In Progress — task001~002 scoped 완료, Native projection handoff 미완료

- 목표/계층: 기존 restore adapter와 Native runtime에서 rollback 소유권·중단 재개·bounded discovery·readback·reopen/projection handoff를 완결한다. C1–6.
- 먼저 실패할 테스트: target 제거 후 중단, preimage rename 후 중단, marker 정리 중단, 후속 writer 변경/실제 삭제 후 old recovery, whole-store writer 개입, 손상 checkpoint·enumeration 실패, projection handoff 경합.
- 최소 구현: 기존 checkpoint/state를 활용해 operation-owned durable 복구 증거를 도입한다. Missing current만으로 소유권을 추정하지 않는다. 새로운 fencing/admission 계약이 필요하면 소비 port/local adapter 경계에서 실패 테스트로 검증하고 payload/authority와 분리한다. 특정 기법을 테스트 근거 없이 확정하지 않는다.
- 검증: `cargo test -p cabinet-adapters --locked --offline --test local_backup_restore_store_tests --test durable_backup_package_store_tests`에서 미해소 테스트를 skip하지 않는다. Native backup_recovery_runtime_tests, shared_attachment_restore_backup_roundtrip_e2e, phase011_upgrade_backup_restore_e2e, phase012_cross_surface_restart_tests와 변경된 claim 계약의 직접 소비자를 검증한다.
- 완료: 모든 중단 구간은 동일 operation 재시도로 수렴하거나 no-write 격리된다. 최신 변경·삭제를 old rollback이 되살리지 않는다. canonical/status readback과 projection handoff까지 권한이 이어지고 전체 관련 suite terminal PASS·review가 있다.
- 중단: 소유권·전체 discovery를 증명할 수 없으면 RecoveryRequired로 보존한다. 성공 오보고·추정 복구 금지.

### Phase 2 — old import 소유권과 전체 writer gate
Status: Not started — Phase 1 의존

- 목표/경계: backup 복원으로 오래된 import cleanup 권한이 부활하지 않도록 actual publication/compensation 경로를 검증한다. 완료 writer는 재구현하지 않고 production entry별 common authority·old/new asset scope·예약·readback 근거 목록을 닫는다. C1–6.
- RED/최소 구현: restored old owner, reimport된 동일 hash/new owner, legacy/foreign/corrupt intent, pending 삭제 중 import/attach/Canvas/metadata/Search/backup 변경의 no-write 테스트를 먼저 작성한다. Exact live ownership 검증과 idempotent 보상만 보완한다.
- 검증: 관련 import publisher/linker/cleanup·claim/journal·Native import/attachment/backup suites와 `cargo test -p cabinet-adapters --locked --offline`; 변경된 shared usecase/port tests를 추가 실행한다. 성능 gate는 Phase 4로 분리해 제외를 명시한다.
- 완료: 생산 entry 목록의 import/attach/link/unlink/current/restore/startup/Canvas/metadata/archive/Search/rebuild/backup에 우회가 없고 old cleanup이 새 metadata/bytes/association을 삭제하지 않는다.
- 중단: Unknown→empty, 누락 entry, 미확인 종료가 하나라도 있으면 이 단계 미완료이며 삭제 action 비활성 유지.

### Phase 3 — 삭제 runtime과 기존 Assets 연결
Status: Not started — Phase 2 전체 완료 후에만 action 활성화

- 목표/계층: 기존 preview/command를 실제 object/catalog/FTS5/journal 및 startup recovery와 조립하고 기존 Assets에 확인·expected version·operation identity·진행/차단/복구 결과를 연결한다. C1–6.
- RED/최소 구현: 공유 Document/archived Canvas 참조 차단, 미사용 삭제, stale preview no-write, 단계별 중단/ambiguous commit/restart, 동일 operation 재시도, 동일 hash 재등록 후 old replay를 테스트한다. 성공은 object/metadata/catalog/Search absence와 reservation resolve readback 이후에만 반환한다.
- 검증: 영향 Rust/Tauri/TS integration tests, 실제 저장소 재시작 readback. Shell 변경 시 Home/Search/Document/Graph/Canvas/Assets/Backup route 회귀; editor 변경 시 Markdown 무손실 roundtrip/fallback을 포함한다.
- 완료: D1이 실제 runtime에서 성립하고 history/다른 asset/기존 export가 보존된다. 성공 전에 UI selection을 지우지 않고 실패 시 재시도 또는 안전한 격리를 설명한다.
- 중단: writer 우회나 복구 모호성이 발견되면 action 활성화를 보류한다. 새 API나 UI 재설계로 범위를 확장하지 않는다.

### Phase 4 — 같은 Mac 앱·성능·문서 최종 검증
Status: Not started — Phase 3 의존

- 목표: 최신 동일 source의 unsigned 앱/DMG, 격리된 synthetic profile에서 initial → 참조 차단/삭제 → 중단 복구 → restart를 확인한다. C1–6.
- 검증: 작성/첨부/diff/restore/Graph/Canvas/Search/Inbox/backup/초기화/migration와 기존 opt-in REST 영향 회귀. Missing-asset 문서 restore no-write, 미래 backup bytes 제외·기존 package 보존을 actual readback한다. C5 성능과 source/app/DMG identity receipt를 남긴다. 기존 `scripts/build_unsigned_macos_release.mjs`와 현 receipt/probe 계약을 사용하며 실행 전 현재 옵션을 확인한다.
- 문서 감사: 요구→test/receipt 대응, 주요 5문서의 현재/부분/미실행/과거 증거·유예·보관 링크, source index·링크·`git diff --check`를 검증한다. 없는 validate 명령을 gate로 쓰지 않는다.
- 완료: 최신 source의 영향 기능·성능·앱 initial/restart가 terminal PASS이며 문서 상태가 일치한다. 같은-Mac 테스트는 사람 GUI/clean-machine/최종 RC 승인이 아니다. AGENTS의 clean-machine 설치 gate는 별도 릴리스 인증에서 미실행으로 명시한다.
- 중단: hang/locked session/artifact drift를 진단하고 미확인으로 유지한다. 다른 컴퓨터·MCP를 필수 gate에 추가하지 않는다.

## 6. Risks and Decisions

- rollback 자체의 빈 target와 후속 실제 삭제 구별 실패: 참여 writer까지 포함한 durable ownership 증거가 없으면 no-write 격리.
- nested claim/lease gap: exact issuer/root·lock 순서·reload~handoff lifetime을 실제 경합 테스트로 확인.
- restored import owner·숨은 writer: 생산 경로 목록과 old/new ownership 회귀로 차단.
- 부분 성공·false-empty: 전체 discovery, bounded validation, 단계별 readback, RecoveryRequired로 통제.
- 옛 receipt·filtered PASS 오인: 보관 source에 귀속하고 미해소 RED·excluded를 명시.
- 목표 확대·문서 ledger 중복: 이 수명주기만 완료하고 상세 근거는 task/receipt에 보관.

D1은 유지한다. 비가역 제품 계약 변경이 필요하면 해당 행동만 decision gate에서 멈추고 근거·대안을 사용자에게 제시한다. commit은 이번 요청에 포함되지 않는다.

## 7. Definition of Done

- 전체 production writer gate와 backup/import 소유권 보호가 완료된다.
- 참조 중 삭제 거부, expected-version conflict no-write, exact absence·reservation resolve 후 성공이 실제 저장소에서 성립한다.
- 중단/재시작/동일 operation 재시도가 비중복 수렴하며 old recovery가 최신 변경·실제 삭제를 취소하지 않는다.
- History/공유 참조/다른 원본/기존 export 보존, missing-asset restore no-write, 미래 backup 제외가 실제 앱 경로에서 확인된다.
- 최신 source 기능·성능·같은-Mac app/restart 증거와 문서가 일치한다. 미해소 테스트 skip·미실행·옛 receipt를 완료로 표시하지 않는다.

## 8. Next Actions

1. 실행 착수 시 phase027/task015의 미해소 interruption RED를 새 첫 task로 승계한다. Existing code·checkpoint·직접 영향 계약만 조사하고 안전한 rollback ownership부터 완료한다.
2. 그 다음 discovery/readback·Native handoff → old import ownership/전체 writer gate → 삭제 runtime/Assets → 앱·성능·문서 순서로 진행한다.
3. 최초 계획 작성은 보관·문서 정리만 수행했다. 이후 개발 루프에서 task001 구현·검증을 진행 중이다. 앱 인증·commit은 수행하지 않았고 미결 필수 제품 결정은 없다.
