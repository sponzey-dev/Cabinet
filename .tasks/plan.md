# 기존 macOS 앱 실사용 준비 — 개발 계획

Status: Achieved — 2026-11-30, [최종 감사](task0021-0001.md)
작성: 2026-11-03 / Archive and create / macOS personal-local
보관: 사용자 선택에 따라 완료된 첨부 A1~A4 기록 117개를 [phase030](phase030/README.md)에 이동했다. 기존 phase001~029는 유지한다.

## 1. Goal and Scope

단일 목표: 같은 Mac의 격리 workspace에서 **빠른 기록→문서 편집·첨부→검색/관계 탐색→이력 비교·복원→백업·종료·재시작**을 실제 입력과 durable readback으로 확인하고, 그 여정에서 재현된 기존 기능의 결함과 사용자 안내를 마감한다.

- 사용자 확정: [DEC-PRODUCT-01/DEC-PRIORITY-01/DOC-09](../.docs/decisions/product-direction.md). 개인용 macOS 우선, 현재 file-backed LocalVersionStore 유지, Git 전환은 별도 후속 결정이다.
- 포함: REQ-01~14의 기존 기능과 REQ-25/26, 기존 opt-in REQ-21/23의 영향 회귀. [CASE-MAC-001~010](../.docs/plans/macos-personal-readiness.md)의 자동 계약·사람 입력·오류 안내·재시작을 구분해 검증한다.
- 제외: 다른 컴퓨터/clean-machine, 실제 개인 workspace와 원본·backup, production Keychain 실제 계정, 서명/notarization/updater·공개 배포/최종 RC, Git migration, 신규 파일 형식/API/write/원격 listener, MCP·AI·plugin·고급 import/export·서버/협업/조직/과금·타 플랫폼.
- 예외: 2026-11-24 사용자 승인에 따라 workspace backup 복원 기록에 재생성 진행 상태를 추가한다. 기존 기록을 읽을 수 있어야 하며 원본 적용 검증 뒤에만 전이하고, 검색·Graph 재생성과 durable readback 완료 전에는 완료로 표시하지 않는다. 중단 시 원본을 보존하고 같은 작업을 복구·재개한다.
- 기존 A1~A4 완료를 취소하거나 재개하지 않는다. [완료 계획](phase030/plan.md)·task/receipt는 당시 source의 증거다. 새 계획은 별도 결과로 판정한다.
- 작업 단위는 하나의 계약에서 검증 가능한 행동 1~2개다. 입력/첨부/탐색 또는 복원/삭제/복구를 한 task에 모두 넣지 않는다. 실제 실패가 없는 경계를 추측으로 다시 구현하지 않는다. 이 문서 작성은 구현·앱 실행·commit 완료가 아니다.

## 2. Current Plan Assessment

기준 프로젝트 계획은 [.docs/plans/plan.md](../.docs/plans/plan.md)의 READY-01~05다. 상세 판정은 [실사용 인수 명세](../.docs/plans/macos-personal-readiness.md)가 소유하며 이 실행 계획은 중복 명세 대신 연결한다.

| 목표/인수 기준 | 기준 문서 경로·절/ID | 대조·사용자 결정 | 실행 연결 |
| --- | --- | --- | --- |
| AC-01 기준선·격리·자동 초기화 | 프로젝트 계획 READY-01, CASE-MAC-001, REQ-01/14 | 일치. 같은 Mac synthetic만 사용한다는 승인 범위 유지 | Phase 1 |
| AC-02 실제 기록·자료 정리·탐색 | READY-02, CASE-MAC-002/003/004, GOAL-01/02/05 | 일치. DEC-PRIORITY-01의 실제 입력 포함. 자동 DOM 성공과 사람 IME/hotkey를 구분 | Phase 2 |
| AC-03 비교·복원·삭제·중단 복구 | READY-03, CASE-MAC-005/006/008, DATA-01~10 | 일치. 기존 D1·expected guard·append-only·같은 operation 보존 | Phase 3 |
| AC-04 종료·재시작·기존 REST·안내 | READY-04, CASE-MAC-007/009 및 010 안내 부분 | 일치. 창 닫기=숨김 유지, 명시 종료 별도. 신규 API/실제 credential 없음 | Phase 4 |
| AC-05 같은 기준 최종 인수 | READY-05, CASE-MAC-010 최종 감사, QUAL-01~16와 topology 계약 | 일치. 조건별 기존 품질 목표·실제 증거 필요. 공개 RC로 확대하지 않음 | Phase 5 |
| 저장소·제품 경계 | 제품 개요 범위, 기능 지도 REQ-07/15~24, DOC-09 | 2026-11-02 사용자 답변 재사용: 현재 저장소 유지, 후속 확장 분리 | 전 단계 |
| 기존 계획 처리 | 완료 A1~A4 / 2026-11-03 보관 질문 | 사용자 답변 “phase030에 보관 후 새 계획 (권장)”. 117개 이동·29개 phase 유지 | 보관 및 링크 정합성 |

