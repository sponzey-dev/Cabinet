# macOS 로컬 문서 완전 삭제 기능 완료 계획

Status: Active

## 1. Goal and Scope

macOS 개인용 로컬 앱에서 저장된 문서를 사용자가 확인 후 완전히 삭제할 때, 현재 문서 조회에서는 사라지고 Home·검색·링크·Graph의 파생 결과와 current version pointer가 정리되며, 이력과 다른 문서가 공유하는 첨부 원본은 보존되도록 한다. 실패 뒤 같은 현재 version으로 재시도하면 남은 작업만 안전하게 완료한다.

- 포함: PROJECT.md 필수 문서 계약 5(REQ-08), current 삭제, expected-version conflict, DocumentDeleted fan-out, pointer 정리·RecoveryRequired 재시도, history/shared asset 보존, 삭제 후 화면 상태·recent/Graph 갱신, 재시작 후 current-only readback.
- 유지: 현재 제품 및 인증 범위는 macOS personal-local desktop. 삭제 command는 저장 완료된 exact document/version만 대상으로 하고, 제목 확인 후 실행한다. 삭제는 version history purge나 asset 원본 삭제가 아니다.
- 제외: 휴지통/undo, 이력 purge, 고급 보존정책, 삭제 UX 재설계, 다른 미완료 REQ의 신규 기능, MCP/API/server/shared·multi-user·다른 플랫폼, clean-machine·다른 컴퓨터 검증. 실제 사용자 app-data는 어떤 테스트에서도 변경하지 않는다.
- 완료는 REQ-08 범위에 한정하며 전체 기능 또는 최종 RC 완료로 확대 해석하지 않는다.

## 2. Current Plan Assessment

- 처리 방식: 사용자가 “보관방식”을 선택했다. 이전 완료 계획과 활성 작업 기록 9개를 .tasks/phase014/로 이동 보관했고, 기존 13개 phase는 유지했다. 이전 계획의 완료 상태와 receipt는 이 목표의 완료 근거로 복사하지 않는다.
- 목표 선택: 전체 미완료 기능을 한 번에 나열하지 않고, 필수 문서 계약 중 최신 통합 근거가 비어 있는 고위험 기능 하나(REQ-08)를 다음 목표로 선택했다. 이는 기능 전체가 미완성이라는 주장이나 사용자 데이터 삭제 실행 승인이 아니다.
- 현재 근거: apps/desktop/src-tauri/tests/document_mutation_runtime_tests.rs는 stale-version conflict, 삭제 후 current 부재·재시작 조회·history 보존, fan-out failure 후 RecoveryRequired 및 같은 version 재시도를 검증한다. apps/desktop/src-tauri/tests/projection_runtime_tests.rs는 DocumentDeleted 후 search/link/Graph projection 정리를 검증한다. Desktop UI에는 확인 상태, exact identity close 및 route refresh 테스트가 있다. 이 조각들을 결합한 첨부 보존 포함 packaged desktop delete 흐름은 아직 확인되지 않았다.
- 기준 문서 정리 대상: README.md, PROJECT.md, ROADMAP.md, SCHEDULE.md, MVP_RELEASE.md의 현재 계획·기록 경로와 REQ-08 상태를 동일 근거 수준으로 맞춘다. 계획/요구사항은 PROJECT, artifact 근거는 MVP_RELEASE, 진행 순서는 이 문서가 소유한다.
- 확정된 전제: 사용자는 기능 중심의 목표 크기와 주요 문서 통일을 요청했고, MCP는 기존 결정대로 제외한다. 다른 컴퓨터 검증은 재개 요청 전까지 유예한다. synthetic 임시 profile packaged test는 로컬 기능 인수에 포함한다.
- 미해결 decision gate: 이 범위 내 제품 계약 충돌 없음. 실제 기능 결과가 기존 계약과 달라야 한다는 증거가 나오면 구현 전에 사용자 결정을 받는다. DOC-09 Git-engine RC 결정은 이 목표와 독립적으로 미결이다.

## 3. Architecture and Boundaries

요구 계약은 PROJECT.md의 “현재 문서 완전 삭제”와 AGENTS.md의 current deletion 규칙을 따른다. Desktop adapter는 exact expected current version과 document mutation guard를 적용한다. Usecase는 current repository port와 change-event port만 사용하며, local adapter가 current projection 및 pointer 저장소를 다룬다. Durable projection worker는 Home·검색·link·Graph의 파생 작업을 처리한다. React presentation은 제목 확인, 저장 완료 여부, 선택 상태와 성공·실패 전환만 표현한다.

