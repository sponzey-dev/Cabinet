# macOS 로컬 문서·첨부 무손실 기능 완결 계획

Status: Completed (2026-09-30; scoped data-preservation objective only)

## 1. Goal and Scope

macOS 개인용 로컬 앱에서 **한 asset을 두 문서가 공유하는 상태**로 첨부 연결·해제, 문서 버전 복원, workspace 백업·복원을 거쳐도 Markdown current/history, 첨부 association과 원본 bytes가 손실·중복·유령 완료 없이 일치하게 한다. 이것은 남은 기능 전체나 최종 RC 승인 계획이 아니라 데이터 보존에 관한 한 개의 수직 기능 목표다.

- 포함: `PROJECT.md` REQ-04·06·13의 첨부/복원/백업 기능 계약, REQ-07의 이력 보존, REQ-14의 기존 지원 migration 출발점과 실패 거부. 생성·연결·해제·복원·백업/복구의 앱 재시작 readback 및 이 변경으로 갱신되는 검색/Graph/Canvas 참조의 정합성까지 검증한다.
- 유지: canonical Markdown, current/history 분리, expected-version guard, 비파괴 append, content-addressed asset 원본, 별도 import/association/unlink/delete usecase, 기존 저장 포맷의 지원 범위와 기본 설치 자동 초기화. 로컬 앱에 외부 서버·DB·검색 엔진·Git CLI·Node.js runtime·수동 설정을 요구하지 않는다.
- 제외: 새로운 editor 문법/블록, Graph/Canvas 기능 확장, 검색 ranking, AI·MCP, shared/remote/write API, 전 플랫폼, 조직/협업 UI, 서명·공개배포. 로컬 packaged app의 합성 프로필 검증은 포함하되 다른 컴퓨터 clean-machine 설치·사람 GUI 승인은 사용자의 현재 요청대로 이번 완료 조건에서 제외한다.
- 근거 소유: 제품 계약/상태는 `PROJECT.md` §문서 기능의 필수 제품 계약·§요구사항 상태표, 장기 방향은 `ROADMAP.md`, artifact별 실제 결과와 최종 RC gate는 `MVP_RELEASE.md`; 이 파일은 이번 목표의 실행 순서만 소유한다.

## 2. Current Plan Assessment

- **처리 방식:** 사용자가 이번 요청에서 `보관 후 새 계획`을 선택했다. 기존 문서 통일·RC 계획과 task/state/context 등 직계 59개 항목을 `.tasks/phase013/`으로 이동 보관하고 `phase001`~`phase012`는 유지했다. 이전 완료 상태나 캐시를 새 목표의 완료로 복제하지 않는다.
- **확정 요구:** UI 미관이 아닌 기능 신뢰성, 개발 중 목표가 흔들리지 않을 한 묶음, 주요 문서 정합. 이번 목표는 `첨부→복원→백업` 한 사용자 데이터 흐름으로 제한한다. 다른 미완료 기능은 `PROJECT.md` 상태표에 남기고 별도 계획으로 다룬다.
- **증거:** `crates/cabinet-usecases/src/{asset_import,mutate_document_attachments,restore_document_revision}.rs`, `crates/cabinet-adapters/src/{local_restore_document_revision_runtime,local_backup_restore_store,durable_backup_package_store}.rs`, `apps/desktop/src-tauri/tests/{document_assets_runtime_tests,phase011_upgrade_backup_restore_e2e}.rs`에 현재 경계와 일부 성공·복구 테스트가 있다. `PROJECT.md`는 REQ-04/06/13/14를 부분 구현으로 분류한다. 결함 존재를 미리 단정하지 않고 Phase 1의 실패 매트릭스·재현으로 미충족 계약을 확정한다.
- **역사적 검증:** `.tasks/phase013/task027.md`의 로컬 unsigned artifact는 initial/restart/REST·Quick Capture·topology와 선택 회귀를 통과했다. 그것은 이번 공유 첨부→버전 복원→백업/복구의 통합 완료 근거가 아니다. `MVP_RELEASE.md`의 source/app/DMG identity에 묶어 보존한다.
- **위임된 가정:** 데이터 손실 위험이 높은 이 수직 흐름을 첫 기능 계획으로 우선한다. 계약을 만족하는 기존 코드는 재구현하지 않고 누락된 실패 경로/검증만 보완한다. 기존 사용자 데이터에는 쓰지 않고 임시 synthetic app-data profile로 검증한다.
- **제외·후속 후보:** REQ-02의 미지원 Markdown/IME, REQ-03/05/08/09/10/11/12/21/23의 잔여 통합 검증, 고급 REQ-15/16/20 및 장기 REQ-17~19/22/24는 이번 DoD가 아니다. 완료처럼 표시하지 않는다.
- **미해결 결정:** DOC-09의 내부 Git 엔진이 RC 필수인지 후속 목표인지는 `.tasks/phase013/plan.md`와 `ROADMAP.md`의 별도 sign-off gate로 유지한다. 현재 file-backed `LocalVersionStore`를 새 목표의 확정 엔진 계약이나 Git 이행 승인으로 바꾸지 않는다. 이 결정 없이 가능한 데이터 보존 계약·검증은 진행할 수 있다.