계획 수립 기준선: [검증 기록](../.docs/release/evidence.md)의 2026-10-13 task077은 당시 제품 증거다. 당시 TS·Rust 승계·성능·package/restart는 이 계획의 새 PASS가 아니다. 문서/색인 변경 뒤 source fingerprint 일치를 가정하지 않는다. 현재 실행 결과는 task-list와 연결 진행 문서가 소유한다.

현재 요청과 기준 프로젝트 계획 사이에 미해결 제품 범위 충돌은 없다. 보관으로 달라진 기록 위치와 활성/완료 안내만 갱신하며 기능·정책·수치를 변경하지 않는다. archived plan의 “phase030 미생성/재보관 금지”는 이전 목표 진행 당시 결정이고, 이번 명시 선택이 새 보관을 승인한다.

사람 입력 session·격리 profile·지원 fault 지점의 가용성은 실행 시 확인할 전제다. 미확보 항목은 NOT RUN으로 유지하고 그 결과에 의존하는 다음 gate를 닫지 않는다. 납기·예산·새 RPO/RTO는 미지정이며 구현 착수를 위한 추가 구매/외부 환경을 가정하지 않는다.

## 3. Architecture and Boundaries

[시스템 구조](../.docs/architecture/system.md), [문서 계약](../.docs/domains/documents/contract.md), [첨부 계약](../.docs/domains/assets/contract.md), [탐색 계약](../.docs/domains/exploration/contract.md), [데이터 정책](../.docs/policies/data-lifecycle.md)이 기준이다.

- Domain=엔티티·상태·정책, UseCase=command/query·guard·복구 순서, Port=저장/참조/parser/clock 계약, Adapter/Infrastructure=durable I/O·projection·mapper, React/Tauri=표현·플랫폼·조립. 내부 계층에 DOM/Milkdown/Tauri/DB/환경 타입을 유입하지 않는다.
- Markdown canonical, 첫 물리적 줄 제목, current/history 별도 path를 유지한다. current catalog·current relation·archived-inclusive current Canvas가 각 authority다. UI/page 일부·stale projection·남은 pointer를 근거로 삭제 자격이나 current를 추정하지 않는다.
- 첨부 등록/연결/해제/원본 삭제, diff 두 입력 형태, restore preview/apply, current 문서 삭제를 별도 계약으로 유지한다. shared writer gate·operation journal·expected version을 우회하지 않는다.
- Milkdown 기본 surface·CodeMirror 원문 draft modal·unsupported fallback, root-owned recent와 Document 재개를 보존한다. 창 닫기를 앱 종료로 바꾸는 UX 변경은 이 계획이 승인하지 않는다.

## 4. Cross-Cutting Rules