삭제 성공 전에는 current projection 삭제, DocumentDeleted fan-out 등록 및 expected-version pointer 정리가 완료돼야 한다. 부분 완료는 RecoveryRequired로 남기고 같은 expected version 재시도에 멱등하게 복구한다. History/version store와 공유 asset 원본은 별도 소유이므로 삭제 경로에서 제거하지 않는다. Domain/usecase에 Tauri, UI, filesystem, SQL 또는 platform 타입을 추가하지 않는다.

## 4. Cross-Cutting Rules

- C1 TDD: 동작 차이는 실패 테스트부터 작성하고 최소 구현 후 정리·회귀한다. 이미 충족된 source test는 다시 만들지 말고 실제 누락을 추가한다.
- C2 Tidy First: 필요한 작은 구조 정리와 기능 변경은 별도 변경·검증으로 나누며 대규모 선행 리팩터링을 금한다.
- C3 Boundaries: 외부 I/O는 port/adapter에서 수행한다. runtime 설정은 bootstrap에서 한 번 검증·주입하며 숨은 설정 접근이나 전역 mutable state를 추가하지 않는다.
- C4 State/Recovery: 삭제는 확인→실행→완료 또는 conflict/failure/recovery의 명시 상태로 관리한다. 실패는 안정적 error code와 retryability를 반환하고 same-version 재시도는 이벤트·삭제를 중복 완료 처리한다.
- C5 Logs/Security: Product/Field Debug/Development 로그를 구분하고 본문, 파일명·경로, asset bytes, token과 내부 객체 전체를 기록하지 않는다. 사용자 화면에 internal document/version ID를 노출하지 않는다.
- C6 Evidence: source identity, synthetic fixture, 명령 종료, durable readback 및 재시작 결과를 연결한다. 사용자 데이터로 시험하지 않는다. 현행 조회·검색 성능 목표 p95 300ms와 더 엄격한 개별 gate의 퇴행을 막는다.
- C7 Source Docs: 변경된 의미 있는 source/test 디렉터리의 source.md와 계약 가치가 있는 module/declaration 문서를 동기화한다. path·link·중복·누락 검증을 포함하며 source.md는 탐색용이고 계약의 권위는 source/test다.
- C8 Platform/Scope: 현재 release gate는 macOS personal-local만 대상으로 한다. MCP·다른 플랫폼·clean-machine 검증은 자동 추가하지 않는다.

## 5. Implementation Phases

### Phase 1 — 삭제 계약·검증 공백 고정

- 목표/경계: PROJECT.md와 AGENTS.md의 삭제 계약을 현재 usecase, mutation runtime, projection worker 및 UI 테스트에 연결한다. 기존 성공·conflict·fan-out retry 테스트의 최신 실행 여부를 분리하고 history/shared asset·재시작·UI 상태의 남은 검증을 테스트로 고정한다. C1, C6–C8.
- 검증: cabinet-usecases delete_document_tests, cabinet-desktop-shell document_mutation_runtime_tests 및 projection_runtime_tests, desktop delete presentation/controller/wiring 테스트를 현재 source에서 실행한다.
- 완료/중단: 각 계약에 실행 가능한 테스트 근거 또는 명확한 미검증 이유와 소유 계층이 있다. 기존 코드에 결함이 없으면 변경을 강요하지 않는다. asset/history ownership이나 성공 응답의 의미를 바꾸는 선택이 필요하면 해당 변경을 보류하고 결정 gate로 올린다.

### Phase 2 — 멱등 current 삭제·후속 정리 보장

- 목표/경계: RED에서 확인된 공백만 수정한다. stale expected version은 어떤 저장소도 바꾸지 않고 conflict가 된다. current 제거 뒤 fan-out, durable projection enqueue 또는 pointer 정리 실패는 성공을 반환하지 않고 RecoveryRequired가 되며 동일 expected version 재시도가 남은 작업을 완료한다. History와 타 문서가 공유하는 asset bytes·참조는 보존한다. C1–C5, C7.
- 검증: usecase·adapter/Tauri test에서 성공 전후 current/pointer, event/queue, history, asset metadata·bytes·다른 문서 association을 확인하고 failure boundary마다 재시도한다.
- 완료/중단: stale conflict 무변경, 정상 삭제 후 current 부재, 재시도 멱등성, 이력·공유 원본 보존을 임시 store에서 증명한다. 권한 없는 원본 제거, 허위 성공, current resurrection은 즉시 phase 중단 조건이다.

### Phase 3 — Document 화면·workspace projection 연결