## 3. Architecture and Boundaries

- Domain은 외부 의존성 없이 asset reference·version/current·operation 전이를 정의한다. UseCase는 Domain/Port와 명시적 command/result만 다루며 파일시스템·Tauri·UI 타입을 받지 않는다. Adapter/Infrastructure가 picker, object/version/metadata store, backup package, IPC, clock·logger와 projection I/O를 구현한다. 조립은 desktop composition root에서 수행한다.
- 첨부의 원본 저장, metadata 생성, 문서 association, 문서 연결 해제, 원본 삭제는 별도 경계다. 실패/취소/재시도는 원본·metadata·association의 authority를 구분하고 부분 association을 성공으로 반환하지 않는다. 다른 문서/Canvas/이력이 참조하는 원본은 해제나 복원으로 삭제하지 않는다.
- 복원은 preview와 command가 분리된다. expected current version 불일치는 쓰기 전 Conflict; 성공은 새 version append/current 전환, 본문·첫 줄 제목·첨부 association과 파생 projection의 같은 version readback 뒤에만 반환한다. 실패는 이전 current를 보존하거나 명시적 `RecoveryRequired`로 재개한다.
- backup/restore는 current/history, asset metadata/object/association과 Canvas를 기존 package 계약대로 다룬다. 기존 지원 clean·phase011·legacy 출발점만 이 계획에서 검증하며 unknown/corrupt/future schema는 무변경 거부한다. 새 저장 포맷·public API는 별도 승인 없이 확장하지 않는다.

## 4. Cross-Cutting Rules

- **C1 TDD:** 각 동작 차이는 실패하는 domain/usecase/adapter 또는 desktop test로 먼저 고정→최소 구현→정리 후 영향 회귀. 문서만의 변경은 링크·상태·근거 검증으로 판정한다.
- **C2 Tidy First:** 필요한 작은 이름/fixture/경계 정리는 동작 변경과 별도 변경·별도 검증으로 수행하고, 대규모 리팩터링을 선행 조건으로 만들지 않는다.
- **C3 Config/IO:** 환경은 bootstrap에서 한 번 검증해 불변 config로 주입한다. 외부 I/O는 port/adapter 뒤, 테스트는 fake port/clock/ID/logger와 임시 root를 사용한다. 숨은 전역 상태·런타임 환경 변경 금지.
- **C4 State/Recovery:** 첨부의 Selected→Validating→Staging→Storing→Associating→Completed와 Failed/Cancelled/RecoveryRequired, 복원의 Previewing→PreviewReady→Applying→Verifying→Completed와 Conflict/Failed/Cancelled/RecoveryRequired를 명시적 전이·guard·안정적 error code로 검증한다. 같은 operation 재시도는 version/association을 중복 생성하지 않는다.
- **C5 Logs/Security:** Product/Field Debug/Development 로그를 구분한다. 원문·첨부 bytes·파일명·절대 경로·비밀값·내부 ID를 운영 로그·증거에 남기지 않는다. Field Debug는 범위·만료가 있을 때만, Development는 배포 기본 경로에서 제외한다.
- **C6 Evidence/Performance:** source/artifact identity, OS, fixture, final exit, durable readback·restart와 실패 injection을 결과에 묶는다. 현재/이력/첨부 metadata 조회, 표준 크기 diff·restore preview는 release 직렬 p95 ≤300ms를 데이터 크기·warm-up·sample과 함께 측정한다. 기존 검색·Graph/Canvas budget은 퇴행시키지 않는다. 과거 통과·미실행을 현재 통과로 쓰지 않는다.
- **C7 Source Docs:** 의미 있는 handwritten source/test/tool 디렉터리의 `source.md`와 계약 가치가 있는 file/module/declaration 문서만 갱신한다. 파일·책임·경계·local/public contract 변경과 같은 변경에서 path/link/중복/누락·실제 계약을 확인한다. generated/vendor/dependency/build output은 제외하고 기존 누락은 변경 범위부터 보완한다. `source.md`는 탐색 인덱스일 뿐 코드·테스트보다 낮은 권위다.
- **C8 Safety/Status:** dirty worktree·실제 사용자 데이터·archive를 보존한다. `구현/검증/릴리스 범위`를 분리하고 실패·환경 대기·사용자 유예를 성공으로 바꾸지 않는다. 현재 대상은 macOS personal-local; 나머지 플랫폼은 `deferred_future`다.