- C1 TDD: 실제 재현 또는 실패 테스트→최소 구현→직접 소비자 회귀. 기존 계약을 검증하는 인수/측정 작업에 인위적인 제품 결함을 만들지 않는다. 새 실패 경로는 fake port/config/clock/logger와 실제 adapter 경계로 나눠 검증한다.
- C2 Tidy First: 정리와 동작 변경을 별도 작업·커밋으로 분리한다. 대규모 리팩터링·일괄 포맷·자동 commit을 하지 않고 기존 dirty 변경을 보존한다.
- C3 설정/외부 I/O: 환경은 bootstrap에서 한 번 검증해 불변 config로 주입한다. usecase는 port만 사용한다. 기본 실행에 외부 DB/검색/Git CLI/Node/수동 env 편집을 요구하지 않는다. fault/profile은 기존 테스트 경계에서만 제공한다.
- C4 상태/복구: 명시 state/event/guard/terminal, 정확한 expected version·idempotent operation과 durable readback. 충돌/missing-original은 no-write, 부분 실패는 RecoveryRequired 등 typed 상태. 성공 전 current/selection 보존, 같은 요청 재시도에서 중복 생성 금지.
- C5 로그/증거: Product/Field Debug/Development를 구분한다. 내용·첨부 bytes·원본 파일명·절대 경로·secret은 보존하지 않는다. Field Debug는 승인/범위/만료가 있는 경우만 사용한다. 결과마다 terminal·host·source/app·fixture·actual readback·PASS/FAIL/NOT RUN·cleanup을 남긴다.
- C6 실행/품질: 자체 Cargo는 -j 1, 테스트는 --test-threads=1, TS는 --test-concurrency=1. GUI·Cargo build·성능 측정을 중첩하지 않는다. 기존 timeout/output/sample/budget을 늘리거나 durability를 제거해 통과시키지 않는다. [품질 목표](../.docs/architecture/quality-targets.md)의 경계별 조건을 사용한다.
- C7 자원/문서: 기존 cache·고정 app/DMG·runner를 재사용하고 검증된 교체 전 정상본을 보존한다. 검증 후 이전 실행 파일/staging·자기 소유 child/profile/mount만 정리한다. [리소스 절차](../.docs/architecture/system.md#기존-리소스-재사용과-교체)와 AGENTS 준수. 요구→CASE→task/receipt를 기능 지도·검증 기록에 연결한다.

## 5. Implementation Phases

아래는 단계별 목표와 예정된 검증이며 실제 상태는 [task-list.md](task-list.md)와 진행 문서가 소유한다. 적용 규칙 C1~C7. 단계 순서는 READY-01→05와 같다.

### Phase 1 — 기준 artifact·격리·관찰 수단 확보 (READY-01 / AC-01)

- 관찰 목표: 식별 가능한 같은 Mac 앱이 owned synthetic profile에서 자동 초기화되고, source/app/DMG·저장 readback·실제 사람 입력의 검증 수단이 분리된다. CASE-MAC-001.
- 대상: 기존 scripts의 receipt/build/probe, Tauri bootstrap/platform path adapter와 초기화 소비자. 처음에는 read-only 확인한다.
- 먼저 확인할 실패: stale receipt 수용, 개인 profile 혼용, 빈 성공, 초기화 실패를 정상 workspace로 표시. 부족한 도구가 실제로 발견되면 그 경계의 실패 테스트 뒤 소유권/typed-error/readback만 최소 보완한다.
- 검증: 기존 unsigned_macos_release_runner의 collectReleaseInputFingerprint/verifyUnsignedMacosArtifactReceipt 계약으로 source/app/DMG를 대조한다. 불일치는 숨기지 않고 실행용 새 receipt가 필요한 이유를 기록한다. 기존 build/probe CLI는 Phase 5와 같은 인터페이스를 사용한다. 사람 검증은 macOS/arch·입력기·실행 방식·fixture 경계를 기록하고 첫 실행 후 store/index의 실제 상태를 읽는다.
- 완료/중단: AC-01 PASS, 격리 소유권·내용/version/참조/journal 관찰 가능, 실패/미실행 목록·증거 위치 확보. 격리/identity/readback을 확보하지 못하면 해당 실행과 Phase 2를 시작하지 않는다.

### Phase 2 — 실제 입력·첨부·같은 문서 탐색 (READY-02 / AC-02)

- 선행: Phase 1 PASS와 사람 입력 가능한 session. CASE-MAC-002/003/004.
- 관찰 목표: 실제 ⌥⌘N/한글 composition으로 기록한 동일 문서를 편집·원문 적용/취소·첨부/공유/해제 후 route를 바꿔 찾아도 canonical 내용·제목·참조와 최근 문서가 일치한다.
- 대상: React editor/source modal/추천·asset inspector·root shell/topology presentation, Tauri authoring/assets/navigation adapter. Domain 저장 모델을 변경하지 않는다.
- 2026-11-04 사용자 요청 반영: source modal의 적용 클릭 직후 중복 클릭을 차단하고 실제 적용 진행을 표시한다. 실패에는 초안을 보존한다. 기존 명시 적용/별도 본문 저장 계약을 유지하며 별도 Native 저장 기능이나 품질 수치를 추가하지 않는다.
- 먼저 실패할 테스트: 조합 중복·취소 draft 저장·지원 외 원문 손실·공유 원본 제거·narrow inspector 넘침·최근 문서 교체/Document 검색 점프. 실제 발견된 경계에만 재현 테스트와 최소 수정을 추가한다.
- 검증: node scripts/build_desktop_assets.mjs 후 전체 desktop TS 명령은 Phase 5를 사용한다. 직접 회귀는 react_workspace_shell_tests.ts, desktop_tauri_authoring_transport_tests.ts, desktop_attachment_inspector_geometry_tests.ts와 변경한 editor/asset suite를 고정해 실행한다. Native는 cargo test -p cabinet-desktop-shell --locked --offline -j 1 --test document_authoring_runtime_tests --test document_assets_runtime_tests --test document_navigator_runtime_tests -- --test-threads=1. 사람 조작·해당 CASE 결과와 canonical digest/제목/association/current 참조 readback을 함께 기록한다.
- 완료/중단: 세 CASE의 필수 자동·사람 하위 기준 모두 PASS, source 적용/취소와 unsupported 보존·공유 참조·root recent가 재열기와 일치. 사람 IME/hotkey 부재는 NOT RUN. 자동 text 주입으로 대신하거나 원문 손실 상태로 Phase 3 완료 판단을 진행하지 않는다.

### Phase 3 — 비교·삭제·복원·실패 재시도 (READY-03 / AC-03)

- 선행: Phase 2 PASS와 supported synthetic fault harness. CASE-MAC-005/006/008.
- 관찰 목표: 명시 version diff/preview·stale 적용·정상 복원·current 삭제·asset 원본 삭제·같은 operation 재시도가 DATA-01~10을 유지하며 재시작 뒤 exact 상태를 반환한다.
- 대상: 기존 diff/restore/current-delete/asset-usecase·reference/journal/storage/FTS port 구현과 실제 Native 소비자. 정책·새 public API를 추가하지 않는다.
- 먼저 실패할 테스트: 중간 줄 삽입 suffix 오인, stale/missing restore write, 과거 version overwrite, archived Canvas 참조 누락, unlink 원본 삭제, current 삭제 후 Graph 부활, append/current-switch 또는 fan-out 중단 뒤 중복/허위 성공. 기존 fault 지점과 실제 경계별 no-write/재시도 검사를 우선한다.
- 최소 구현: 재현된 guard·mapper·recovery 순서·결과/안내 결함만 수정한다. 새 fault 도구가 필요하면 격리·종료 조건·제품 영향 없는 경계를 먼저 task에 정의한다.
- 검증: cargo test -p cabinet-usecases --locked --offline -j 1 --test document_diff_tests --test restore_document_revision_tests --test restore_target_asset_preflight_tests -- --test-threads=1. Native는 cargo test -p cabinet-desktop-shell --locked --offline -j 1 --test document_diff_runtime_tests --test asset_original_deletion_runtime_tests --test shared_attachment_restore_backup_roundtrip_e2e -- --test-threads=1 및 실제 변경 recovery 소비자 명령을 해당 task에 고정한다. CASE별 current/version/history·association/참조·object/metadata/FTS·operation journal·old/new backup membership을 전후/restart 비교한다.
- 완료/중단: AC-03 PASS, conflict/missing no-write·append-only·D1·동일 operation·실패 selection 보존이 화면과 저장 결과에서 일치. unknown 참조를 0으로 취급하거나 데이터 손상·미확인 recovery가 남으면 다음 gate를 닫지 않는다.

### Phase 4 — 정상 종료·재시작·사용자 안내 (READY-04 / AC-04)

- 선행: Phase 3 PASS와 복구된 정상 fixture. CASE-MAC-007/009, CASE-MAC-010 안내 부분.
- 관찰 목표: 창 숨김/재열기와 명시 종료/재시작을 구분하고, shortcut/capture·문서/참조·Canvas/Inbox/recent·기존 opt-in REST의 상태가 일치한다. 실패/복구 안내가 실제 가능한 행동을 가리킨다.
- 대상: Tauri main lifecycle·quick_capture_host·platform shortcut/REST adapter·React 오류/안내. 기존 ExitRequested unregister와 창 hide 경계를 조사하며 코드 존재를 실제 해제 증거로 취급하지 않는다.
- 먼저 실패할 테스트: explicit quit 시 해제 누락·중복 등록/캡처, close가 quit로 바뀜, restart 저장 유실·중복, REST disable/quit listener 잔여, typed 실패가 성공 또는 잘못된 retry 안내로 표현됨.
- 최소 구현: 정상 lifecycle의 실제 실패를 재현해 해제/cleanup·상태 표현·사용 안내만 보완한다. smoke의 std::process::exit 결과로 정상 종료를 증명하지 않는다.
- 백업 복원 완료 경합 수정: 승인된 진행 상태를 기존 복원 기록에 추가하고 이전 기록 호환, 전이 전 원본 검증, 중단 후 복구, 완료 이후 변경과 과거 완료 상태 보존을 검증한다. 재생성·readback 전 Completed 금지.
- 검증: cargo test -p cabinet-desktop-shell --lib quick_capture_host --locked --offline -j 1 -- --test-threads=1 및 cargo test -p cabinet-desktop-shell --locked --offline -j 1 --test quick_capture_runtime_tests --test backup_recovery_runtime_tests --test local_rest_lifecycle_runtime_tests -- --test-threads=1. 같은 앱에서 실제 close/reopen·explicit quit/relaunch·human hotkey를 확인하고 별도 owned profile의 backup restore→restart readback과 synthetic REST enable/read/search/disable을 기록한다.
- 완료/중단: AC-04와 010 안내 부분 PASS, 사람 동작·실제 저장·사용자 설명 일치, 중복 hook/process/listener 없음. 종료 원인 또는 session 안정성을 추정하지 않는다. 사람 검증/정상 종료 증거 부재는 NOT RUN이다.

### Phase 5 — 같은 기준 최종 기능·성능·앱 인수 (READY-05 / AC-05)

- 2026-11-29 사용자 승인으로 CASE-MAC-010에 시작 복구 안내를 추가한다. 이력이 참조하는 버전의 메타데이터 또는 본문이 누락된 소유 합성 저장소를 실제 앱으로 열어 정상 작업 화면 차단, 복구 안내, 종료, 원본 보존을 확인한다. 정상 프로필의 시작·종료·재시작 결과도 확인한다.
- 선행: CASE-MAC-001~009와 010 안내 부분 PASS, 수정 source 고정. CASE-MAC-010의 최종 증거·자원 감사는 이 단계에서 닫는다.
- 관찰 목표: 최종 source의 필수 계약·조건별 성능·같은 receipt package/restart·사람 인수가 일치하고, 증거/문서/자원에 남은 필수 실패·미실행이 없다.
- 대상: 변경별 직접 test와 전체 Rust/desktop 회귀, 기존 release 측정·unsigned build/probe/topology runner, 기능 지도·검증 기록·source index/사용 안내.
- 먼저 확인할 실패/최소 보완: source/artifact drift·false-empty 응답·정확성/readback 불일치·budget 초과·필수 ignored 미실행·문서의 허위 완료를 기록하고 실패한 경계만 보완한다. 수정하면 해당 CASE와 영향 계약을 재검증한다.
- 명령: node scripts/build_desktop_assets.mjs; node --experimental-strip-types --test --test-concurrency=1 apps/desktop/tests/*.ts; cargo test --workspace --locked --offline -j 1 -- --test-threads=1. 명령은 각각 순차 실행하고 ignored를 dev/helper/release-only/deferred로 대조한다. release 측정은 [QUAL-01~16 및 실제 WebView 조건](../.docs/architecture/quality-targets.md)과 [phase030 task057~067](phase030/task057.md)의 직접 명령/fixture/sample을 고정해 재현한다.
- 앱 인수: node scripts/build_unsigned_macos_release.mjs --receipt-file <새 receipt JSON>; node scripts/probe_unsigned_macos_package.mjs --receipt <절대 JSON> --app <절대 app> --dmg <절대 dmg>. 기존 [최종 topology 증거](phase030/task077.md)의 runner와 1k/5k/10k 조건을 같은 새 identity에 적용한다. production-equivalent 사람 입력/정상 종료와 자동 5stage를 별도 기록한다.
- 완료/중단: AC-05 PASS. 같은 source/app/DMG 체인·실제 terminal·정확한 결과/readback·사람 결과·조건별 수치·owned 자원 정리를 확보한다. 전체 local links/source index·기능 지도·evidence·git diff --check를 확인한다. 필수 FAIL/NOT RUN, drift, hang, 미분류 skip은 완료를 막는다.

## 6. Risks and Decisions

| 위험/결정 | 처리·종료 조건 |
| --- | --- |
| 자동 PASS를 사람 인수로 확대 | CASE 자동/사람 하위 결과 분리. 실제 composition/hotkey/안내 증거 전 NOT RUN. 독립 read-only 조사·재현 준비는 계속하되 dependent gate는 닫지 않음 |
| 기존 코드에 cleanup이 있어 결함을 추측 | CloseRequested/ExitRequested·quick_capture_host 실제 경로를 관찰. smoke 강제 종료와 정상 종료 구분. 실제 RED 전 선제 rewrite 금지 |
| source/receipt drift | archive·문서 변경도 fingerprint 영향 확인. 오래된 receipt는 historical. source/app/DMG 재대조 뒤에만 최신 PASS 표시 |
| destructive/fault 재현 | owned synthetic만 사용. 실제 개인 데이터/OS 권한/Gatekeeper/quarantine을 변경하지 않음. original backup·history·shared asset 보존 |
| WindowServer/session·hang 재발 | 기존 제한과 단일 실행 유지, 자기 child만 정리. 중단/관찰 사실 기록 후 원인 조사. 무제한 재실행·OS 원인/해결 단정 금지 |
| 기존 자원·증거 소실 | 검증된 최신 고정 output만 유지, 정상본 교체 transaction 적용. 실패 증거는 sanitized 영속 경로로 남기며 이전 /tmp 소실 기록을 새 실행으로 꾸미지 않음 |
| 기능 확장으로 목표 이탈 | 이번 여정의 계약 위반만 결함 task로 등록. 정책/저장 형식·새 기능·사용 경험의 중대한 변경은 별도 결정 전 보류 |
| 비용·일정·후속 인증 | 새 수치/납기/예산 약속 없음. 현재 리소스 재사용. 다른 컴퓨터·Keychain·공개 RC·Git/미래 기능은 착수 조건 아님 |

보관된 task/plan의 상대 경로는 작성 당시 .tasks root 기준인 경우가 있다. 원문 bytes를 수정하지 않으며 [phase030 안내](phase030/README.md)에서 현재 위치와 원래 root 경로의 해석을 제공한다. .docs/README 및 현행 증거 링크는 새 경로를 사용한다.

## 7. Definition of Done

| 기준 | 합격/불합격과 증거 | 적용 단계 |
| --- | --- | --- |
| AC-01 | CASE-MAC-001의 식별·격리·자동 초기화·readback 준비 PASS. 개인 데이터 혼용/불명 identity는 FAIL | Phase 1 |
| AC-02 | CASE-MAC-002/003/004 필수 자동·사람 결과 PASS. 조합/원문/공유 참조/탐색 불일치는 FAIL | Phase 2 |
| AC-03 | CASE-MAC-005/006/008의 no-write·history/backup 보존·D1·idempotent 복구/restart exact PASS. 허위 성공/중복/손상은 FAIL | Phase 3 |
| AC-04 | CASE-MAC-007/009와 010 안내 부분 PASS. hide/quit·hook/listener·backup/restart·실제 안내 일치. 미관찰은 NOT RUN | Phase 4 |
| AC-05 | 같은 최종 기준의 전체 계약·기존 성능/규모·package/restart·사람 인수·문서·자원 감사 PASS. 모든 CASE-MAC-001~010 필수 결과에 FAIL/NOT RUN 없음 | Phase 5 |

각 기준은 실제 시각/host/arch·입력기·source/app/DMG·fixture·명령/terminal·응답·전후/restart readback·PASS/FAIL/NOT RUN·증거 링크·정리 결과가 있어야 완료다. 코드/테스트/문서 작성·build 성공·checkbox·과거 aggregate만으로 제품 결과를 대신하지 않는다. 최신 source 수정 후 필요한 CASE/소비자를 다시 확인한다.

이 완료가 의미하는 것은 승인된 **같은 Mac 실사용 준비 확인**이다. 다른 컴퓨터/실제 개인 데이터 장기 사용·production identity·서명·공개 RC·모든 장애 또는 host 안정성 인증이 아니다.

## 8. Execution Tracking

상세 목표·의존 순서·남은 작업은 [task-list.md](task-list.md), 실제 개발·검증 결과는 연결된 taskNNNN-MMMM.md, 짧은 재개 요약은 [state.md](state.md)가 소유한다. 이 문서에는 작업별 진척·즉시 지시·재시도 일지를 누적하지 않는다. 각 task가 선행 인수 결과와 기준 계약을 연결하며, 필수 검증이 미완료이면 해당 단계 완료를 선언하지 않는다.