- 목표/경계: 저장 완료된 문서만 제목 확인으로 삭제를 요청하게 하고, 중복 요청을 막는다. conflict/failure에서는 열린 문서·선택을 유지한다. 성공한 exact document/version만 authoring에서 닫고 Document 빈 상태, recent/tree, Home, Local/Global Graph를 refresh한다. 스타일 재설계는 하지 않는다. C1, C4–C8.
- 검증: desktop delete state/controller/wiring tests와 화면 진입·확인·취소·stale completion·conflict·retry·success 전환 테스트. DocumentDeleted projection은 삭제 문서를 Home/Search/links/Graph에서 제외하고 앱 재시작 후에도 재노출되지 않아야 한다.
- 완료/중단: 오류 전 선택이 보존되고 성공 뒤에만 닫힘·갱신이 수행됨을 테스트한다. 저장 중 문서 삭제나 서로 다른 document/version identity를 닫는 전이는 거부한다.

### Phase 4 — 로컬 packaged 흐름과 기준 문서 일치

- 목표/경계: 격리된 synthetic profile의 packaged smoke에 문서 생성→첨부 공유/보존 확인→제목 확인 삭제→projection 처리→앱 종료·재실행→current 없음, history 및 공유 asset 유지 readback을 추가한다. same-receipt app/DMG 검증을 수행한다. README, PROJECT REQ-08, ROADMAP, SCHEDULE, MVP_RELEASE와 변경 영역 source.md를 실제 근거에 맞춘다. C1, C3, C5–C8.
- 검증: desktop assets build, desktop TypeScript 회귀, 영향 Rust/Tauri targets, fresh unsigned macOS package 및 동일 receipt initial/restart probe. 기존 검색·Graph 관련 성능 gate를 유지한다. git diff --check와 계획 validator를 통과한다. MCP 전용 테스트·전체 workspace aggregate, 다른 컴퓨터·실계정 Keychain·사람 GUI 승인은 제외한다.
- 완료/중단: 동일 source/app/DMG identity의 synthetic delete/restart smoke와 durable readback이 통과하고 문서 상태·archive 링크가 서로 일치한다. package 환경 실패는 미완료로 기록하며 source test로 대체하지 않는다.

## 6. Risks and Decisions

| 위험 | 통제 |
| --- | --- |
| 완전 삭제를 history/asset purge로 오해 | current catalog/pointer와 version history/asset 원본 소유를 분리; 공유 asset 원본 보존을 독립 assertion으로 검증 |
| fan-out 도중 process 종료로 유령 문서 또는 stale projection | ordered side effects, RecoveryRequired, same-version retry 및 restart query/projection 확인 |
| irreversible operation이 실제 사용자 자료에 적용 | 모든 자동 검증은 이름이 지정된 임시 synthetic profile에서만 수행; 사용자 app-data root 접근 금지 |
| 현재 구현 테스트를 다시 만들거나 결함을 가정 | Phase 1에서 있는 테스트를 먼저 실행하고 missing evidence에만 RED를 추가 |
| 목표가 남은 모든 미완료 기능으로 팽창 | REQ-08 단일 기능 범위; REQ-02/05/09/10/11/14/23/25 등은 별도 선택 계획에 남김 |
| release 인증 범위 혼동 | local packaged evidence만 기록; other-computer, clean-machine, human sign-off와 DOC-09는 별도 gate |

## 7. Definition of Done

- 사용자 확인 시 exact expected current version이 guard되고 conflict는 current, pointer, events와 projections에 쓰기 없이 실패한다.
- 성공 또는 같은 version 재시도 후 current projection과 pointer가 삭제되고 DocumentDeleted fan-out·durable work가 등록되며 projection worker가 backlog를 처리한다. 재시작 current query는 문서를 반환하지 않는다.
- version history와 공유 asset 원본 bytes, metadata 및 다른 문서의 참조가 보존된다.
- UI는 저장 완료·제목 확인·identity를 강제하고 failure/conflict 전 selection을 유지하며 success 뒤에만 열린 authoring을 닫고 route/projection을 갱신한다.
- 현재 source의 focused Rust/Tauri/desktop tests와 synthetic same-receipt packaged delete/restart probe가 통과한다. MCP 제외 workspace 전체 aggregate 미실행을 완료로 주장하지 않는다.
- AGENTS.md의 Layered/Clean Architecture, TDD/Tidy First, 설정·로그·복구·source documentation 규칙을 지키며 계획과 핵심 문서가 현재 근거·범위와 일치한다.
- 이 완료를 제품 전체 기능 완료, clean-machine/다른 플랫폼 인증 또는 최종 RC sign-off로 쓰지 않는다.

## 8. Next Actions

1. 삭제 관련 Rust/Tauri와 desktop 테스트를 현 source에서 실행해 기존 증거와 남은 계약 공백을 구분한다.
2. 빠진 보존·실패·재시작 assertion만 RED로 추가하고 최소 변경으로 구현한다.
3. Desktop UI/projection 연동과 synthetic packaged restart 흐름을 검증한다.
4. 같은 결과를 README, PROJECT, ROADMAP, SCHEDULE, MVP_RELEASE 및 변경 영역 source.md에 동기화한다.