## 5. Implementation Phases

### Phase 1 — 계약 매트릭스와 재현 기준선

- 목표/경계: REQ-04/06/13/14와 위 source/test를 대조해 공유 asset 두 문서, 특정 version 복원, 백업/복구 및 지원 upgrade의 정상·실패·재시작 행렬을 만든다. `PROJECT.md`의 부분 구현을 곧바로 코드 결함으로 단정하지 않는다. C1/C6/C7/C8.
- 검증: `cargo test -p cabinet-usecases -p cabinet-adapters --locked --offline`와 `cargo test -p cabinet-desktop-shell --locked --offline`의 관련 test target을 임시 root에서 실행해 기존 pass/fail/미검증을 분리한다. 읽기 전용 비교·새 실패 테스트만 작성하며 실제 앱 데이터는 쓰지 않는다.
- 완료/중단: 각 계약에 기존 test 또는 새 RED·미검증 이유와 담당 layer가 연결된다. 기존 증거가 충분하면 해당 phase는 구현 없이 닫는다. 결함이 저장 형식·데이터 손실 정책 변경을 요구하면 그 항목은 결정 gate로 멈춘다.

### Phase 2 — 첨부 연결과 공유 원본 보존

- 목표/경계: asset import/staging/metadata와 document association, unlink, 원본 삭제 guard의 실패·취소·재시작·동일 operation 재시도를 보강한다. UseCase/Port와 local adapter/desktop IPC만 변경하며 preview 배치 재설계는 하지 않는다. C1~C5/C7/C8.
- RED→최소 구현: 단계별 I/O 실패에서 미완료 association·완료처럼 보이는 고아 metadata가 남지 않아야 하고, 두 문서 중 하나 해제 뒤 다른 문서·Canvas/이력 참조와 object bytes가 유지돼야 한다. 동일 operation은 정확히 한 association/version만 만든다.
- 검증/완료: `asset_import`, `mutate_document_attachments`, `asset_detail_unlink`, `document_assets_runtime` 집중 test 및 임시 root 재시작 readback 통과. 실패가 실제 성공으로 표시되거나 다른 참조의 원본을 삭제하면 중단한다.

### Phase 3 — 복원과 첨부 association의 원자적 일치

- 목표/경계: preview→expected-version command→새 version/current→본문·제목·첨부·projection readback을 한 계약으로 검증한다. 기존 journal·root-scoped mutation guard를 유지한다. C1~C7.
- RED→최소 구현: preview 뒤 current 변경은 쓰기 없는 Conflict, append/current/attachment/projection handoff의 실패·process crash는 이전 current 보존 또는 재개 가능한 `RecoveryRequired`, 같은 operation은 중복 append 없이 결과를 회수한다. 공유 asset 원본과 이전 history를 보존한다.
- 검증/완료: `restore_document_revision_tests`, `local_restore_document_revision_runtime_tests`, `local_restore_projection_recovery_runtime_tests`, desktop authoring crash-boundary test를 실행하고 재시작 후 같은 version의 body/title/association/search·Graph readback을 확인한다. 성공 전 terminal journal 또는 다른 current rollback이 관찰되면 중단한다.

### Phase 4 — backup/restore와 지원 upgrade의 무손실 왕복

- 목표/경계: 같은 fixture를 workspace backup package로 만들고 새 임시 root에 복원한다. current/history, 공유 asset metadata/object/association, Canvas를 대조하고 clean·phase011·legacy 출발점 및 손상·미지원 schema를 검증한다. C1~C7.
- RED→최소 구현: 중단된 package/restore는 원래 workspace를 변경하거나 성공으로 보고하지 않고 재개/rollback된다. unknown/corrupt/future schema는 무변경 거부한다. 동일 object bytes를 중복·누락하지 않는다.
- 검증/완료: `backup_recovery_runtime_tests`, `phase011_upgrade_backup_restore_e2e`, adapter backup/restore·migration tests와 재시작 byte/hash·current/history·association readback 통과. 실제 사용자 app-data에 복원하지 않는다.

### Phase 5 — 로컬 앱 통합 증거와 문서 동기화

- 목표/경계: 이 Mac의 fresh unsigned packaged app에 임시 synthetic profile로 첨부 공유→한 문서 해제→version 복원→backup/restore→quit/relaunch 흐름을 관찰한다. 기능 state/readback을 판정하며 다른 컴퓨터·사람 GUI 승인을 요구하지 않는다. C1/C3/C5~C8.
- 검증: `node scripts/build_desktop_assets.mjs` 후 desktop TypeScript test, 영향받는 Rust crate/Tauri suite(MCP 전용 test 제외), release/직렬 p95 gate, `node scripts/build_unsigned_macos_release.mjs --receipt-file <새 임시 receipt>`와 같은 receipt의 local packaged probe. 이번 시나리오의 exact current/history·asset bytes/association·projection readback은 별도 실패 oracle로 포함한다. `git diff --check`와 링크·source.md·요구 상태표도 확인한다.
- 완료/중단: 한 source/app/DMG identity에서 모든 기능 oracle·재시작·성능·보안 통과; `PROJECT.md` REQ-04/06/13/14, `README.md`, `ROADMAP.md`, `SCHEDULE.md`, `MVP_RELEASE.md`에 **이번 계약만** 결과를 반영한다. 새 code/artifact identity의 검증이 없거나 package probe가 UI 환경 때문에 멈추면 해당 gate는 미완료로 남긴다.

## 6. Risks and Decisions

| 위험/결정 | 통제 |
| --- | --- |
| 부분 구현 표기와 실제 결함의 혼동 | Phase 1에서 source/test/readback으로 항목별 판정; 미검증은 결함 확정도 완료도 아님 |
| 복원/backup의 기존 사용자 데이터 손상 | 임시 synthetic root만 사용; 실패 전/후 manifest·hash/current 비교, 비가역 동작 전 decision gate |
| 기존 phase013 결과를 새 완료로 승격 | 과거 identity·source 범위를 `MVP_RELEASE.md`에 보존; Phase 5 새 identity에서 재실행 |
| UI/기능 범위 팽창 | 배치·스타일 변경 및 다른 REQ의 신규 기능은 후속 계획. 기능 오류 표시는 현재 흐름의 안정적 상태/error code만 허용 |
| DOC-09 내부 Git 목표와 file-backed 구현 | 이번 계획은 `VersionStore` port의 보존 계약만 검증. RC 엔진 채택/마이그레이션은 사용자 별도 결정 전 미확정 |
| clean-machine/Keychain/MCP 범위 | 다른 컴퓨터·실계정 Keychain·MCP는 이번 DoD 아님. 최종 RC sign-off 조건을 삭제하지 않음 |

## 7. Definition of Done

- 두 문서가 같은 asset을 참조한 상태에서 첨부 실패/해제/버전 복원/backup·restore/재시작 후 current Markdown, history, 제목, asset 원본 bytes·metadata·association과 관련 projection이 동일한 권위 버전을 가리킨다. 유령 완료·고아 association·중복 operation 결과가 없다.
- 지원 upgrade 출발점의 readback과 unknown/corrupt/future 무변경 거부, state transition/error/log·idempotency, p95 ≤300ms 및 기존 더 엄격한 성능 gate가 현재 source에서 통과한다.
- 합성 프로필의 로컬 packaged app 결과와 source/app/DMG receipt가 일치하고, 변경한 source의 `source.md`/계약 문서·주요 문서 상태가 실제 근거와 일치한다. 이번 기능 계획 완료를 제품 전체 기능 완료나 최종 RC 승인으로 쓰지 않는다.
- 다른 컴퓨터 clean-machine·사람 GUI 승인과 DOC-09 결정은 보관한 RC 계획의 미해결 gate로 남는다. 유예 기능을 완료로 전환하지 않는다.

## 8. Next Actions

1. 이 계획의 DoD는 task004의 파생 제목 readback, current-source 회귀·성능, fresh same-receipt package probe 및 문서 동기화로 충족했다.
2. 다른 미완료 요구, MCP 제외 workspace aggregate, 실사용자 Keychain, clean-machine/사람 GUI 승인과 DOC-09는 유예·미결정으로 유지하며 별도 승인 계획 없이 범위를 확장하지 않는다.
