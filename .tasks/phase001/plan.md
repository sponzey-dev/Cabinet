# Phase 014 Development Plan: 문서 기능 완성도와 데이터 무결성 강화

## 0. Document Status

- 문서 목적: 현재까지 구현된 문서 기능을 실제 개인용 macOS 지식 관리 제품 수준으로 완성하기 위한 실행 계획을 정의한다.
- 기준 문서: `PROJECT.md`, `AGENTS.md`, `ROADMAP.md`, `README.md`를 상위 계약으로 사용한다.
- 현재 제품 범위: 개인 사용자의 macOS 로컬 설치형 지식 관리 앱으로 제한한다.
- 장기 설계 범위: Web, iOS, Android, Windows, Linux 및 서버형 확장을 막지 않는 포트와 유스케이스 경계를 유지한다.
- 개발 금지 범위: 사용자의 명시적 요구가 있기 전까지 멀티 사용자, 서버 호스팅, SaaS, 실시간 협업, 조직/RBAC UI, SSO, 과금, 관리자 콘솔을 구현하지 않는다.
- 핵심 사용자 목표: 사용자가 내부 Git, 내부 버전 ID, 저장 경로, snapshot reference를 알지 않아도 문서를 작성하고, 파일을 첨부하고, 변경 내용을 비교하고, 원하는 버전으로 안전하게 복원할 수 있어야 한다.
- 계획 완료 의미: 코드가 존재하는 것만으로 완료로 판단하지 않는다. 패키징된 macOS 앱에서 문서 작성부터 첨부, 이력, diff, 복원, 재시작 후 검증까지 사용자 흐름이 동작하고 정의된 테스트와 성능 기준을 통과해야 한다.
- 계획 표현 원칙: 도메인, 유스케이스, 포트, 상태 전이와 완료 기준은 특정 언어와 UI framework에 종속되지 않게 정의한다. 현재 구현 기술과 macOS 패키지 명칭은 기존 코드 위치와 현재 릴리스 검증 대상을 식별할 때만 사용한다.
- 우선순위 규칙: `AGENTS.md`와 이 계획이 충돌하면 `AGENTS.md`를 우선한다. 현재 기능 코드와 계획이 충돌하면 계획의 데이터 안전성 규칙을 먼저 실패 테스트로 고정한 뒤 코드를 변경한다.
- 실행 상태: `Completed`. Task 078~089와 Phase 014 current-source completion gate가 완료되었으며, 최종 증적은 19절과 `.tasks/release/completion-evidence-phase014.json`을 기준으로 한다.

## 1. Project Goal

### 1.1 최종 제품 목표

Sponzey Cabinet의 현재 최종 목표는 개인 PC에 한 번 설치한 뒤 별도 서버, 외부 DB, Git CLI, Node.js 설치, 환경 변수 편집 없이 사용할 수 있는 개인용 지식 관리 솔루션을 제공하는 것이다. 문서는 Markdown으로 관리하되 사용자는 내부 저장 방식과 버전 저장소를 인지하지 않는다.

문서 기능은 다음 사용자 계약을 충족해야 한다.

- 문서의 첫 번째 물리적 Markdown 라인을 사용자-facing 제목으로 사용한다.
- 문서를 생성하고 편집하고 저장하고 다시 열 수 있어야 한다.
- 다른 메뉴를 방문한 뒤 문서 메뉴로 돌아오면 마지막으로 작업하던 문서를 복원해야 한다.
- 문서 화면에서 파일을 첨부하고, 첨부 목록을 확인하고, 미리 보거나 열고, 문서와의 연결을 해제할 수 있어야 한다.
- 첨부 파일의 바이너리와 문서의 연결 관계를 분리해 관리해야 한다.
- 문서별 이력을 조회하고 현재 버전과 과거 버전, 과거 버전과 다른 과거 버전을 비교할 수 있어야 한다.
- diff는 한 줄 삽입 때문에 이후 모든 줄을 변경으로 표시하지 않는 순서 기반 비교여야 한다.
- 복원 전에 본문, 제목, 링크, 첨부 연결의 변경 내용을 확인할 수 있어야 한다.
- 복원은 과거 데이터를 덮어쓰지 않고 새로운 현재 버전을 추가해야 한다.
- 동시에 문서가 변경되었으면 오래된 미리보기로 복원하지 않고 충돌을 사용자에게 알려야 한다.
- 복원 도중 일부 저장이나 projection 갱신이 실패해도 재시도 가능한 복구 상태를 남겨야 한다.
- 현재 문서 조회와 이력 조회를 분리하고, 정상 인덱스 상태의 사용자-facing 조회와 검색은 p95 300ms 이내를 목표로 해야 한다.
- 화면, 접근성 이름, 오류 메시지, URL, 클립보드에 내부 UUID, 파일 경로, snapshot reference, Git 용어를 노출하지 않아야 한다.

### 1.2 이번 계획의 성공 결과

이번 계획이 완료되면 다음 흐름이 한 제품 경험으로 연결되어야 한다.

1. 사용자가 문서를 열고 첫 줄을 수정한다.
2. 저장하면 제목, 최근 문서, 검색 결과, 링크, 그래프 등 모든 projection이 같은 제목을 표시한다.
3. 문서 화면에서 파일을 첨부하면 첨부 관계 변경도 문서 이력으로 기록된다.
4. 사용자가 이력 패널에서 두 버전을 선택해 본문과 첨부 관계의 diff를 확인한다.
5. 과거 버전의 복원 미리보기를 열면 현재 문서에 적용될 변경만 정확히 표시된다.
6. 복원을 실행하면 예상 현재 버전 검증 후 새 버전이 추가되고 본문, 제목, 링크, 검색, 그래프, 첨부 관계가 일관되게 갱신된다.
7. 앱을 종료하고 다시 실행해도 복원 결과와 이력이 유지된다.
8. 중간 실패가 발생하면 앱이 성공으로 오인하지 않고 `RecoveryRequired` 상태와 복구 동작을 제공한다.

### 1.3 명시적 제외 범위

- 첨부 바이너리 내용 자체의 line diff 또는 binary diff
- 첨부 파일 자체의 독립 버전 편집기
- 실시간 공동 편집, 댓글, 승인 workflow
- 서버 동기화, 계정 로그인, 조직 권한 관리
- Web/iOS/Android/Windows/Linux 제품 구현과 릴리스 인증
- AI 자동 요약, OCR, CRM 자동화, 플러그인 마켓 기능
- 외부 Git provider, pull request, branch UI

제외 범위는 현재 phase에서 구현하지 않는다는 의미이며, 공통 domain/usecase/port를 해당 기능의 도입이 불가능한 구조로 만들라는 의미가 아니다.

## 2. Current Plan Assessment

### 2.1 확인한 현재 구현

| 영역                   | 현재 상태 | 검증된 내용                                                                                                  | 남은 핵심 문제                                                                                        |
| -------------------- | ----- | ------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------- |
| Markdown 편집          | 구현됨   | React + CodeMirror 편집, 저장 버튼, 단축키, 저장 상태와 durable readback 테스트가 존재한다.                                   | 현재 작업 트리 기준 전체 회귀와 패키지 앱 검증이 다시 필요하다.                                                           |
| 문서 제목                | 구현됨   | 첫 번째 물리적 Markdown 라인을 제목으로 파생하고 여러 화면에 전파하는 코드와 테스트가 존재한다.                                              | 새 diff/복원/첨부 버전 흐름에서도 동일 규칙을 한 번만 적용해야 한다.                                                      |
| 문서 메뉴 재진입            | 구현 중  | 마지막 문서로 복귀하기 위한 변경과 테스트가 현재 작업 트리에 존재한다.                                                                | 미커밋 상태이며 전체 route 회귀와 패키지 앱 검증이 필요하다.                                                           |
| 현재 문서 조회             | 구현됨   | 현재 문서와 이력 query path가 분리되어 있다.                                                                          | 복원 중 이중 current pointer가 어긋날 가능성을 제거해야 한다.                                                      |
| 문서 이력 저장             | 구현됨   | 로컬 version store와 cursor 기반 pagination이 존재한다.                                                           | desktop transport와 UI는 첫 페이지 위주이며 다음 페이지를 불러오지 못한다.                                             |
| 본문 diff 유스케이스        | 부분 구현 | 현재-버전, 버전-버전 비교 유스케이스와 테스트가 존재한다.                                                                       | 위치 기반 단순 줄 비교라 삽입/삭제 품질이 낮고 desktop/UI에 연결되지 않았다.                                               |
| 복원 미리보기              | 부분 구현 | 대상 버전을 읽고 변경 줄 수를 계산한다.                                                                                 | 실제 diff 내용을 표시하지 않으며 client가 보낸 expected current 값을 신뢰하는 경로가 있다.                                |
| 문서 복원                | 부분 구현 | 과거 snapshot으로 새 버전을 만들고 current를 갱신하며 readback/restart 테스트가 있다.                                         | operation identity, core-level stale guard, 원자적 commit, durable recovery journal, 첨부 관계 복원이 없다. |
| 첨부 저장                | 구현됨   | 선택, staging, content-addressed 저장, metadata, association, 목록, 미리보기, 연결/해제와 durable operation 테스트가 존재한다. | 문서 편집 화면 안의 첨부 UI가 없고 첨부 관계가 문서 버전 snapshot에 포함되지 않는다.                                          |
| 첨부 연결 해제             | 구현됨   | 문서 연결을 해제해도 공유 asset object를 즉시 삭제하지 않는다.                                                               | 연결 변경이 문서 이력으로 남지 않고 복원으로 되돌릴 수 없다.                                                             |
| 검색/링크/그래프 projection | 구현됨   | 문서 저장 및 첨부 연결 변경에 대한 일부 reindex 경로가 존재한다.                                                               | 복원 완료와 projection 완료가 하나의 사용자 상태로 일관되게 관리되지 않는다.                                                |
| 성능 측정                | 부분 구현 | 현재/이력/검색/백링크/그래프/첨부 metadata benchmark가 존재한다.                                                           | diff와 복원 미리보기, attachment-aware restore, UI diff rendering의 p95 측정이 없다.                         |
| 사용자 식별자 노출 방지        | 부분 구현 | visible version label과 일부 내부 경로 숨김이 적용되어 있다.                                                            | diff/복원 오류, 접근성 이름, URL, clipboard, 개발용 attribute까지 노출 정책을 재검증해야 한다.                            |
| 릴리스 증거               | 오래됨   | 이전 phase의 테스트 및 static browser smoke 기록이 존재한다.                                                          | 현재 source fingerprint와 다르므로 이번 phase 완료 증거로 재사용할 수 없다.                                          |

### 2.2 현재 테스트 기준선

계획 작성 시점에 다음 기존 테스트 묶음은 통과했다.

```text
node --test \
  apps/desktop/tests/document_history_presenter_tests.ts \
  apps/desktop/tests/desktop_document_ux_smoke_tests.ts \
  apps/desktop/tests/desktop_react_authoring_workbench_tests.ts \
  apps/desktop/tests/desktop_tauri_authoring_transport_tests.ts \
  apps/desktop/tests/desktop_asset_controller_tests.ts \
  apps/desktop/tests/desktop_document_menu_target_tests.ts

결과: 33 passed, 0 failed
```

```text
cargo test -p cabinet-usecases \
  --test compare_document_versions_tests \
  --test preview_document_restore_tests \
  --test restore_document_version_tests \
  --test asset_detail_unlink_tests \
  --test import_asset_operation_tests \
  --test attach_file_to_document_tests

결과: 19 passed, 0 failed
```

```text
cargo test -p cabinet-adapters \
  --test local_version_store_tests \
  --test durable_asset_association_catalog_tests \
  --test durable_asset_import_operation_repository_tests \
  --test local_content_addressed_asset_publisher_tests

결과: 11 passed, 0 failed
```

이 결과는 기존 기능의 기준선만 증명한다. 다음 항목은 증명하지 않는다.

- 순서 기반 정확한 line diff
- desktop command부터 React 화면까지의 version-version diff
- cursor pagination UI
- 첨부 관계가 포함된 version snapshot
- idempotent restore와 partial failure recovery
- attachment-aware restore
- 패키징된 macOS 앱 E2E
- diff와 restore preview p95 300ms

### 2.3 우선 해결해야 할 결손

#### Critical: 복원 원자성과 재시도 안전성

- 현재 core 복원 입력에는 `expected_current_version`과 `operation_id`가 없다.
- stale guard가 desktop runtime에만 있어 다른 adapter가 유스케이스를 직접 호출하면 보호되지 않는다.
- create/update/restore의 current record 갱신과 current pointer CAS가 분리되어 일부 성공 후 실패로 보고될 수 있다.
- append 성공 후 current 갱신이나 projection이 실패하면 orphan restore version 또는 불일치 projection이 남을 수 있다.
- UI/controller가 create/update/restore용 version ID와 snapshot reference를 생성하는 경로는 내부 저장 식별자를 presentation 계층에 누출한다.

#### High: 첨부 관계가 문서 이력에 포함되지 않음

- 현재 version snapshot은 본문 중심이며 첨부 association 집합을 담지 않는다.
- 파일 연결/해제만 변경하면 문서 이력이 생성되지 않는다.
- 문서 복원으로 첨부 관계를 과거 상태로 되돌릴 수 없다.
- 기존 snapshot에 첨부 정보가 없다는 사실을 빈 목록으로 해석하면 복원 시 현재 첨부를 모두 해제하는 데이터 손실이 발생한다.

#### High: diff 품질과 제품 연결 부족

- 현재 line diff는 같은 줄 번호끼리 비교하므로 한 줄 삽입 후 모든 후속 줄을 변경으로 표시할 수 있다.
- diff 결과에 hunk, 이전/새 줄 번호, 제목 변경, 첨부 추가/제거 summary가 없다.
- desktop command와 UI가 compare usecase를 사용하지 않는다.
- 복원 미리보기 화면은 변경 줄 수만 보여 주고 실제 변경 내용을 확인할 수 없다.

#### Medium: 이력과 첨부 UI 단절

- 이력 저장소는 cursor를 지원하지만 UI는 첫 페이지 이후를 불러오지 못한다.
- 문서 편집 화면에서 첨부 파일을 다룰 수 없고 별도 첨부 메뉴로 이동해야 한다.
- 메뉴 이동 후 마지막 문서 복귀 변경은 현재 작업 트리에서 회귀 검증이 끝나지 않았다.

#### Medium: 성능과 릴리스 증거 부족

- diff와 복원 미리보기 benchmark가 없다.
- 큰 문서 diff의 동기 처리 한계와 fallback 정책이 없다.
- 이전 phase 증거는 현재 source fingerprint와 일치하지 않는다.

### 2.4 재검토 결과와 이번 개정에서 고정한 사항

#### 유지할 강점

- 현재 문서 조회, 이력 조회, version 조회가 서로 다른 query path로 분리되어 있다.
- version store, current-version pointer, attachment store, association catalog, projection writer가 port/adapter 경계를 갖고 있다.
- 저장, 복원, 첨부 기능에 단위 및 통합 테스트가 이미 존재해 TDD 확장의 기준선으로 사용할 수 있다.
- 파일 bytes와 document association이 분리되어 있어 공유 asset의 안전한 unlink 규칙을 확장할 수 있다.
- 사용자 화면에서 내부 version ID와 경로를 숨기기 위한 presenter 기반이 존재한다.

#### 기존 계획에서 보강해야 했던 부분

- 기준 상태가 미결정이었고 저장 기술별 선택 여지가 남아 구현자가 아키텍처 결정을 반복해야 했다.
- Phase 사이 선행조건, 필수 산출물, 다음 Phase 진입 gate가 명시되지 않았다.
- 상태 목록은 있었지만 Event, Guard, Side Effect, Log Event mapping이 표로 고정되지 않았다.
- attachment command의 `operation_id`와 `expected_current_version` 계약이 restore만큼 구체적이지 않았다.
- 큰 diff 처리에서 polling 또는 streaming을 선택하도록 남겨 실행 방식이 모호했다.
- Field Debug Log 활성화 주체가 개인용 로컬 제품 범위에서 누구인지 명시되지 않았다.
- 필수 검증 기준과 제품 요구사항을 Phase 및 테스트에 연결하는 추적성 표가 없었다.

#### `AGENTS.md` 충돌 해결

- 현재 구현의 desktop runtime stale guard만으로는 부족하므로 expected-current 검증을 공통 usecase/commit 계약으로 이동한다.
- restore version append 뒤 current 전환 실패가 성공 이력으로 보이지 않아야 한다는 규칙을 지키기 위해 version을 먼저 “준비”하고 current pointer CAS를 commit 선형화 지점으로 사용한다.
- current pointer CAS 전에 실패하거나 conflict가 발생한 준비 version은 일반 history에 공개하지 않는다.
- current pointer CAS 뒤 projection 갱신이 실패하면 이미 commit된 revision을 되돌리지 않고 `RecoveryRequired`로 기록하고 재개한다.
- 현재 릴리스 검증은 macOS 개인용 로컬 앱으로 제한하되 domain/usecase/port 계약에는 특정 UI framework 또는 OS 타입을 넣지 않는다.

## 3. Architecture Direction

### 3.1 계층별 책임

#### Domain

- 문서 제목 파생 규칙을 순수 규칙으로 유지한다.
- 문서 버전 참조, 첨부 snapshot 상태, attachment association delta를 값 객체로 표현한다.
- 복원 가능 여부, legacy attachment snapshot 처리 규칙, missing asset 처리 규칙을 외부 I/O 없이 판단한다.
- UI framework, command framework, platform SDK, 파일시스템, DB, 환경 변수 타입을 import하지 않는다.

#### UseCase

- `GetCurrentDocument`, `ListDocumentHistory`, `CompareDocumentVersions`, `PreviewDocumentRestore`, `RestoreDocumentVersion`, `AttachFileToDocument`, `UnlinkAssetFromDocument`를 명시적 입력/출력으로 제공한다.
- 버전 ID, operation ID, snapshot reference, 시간은 주입된 port로 생성한다.
- create/update/attach/link/unlink/restore의 presentation input에서 version ID와 snapshot reference를 받지 않는다.
- expected current 검증, 복원 상태 전이, attachment reconciliation, projection 요청을 조합한다.
- 외부 저장소를 concrete type이 아니라 port로 호출한다.

#### Adapter

- command bridge와 presentation controller는 사용자 입력을 command DTO로 변환한다.
- cursor, user-visible version ordinal, selection state를 UI 모델로 변환한다.
- 내부 ID를 화면에 직접 렌더링하지 않고 opaque token으로만 왕복시킨다.
- 오류 코드를 사용자 행동 가능한 메시지로 매핑한다.

#### Infrastructure

- local version store, current pointer, attachment catalog, content-addressed object store, operation journal, search/graph projection을 구현한다.
- migration과 startup recovery를 실행한다.
- 파일 선택, 파일 열기, 경로 결정은 macOS platform adapter에 둔다.
- 외부 설정은 bootstrap에서 한 번만 읽고 검증된 불변 config/policy 객체를 주입한다.

### 3.2 의존 방향

```text
Presentation/Command Adapter
  -> Document/Attachment UseCase
    -> Domain Rules
    -> VersionStorePort
    -> DocumentIdentityPort
    -> DocumentRevisionCommitPort
    -> AssetAssociationPort
    -> AssetObjectPort
    -> DocumentOperationJournalPort
    -> ProjectionPort

VersionStoreAdapter -> VersionStorePort
RevisionCommitAdapter -> DocumentRevisionCommitPort
AssetCatalogAdapter -> AssetAssociationPort
ContentAddressedStoreAdapter -> AssetObjectPort
```

다음 의존은 금지한다.

```text
Domain -> UI Framework/Platform SDK/FileSystem/DB
UseCase -> ConcreteVersionStore
Presentation -> snapshot path generator
UI -> version ID generation rule
Restore UseCase -> process environment lookup
```

### 3.3 목표 데이터 계약

#### Version snapshot

```text
DocumentVersionSnapshot
  document_id
  version_id
  revision_number
  body
  created_at
  attachment_snapshot

AttachmentSnapshotState
  Known(asset_references)
  LegacyUnknown

VersionedAssetReference
  asset_id
  label_at_version
```

- `LegacyUnknown`을 빈 목록과 구분한다.
- 기존 snapshot에 첨부 정보가 없으면 복원 미리보기에서 “이 버전에는 첨부 이력 정보 없음”을 표시한다.
- `LegacyUnknown` 대상 복원은 현재 첨부 관계를 보존한다.
- asset bytes는 version snapshot에 복사하지 않는다.
- document restore는 association 집합만 복원한다.
- `revision_number`는 workspace/document 범위에서 단조 증가하며 immutable history entry에 저장한다.
- UI는 `revision_number`와 timestamp로 “버전 12 · 2026-07-16 14:32” 같은 label을 만들고 내부 version ID를 표시하지 않는다.
- legacy history의 `revision_number`는 oldest-to-newest 순서로 결정적으로 migration하며 같은 migration 재실행에서 값이 바뀌지 않아야 한다.

#### Diff result

```text
DocumentDiffResult
  left_revision_label
  right_revision_label
  title_change
  body_hunks
  body_summary
  attachment_change
  completeness

DiffHunk
  old_start
  old_count
  new_start
  new_count
  lines

DiffLine
  kind = Context | Added | Removed
  old_line_number?
  new_line_number?
  text

AttachmentChange
  state = Known | LegacyUnknown
  added
  removed
  unchanged_count
  missing_assets
```

- text는 결과 DTO에만 존재하며 Product/Field Debug Log에 기록하지 않는다.
- UI는 내부 version ID 대신 “현재”, “버전 12”, 날짜 등 사용자 label을 표시한다.

#### Restore command

```text
RestoreDocumentVersionInput
  document_id
  target_version_token
  expected_current_version_token
  operation_id

RestoreDocumentVersionOutput
  operation_id
  new_current_revision
  restored_body
  attachment_result
  projection_status
```

- `operation_id`는 동일 사용자 action의 재시도를 식별한다.
- usecase가 ID generator와 clock port로 새 version metadata를 만든다.
- UI는 복원용 version ID나 snapshot reference를 생성하지 않는다.
- 미리보기 출력이 authoritative current version token을 반환하고 apply command가 이를 그대로 사용한다.

#### Attachment mutation command

```text
ChangeDocumentAttachmentInput
  document_id
  expected_current_version_token
  operation_id
  action = Attach | LinkExisting | Unlink
  asset_input_or_token

ChangeDocumentAttachmentOutput
  operation_id
  new_current_revision
  association_summary
  projection_status
```

- attach/link/unlink도 문서 상태 변경이므로 expected-current guard를 적용한다.
- 같은 `operation_id` 재시도에서 asset object, association, document revision을 중복 생성하지 않는다.
- 파일 저장 후 document revision conflict가 발생하면 저장된 object를 문서에 연결하지 않고 unreferenced reconciliation 대상으로 기록한다.

### 3.4 기준 상태와 commit 결정

다음 결정을 이번 계획의 고정 아키텍처로 사용한다.

- 문서의 versioned 기준 상태는 immutable `DocumentVersionSnapshot`이다.
- 문서의 현재 상태를 선택하는 기준은 `CurrentDocumentVersionPointer`다.
- stable document identity와 삭제 여부처럼 version과 독립적인 정보는 `DocumentIdentityPort`가 관리한다.
- 현재 문서 record, 제목, 첨부 association catalog, 검색, 링크/백링크, Graph는 pointer가 선택한 revision에서 재구성 가능한 projection이다.
- current query는 pointer를 먼저 읽고 정확한 snapshot을 조회한다. 최적화된 current projection을 사용할 때는 projection revision이 pointer와 같은지 검증하고, 다르면 authoritative snapshot을 반환한 뒤 repair를 요청한다.
- history는 commit이 완료된 revision만 노출한다. 준비 중이거나 conflict로 폐기된 version을 일반 이력에 표시하지 않는다.

`DocumentRevisionCommitPort`는 저장 기술과 무관하게 다음 계약을 보장해야 한다.

```text
prepare(operation_id, expected_current, snapshot)
  -> Prepared | ExistingOperation | Conflict

commit_prepared(operation_id)
  linearization point = expected-current pointer compare-and-set
  -> Committed(new_current) | Conflict | RecoveryRequired

publish_history_and_projections(operation_id)
  -> Completed | RecoveryRequired
```

- prepare 단계는 immutable snapshot을 durable하게 저장하되 일반 history에서 보이지 않게 한다.
- expected current가 다르면 pointer, current projection, history, association projection을 변경하지 않는다.
- pointer CAS가 성공한 시점을 primary commit으로 정의한다.
- CAS 전 실패한 prepared snapshot은 사용자의 성공 history가 아니며 cleanup/reconciliation 대상이다.
- CAS 후 history index 또는 projection 갱신 실패는 committed revision을 되돌리지 않고 `RecoveryRequired`로 남긴다.
- startup recovery는 operation journal을 읽고 history publication, current projection, attachment association, 검색, 링크, Graph projection을 idempotent하게 재개한다.
- 동일 `operation_id` 재요청은 새 revision을 만들지 않고 기존 terminal result 또는 현재 recovery state를 반환한다.
- `DocumentOperationJournalPort`는 create/update/attach/link/unlink/restore의 operation kind, expected current, prepared revision, primary commit 여부, 마지막 완료 projection step과 terminal result를 durable하게 보관한다.

### 3.5 오류 계약

모든 경계는 자유 텍스트 오류가 아니라 다음 안정적 분류를 사용한다.

| Error category       | 의미                                                  | Retry                | 사용자 행동                  |
| -------------------- | --------------------------------------------------- | -------------------- | ----------------------- |
| `InvalidInput`       | 입력 형식 또는 policy 위반                                  | 아니오                  | 입력 수정                   |
| `NotFound`           | 문서, version, asset이 존재하지 않음                         | 아니오                  | 목록 새로고침 또는 다른 대상 선택     |
| `Conflict`           | expected current와 실제 current가 다름                    | preview 재실행 후 가능     | 최신 문서와 diff 다시 확인       |
| `StorageUnavailable` | primary write 전에 저장소 접근 실패                          | 가능                   | 동일 operation 재시도        |
| `RecoveryRequired`   | primary commit 뒤 history/projection/readback 미완료    | 복구 command로 가능       | 복구 계속 또는 앱 재시작          |
| `CorruptedData`      | pointer, snapshot, metadata가 검증 실패                  | 자동 수정 금지             | 안전 진단 및 backup 후 복구     |
| `MissingDependency`  | known attachment snapshot이 참조한 asset object가 없음     | asset 복구 후 가능        | asset을 복구하고 preview 재실행 |
| `TooLarge`           | 동기 diff 한계 초과                                       | background query로 가능 | 백그라운드 비교 진행             |
| `Cancelled`          | 사용자가 picker/dialog/job을 취소                          | 아니오                  | 변경 없음                   |
| `Expired`            | process-local read-only query job이 앱 종료 또는 TTL로 폐기됨 | 새 query로 가능          | 비교 다시 실행                |

- adapter는 category를 보존하고 사용자 문구만 변환한다.
- 모든 retryable error는 동일 `operation_id` 재사용 여부를 출력 계약으로 알려야 한다.
- 오류 메시지와 로그에 raw document/version/asset ID, snapshot path, 원문 내용을 포함하지 않는다.

## 4. Development Principles

### 4.1 TDD

모든 기능 변경은 다음 순서를 지킨다.

1. 현재 실패를 표현하는 테스트를 먼저 작성한다.
2. 테스트가 의도한 이유로 실패하는지 확인한다.
3. 테스트를 통과하는 최소 구현을 작성한다.
4. 중복과 구조 문제를 정리한다.
5. 관련 단위, 통합, adapter, UI 테스트를 다시 실행한다.
6. 패키지 앱 사용자 흐름을 검증한다.

### 4.2 Tidy First

- 이름 변경, port 추출, fixture 정리, 파일 이동은 동작 변경과 분리한다.
- 현재 복원 DTO 정리와 restore semantics 변경을 한 commit에 섞지 않는다.
- diff 알고리즘 교체 전에 기존 compare entry point와 presenter 계약을 작은 정리 변경으로 고정한다.
- attachment snapshot schema 추가 전에 migration fixture와 legacy fixture를 분리한다.
- 현재 작업 트리의 문서 메뉴 재진입 변경은 다음 기능 변경 전에 독립적으로 테스트하고 정리한다.

### 4.3 설정

- 새 정책은 환경 변수로 추가하지 않는다.
- `DiffPolicy`, `HistoryPagePolicy`, `RestoreRecoveryPolicy`, `AttachmentPolicy`를 bootstrap에서 생성해 명시적으로 주입한다.
- 기본값만으로 clean machine에서 실행되어야 한다.
- 실행 중 설정 재조회나 동적 변경 API를 만들지 않는다.

### 4.4 로그

- 모든 새 로그는 Product, Field Debug, Development 중 하나로 분류한다.
- 문서 본문, 제목 원문, 파일명 원문, 로컬 경로, token, version snapshot 내용을 기록하지 않는다.
- operation ID와 문서 ID는 필요한 경우 마스킹 또는 안정적인 hash로 기록한다.
- 정상 diff 조회를 Product Log에 매번 기록하지 않는다. 실패, slow query, 복원 상태 변화처럼 운영 판단에 필요한 이벤트만 기록한다.

## 5. Implementation Phases

### 5.1 Phase dependency and deliverable map

기본 실행 순서는 `Phase 0 -> 1 -> 2 -> 3 -> 4 -> 5 -> 6 -> 7 -> 8`로 고정한다. Phase 1과 Phase 2는 기술적으로 병렬화할 수 있지만 같은 개발자가 수행할 때는 diff 계약을 먼저 고정한 뒤 version schema를 변경한다. 선행 Phase의 exit gate가 통과하지 않으면 후속 Phase의 기능 구현을 시작하지 않는다.

| Phase | Required predecessor | 필수 산출물                                                                                                                        | 다음 단계 진입 gate                                              |
| ----- | -------------------- | ----------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------- |
| 0     | 없음                   | 현재 source fingerprint, 경계 inventory, 내부 ID 노출 inventory, 기준선 테스트 결과                                                           | 현재 작업 트리의 문서 route 회귀가 통과하고 미검증 항목이 명시됨                    |
| 1     | 0                    | sequence diff contract, hunk DTO, sync-limit policy, unit/property/performance test                                           | insertion/deletion 정확성과 결정성이 증명됨                           |
| 2     | 1                    | attachment-aware snapshot schema, revision number migration, legacy fixture, revision commit port와 operation journal contract | legacy 데이터 무손실, mutation 멱등성과 idempotent migration이 증명됨    |
| 3     | 2                    | compare query DTO, attachment diff, opaque cursor/token mapper, background diff query contract                                | current-version/version-version/pagination adapter 계약이 통과함 |
| 4     | 3                    | restore state machine, durable operation journal, guarded commit adapter, failure-injection evidence                          | conflict 무변경, retry 멱등성, restart recovery가 증명됨             |
| 5     | 4                    | history/diff/restore presenter와 UI, 접근성 계약, 사용자 오류 mapping                                                                    | 내부 ID 비노출과 주요 keyboard flow가 통과함                           |
| 6     | 5                    | document attachment panel, attachment mutation state machine, attachment-only history/diff/restore E2E                        | 문서 화면의 attach/open/unlink가 version 흐름과 연결됨                 |
| 7     | 6                    | projection freshness contract, repair usecase, startup reconciliation evidence                                                | 모든 projection이 authoritative revision으로 수렴함                |
| 8     | 7                    | 성능 보고서, clean/migrated/backup profile 결과, packaged release evidence                                                           | Definition of Done 전체 항목이 현재 fingerprint에서 통과함             |

### 5.2 공통 Phase 실행 산출물

각 Phase는 완료 전에 다음 증거를 남긴다.

- 변경 전 실패 테스트 이름과 실패 이유
- 최소 구현 후 통과한 단위/유스케이스/adapter/UI 테스트 목록
- Tidy First 변경과 기능 변경의 분리 기록
- 변경된 port와 DTO의 입력, 출력, error contract
- 설정 객체 추가 여부와 bootstrap 전달 경로
- Product/Field Debug/Development Log 분류표
- 상태머신 적용 여부와 적용하지 않는 경우의 근거
- 실행한 명령, exit code, 통과/실패 수
- 미해결 위험과 후속 Phase 인계 사항
- source fingerprint와 검증 시각

의도나 코드 존재만으로 체크하지 않는다. 테스트를 실행하지 않았으면 해당 검증 항목은 미완료로 둔다.

### 5.3 Document UI/UX Master Plan

#### 5.3.1 UI 최종 목표와 설계 기준

현재 UI 작업의 최종 목표는 macOS 개인용 로컬 지식 관리 앱에서 사용자가 문서 작성, 저장, 탐색, 연결 확인, 첨부 관리, 이력 비교, 복원을 하나의 일관된 작업 공간에서 수행하게 만드는 것이다. `Penpot 20260713` 디자인을 시각 기준선으로 유지하되, 실제 데이터 안전성, 접근성, 가독성, 일관된 사용자 흐름이 시안의 부분적 외형보다 우선한다.

- 모든 route에서 sidebar, topbar, content origin, typography, control height, 언어, 상태 표현을 고정한다.
- 문서 화면을 파일 편집기가 아니라 지식 작업 공간으로 표현한다. 파일명, 로컬 경로, raw document/version/asset ID, snapshot reference, Git 용어를 사용자에게 노출하지 않는다.
- 문서 제목은 첫 번째 물리적 Markdown line에서만 파생한다. 별도 제목 필드와 이름 변경 action을 만들지 않는다.
- 화면에 표시하는 한국어 문구는 단일 catalog를 통해 공급한다. component 내부의 임의 한국어/영어 문자열을 금지한다.
- 문서 저장, 첨부, 비교, 복원 상태는 명시적 presentation state로 표현하고 여러 boolean flag 조합으로 관리하지 않는다.
- 기본 화면은 조용하고 반복 작업에 적합한 생산성 도구로 구성한다. 설명용 hero, 장식용 카드, 중첩 카드, route별 테마 변경을 사용하지 않는다.
- icon-only action은 통일된 icon set, accessible name, hover/focus tooltip을 갖는다. 텍스트 기호와 수동 SVG를 action icon으로 사용하지 않는다.
- 현재 설치·릴리스 대상은 macOS 데스크톱 앱으로 고정한다. 모바일 navigation, Web 제품 UI, Windows/Linux 제품 인증, 서버·조직·관리자·과금·SSO UI를 이 계획에 포함하지 않는다.

#### 5.3.2 현재 UI 평가와 해결 대상

| 영역       | 현재 자산                                              | 확인된 부족함                                                                        | 이번 계획의 결정                                                                                     |
| -------- | -------------------------------------------------- | ------------------------------------------------------------------------------ | --------------------------------------------------------------------------------------------- |
| 공통 shell | 모든 주요 route에 공통 sidebar/topbar/main 구조가 존재한다.      | route별 accent와 일부 위치·문구가 달라 동일 제품처럼 보이지 않을 수 있다.                               | shell geometry와 neutral palette를 고정하고 route accent는 작은 selected indicator에만 사용한다.             |
| 언어       | 한국어 catalog와 exposure audit가 존재한다.                 | component 내부 hard-coded 문구와 일부 영어 상태명이 남을 수 있다.                                | visible, aria, tooltip, empty/error copy를 catalog key로만 공급한다.                                 |
| 문서 편집    | CodeMirror source/split/preview mode와 저장 상태가 존재한다. | editor 주변 정보가 여러 카드로 쌓이고 문서 본문보다 시각 우선순위가 높다.                                  | 편집기를 주 작업면으로 유지하고 우측 정보는 tabbed inspector로 통합한다.                                              |
| 연결 정보    | 연결 문서와 지식 지도 preview가 존재한다.                        | 장식용 graph preview와 실제 탐색 action의 경계가 불명확하다.                                    | `연결` inspector에서 backlink/outgoing/local graph를 실제 데이터와 action으로 제공한다.                        |
| 이력       | 이력 목록과 복원 preview 진입점이 존재한다.                       | 실제 hunk, 첨부 변화, 두 version 비교, pagination, recovery UX가 부족하다.                   | inspector의 이력 목록과 별도 compare workspace를 연결한다.                                                 |
| 첨부       | 독립 asset route와 backend 기능이 존재한다.                  | 문서 작성 문맥에서 attach/open/preview/unlink가 완결되지 않는다.                               | 문서 inspector의 `첨부 파일` tab에서 전체 lifecycle을 제공한다.                                               |
| 시각 체계    | CSS token 일부와 8px 이하 radius가 존재한다.                 | 작은 8~10px 글자, direct hex, route별 tone, 텍스트 기호 icon이 혼재한다.                      | semantic token, 최소 글자 크기, 공통 icon dependency, 상태별 token을 확정한다.                                |
| 반응형      | 좁은 viewport에서 일부 column이 아래로 이동한다.                 | 고정 inspector와 toolbar가 최소 창에서 action을 가리거나 page overflow를 만들 수 있다.             | breakpoint별 sidebar/inspector 동작과 최소 control geometry를 계약으로 테스트한다.                            |
| 식별 정보    | visible ID/path exposure audit가 존재한다.              | data attribute, accessibility name, URL, clipboard까지 포함한 전체 surface 계약이 불완전하다. | opaque action token은 controller closure/state에만 두고 DOM 문자열 surface scanner를 release gate로 둔다. |

#### 5.3.3 정보 구조와 route 계약

공통 정보 구조는 다음과 같이 고정한다.

```text
WorkspaceShell
  Sidebar
    NewDocumentAction
    PrimaryNavigation
      Home
      Search
      Document
      Graph
      Canvas
      Assets
      Backup
    RecentDocuments
    LocalWorkspaceStatus
  Topbar
    RouteContext
    GlobalSearchAction
    RouteActions
  MainWorkspace
    RouteSurface
```

- `문서` navigation은 마지막으로 정상 열렸던 문서를 연다.
- 마지막 문서가 삭제되었거나 읽을 수 없으면 검색 route로 이동하지 않는다. 문서 surface 안에서 최근 문서 목록과 `새 문서` action을 가진 empty state를 표시한다.
- Home 또는 Search에서 문서를 선택하면 같은 Document route 계약으로 이동하고 선택 문서를 마지막 문서로 기록한다.
- Graph, Canvas, Assets에서 문서를 열면 Document route로 이동하되 뒤로 가기 context를 보존한다.
- route 전환으로 sidebar 폭, topbar 높이, content 시작 위치, 기본 배경색, 기본 글꼴, locale을 변경하지 않는다.
- 미래 서버 기능을 암시하는 workspace switcher, tenant selector, member avatar stack, admin navigation을 표시하지 않는다.

문서 route의 정보 구조는 다음과 같이 고정한다.

```text
DocumentWorkspace
  DocumentHeader
    BackContext
    DerivedTitle
    SaveState
    PrimaryActions
  AuthoringToolbar
    SourceSplitPreviewSegment
    MarkdownActions
    ContextPanelToggle
  DocumentBody
    EditorAndPreview
    DocumentInspector
      ConnectionsTab
      AttachmentsTab
      HistoryTab
      InformationTab
  CompareWorkspace or RestoreDialog
  OperationStatusRegion
```

- `DocumentInspector`는 연결, 첨부 파일, 이력, 정보 중 한 tab만 표시한다. 각 정보를 별도 카드로 세로 적층하지 않는다.
- local graph는 `연결` tab의 실제 탐색 도구로 제공한다. 문서 편집 화면에 장식용 graph card를 추가하지 않는다.
- diff는 폭 320px inspector 안에 압축하지 않는다. 중앙 작업면을 compare mode로 전환하거나 별도 full-width overlay를 사용한다.
- restore 확인은 modal dialog로 제공하되, 실제 diff 탐색은 compare workspace에서 수행한다.

#### 5.3.4 화면 geometry와 반응형 계약

| 창 폭          | Sidebar                          | Main workspace                   | Inspector               | Toolbar                          |
| ------------ | -------------------------------- | -------------------------------- | ----------------------- | -------------------------------- |
| `>= 1280px`  | 232~248px 고정, 사용자가 명시적으로 접을 수 있음 | editor 최소 560px, 남은 폭 사용         | 320~360px, tabbed panel | 한 줄 유지, 중요 action 우측 고정          |
| `960~1279px` | 220~240px                        | editor가 우선 폭 사용                  | 기본 접힘, 우측 overlay로 열림   | overflow menu에 낮은 우선순위 action 이동 |
| `760~959px`  | 기본 접힘, navigation drawer로 열림     | source 또는 preview 단일 mode를 기본 사용 | modal drawer            | save와 mode control을 항상 표시        |

- macOS package의 최소 지원 창 크기는 `760x640`으로 검증한다.
- page 전체 수평 scroll을 금지한다. CodeMirror와 diff code 영역만 자체 수평 scroll을 허용한다.
- topbar는 48~52px, document toolbar는 40~44px 범위의 안정된 높이를 사용한다.
- icon button은 32~36px의 고정 box를 사용하고 focus ring이 인접 control을 밀어내지 않게 한다.
- editor, preview, inspector는 `minmax`, 고정 toolbar height, 독립 overflow 영역을 사용해 loading/error/long title로 layout이 움직이지 않게 한다.
- split mode는 각 pane 최소 360px를 확보할 수 있을 때만 제공한다. 그보다 좁으면 source 또는 preview 단일 mode로 자동 표현하되 사용자의 content를 변경하지 않는다.
- 200자 제목, 긴 한글 단어, 200개 이력, 100개 첨부 fixture에서 button과 text가 겹치지 않아야 한다.

#### 5.3.5 시각 언어와 디자인 token

- neutral background/surface/border/text token을 shell 전체에서 공유한다.
- primary action과 focus에는 restrained teal을 사용한다.
- 정보 상태는 blue, 주의 상태는 amber, destructive/error는 red를 사용한다. route별 전체 surface 색상 변경을 금지한다.
- 기본 body text는 13~15px, control text는 최소 12px, metadata는 최소 11px로 고정한다. 10px 이하 visible text를 금지한다.
- spacing scale은 `4, 8, 12, 16, 24, 32`로 제한한다.
- radius는 `4, 6, 8`만 사용하고 개별 item card는 8px를 넘지 않는다.
- letter spacing은 `0`으로 고정하고 viewport 폭으로 font size를 계산하지 않는다.
- gradient, decorative orb, blurred background, nested card, section 전체를 떠 있는 card로 표현하는 방식을 금지한다.
- direct color literal은 semantic token 정의부 외부에서 사용하지 않는다. 기존 direct hex는 동작 변경과 분리한 Tidy First slice에서 token으로 이동한다.
- 상태 token은 `default`, `hover`, `pressed`, `selected`, `focus`, `disabled`, `loading`, `success`, `warning`, `error`를 갖는다.
- icon set은 `lucide` 계열의 React 호환 package 하나로 통일한다. 현재 dependency가 없으므로 U0에서 package 선택, license 확인, lockfile 고정, tree-shaking smoke를 함께 수행한다.
- Save, Search, Attach, History, Compare, Restore, Close, Back, Chevron, More, Preview, Edit action은 icon을 사용한다. 익숙하지 않은 icon에는 한국어 tooltip과 `aria-label`을 동일 catalog key에서 공급한다.
- source/split/preview는 segmented control로 제공하고 selected 상태를 색상 이외의 indicator와 `aria-pressed` 또는 적합한 tab semantics로 표시한다.

#### 5.3.6 UI component 책임

| Component/Presenter      | 책임                                                               | 금지 책임                                         |
| ------------------------ | ---------------------------------------------------------------- | --------------------------------------------- |
| `WorkspaceShell`         | 공통 navigation, route context, shell geometry, local workspace 상태 | route별 domain query 실행, 문서 ID 표시              |
| `DocumentHeader`         | 파생 제목, save 상태, 주요 action, 이전 context                            | 제목 별도 저장, version ID 생성                       |
| `AuthoringToolbar`       | editor mode와 Markdown command 요청                                 | 문서 내용 직접 저장, domain validation 복제             |
| `DocumentEditorViewport` | CodeMirror/preview 렌더링, selection, scroll                        | filesystem 접근, diff 계산                        |
| `DocumentInspector`      | tab selection, panel lifecycle, focus 복귀                         | 여러 panel 동시 적층, 숨겨진 query 실행                  |
| `ConnectionsPanel`       | outgoing/backlink/local graph projection 표시와 문서 열기               | graph projection 생성, raw document ID 노출       |
| `AttachmentsPanel`       | attach/open/preview/unlink action과 operation 상태 표시               | 파일 picker 직접 호출, object path 해석               |
| `HistoryPanel`           | cursor 이력 목록, 선택, load-more, compare 시작                          | cursor 파싱, snapshot load                      |
| `DiffWorkspace`          | typed hunk/title/attachment delta 렌더링과 탐색                        | client-side diff 재계산                          |
| `RestorePreviewDialog`   | 대상 label, 변경 summary, 위험/복구 상태, apply/cancel                     | restore write 직접 실행, optimistic success 표시    |
| `OperationStatusRegion`  | saving/attaching/restoring/recovery 상태의 접근 가능한 알림                | 원문 document/file/error dump                   |
| Presenter/Controller     | usecase 결과를 화면 state와 한국어 copy key로 mapping                      | framework 밖 domain rule 생성, raw error code 표시 |

UI component는 framework-neutral presenter 계약을 먼저 정의한다. 현재 React component는 해당 계약의 adapter로 취급하고, CodeMirror와 Tauri API는 각각 editor/platform adapter에만 둔다.

#### 5.3.7 핵심 사용자 흐름

##### A. 문서 재진입과 열기

1. 사용자가 sidebar의 `문서`를 선택한다.
2. controller가 마지막 유효 문서 token을 local navigation port에서 조회한다.
3. 유효하면 current document query를 실행하고 skeleton 또는 `불러오는 중` 상태를 표시한다.
4. 유효하지 않으면 Document route 내부 empty state에서 최근 문서와 새 문서 action을 표시한다.
5. 성공 후 제목, 본문, 저장 상태, inspector tab을 같은 document generation에 연결한다.
6. 이전 document generation의 비동기 응답은 폐기한다.

##### B. 편집과 저장

1. CodeMirror 변경으로 `Clean -> Dirty` 전이를 수행한다.
2. 사용자가 저장 action 또는 macOS save command를 실행하면 `Dirty -> Saving`으로 전이한다.
3. expected-current를 포함한 save usecase를 호출한다.
4. 성공 readback 뒤에만 `Saved -> Clean`으로 전이하고 첫 줄에서 파생한 제목을 모든 projection에 반영한다.
5. conflict는 `SaveFailed`가 아니라 `Conflict`로 표시하고 최신 문서 다시 불러오기와 현재 편집 내용 보존 action을 제공한다.
6. route 이동 또는 창 닫기 시 Dirty이면 `저장`, `저장하지 않고 이동`, `취소` dialog를 제공한다.

##### C. 문서 첨부

1. 사용자가 inspector의 `첨부 파일` tab에서 attach icon을 선택한다.
2. platform adapter가 file picker를 열고 safe input DTO를 반환한다.
3. validation과 operation 진행 상태를 목록 상단의 단일 status row에 표시한다.
4. 완료 후 첨부 목록, 문서 이력, current revision을 함께 refresh한다.
5. 실패 시 안정적인 사용자 category와 재시도/취소/복구 action을 표시한다.
6. unlink는 `문서에서 연결 해제`로 표현하고 asset object 삭제를 암시하지 않는다.

##### D. 이력 비교

1. 사용자가 `이력` tab을 연다.
2. 첫 50개 revision을 최신순으로 표시하고 목록 끝에 `이전 이력 더 보기` button을 둔다.
3. 100개를 넘으면 list virtualization을 적용하며 keyboard focus index를 유지한다.
4. 한 revision의 기본 action은 `현재 문서와 비교`다.
5. `두 버전 비교` mode에서는 기준과 비교 대상을 명시적으로 선택하고 같은 revision 선택을 거부한다.
6. compare workspace는 제목, 본문 hunk, 첨부 추가/제거/unknown을 각각 분리해 표시한다.
7. `현재 문서로 돌아가기` action은 editor selection과 scroll state를 복구한다.

##### E. 복원

1. compare workspace에서 과거 revision을 대상으로 `이 버전으로 복원`을 선택한다.
2. authoritative current 기준 preview를 다시 요청한다.
3. dialog에는 대상 revision label, 제목 변화, 추가/삭제 줄 수, 첨부 변화, missing/unknown 경고를 표시한다.
4. apply 중 dialog를 닫아도 operation을 취소된 것으로 위장하지 않고 operation status region에서 진행 상태를 유지한다.
5. 성공은 새 revision readback과 projection 검증 뒤에만 표시한다.
6. conflict는 preview 갱신 action을, `RecoveryRequired`는 `복구 계속` action을, missing asset은 영향 설명과 복원 중단을 제공한다.

#### 5.3.8 Presentation state machine

```text
EditorState:
  Loading -> Clean -> Dirty -> Saving -> Saved -> Clean
  Loading -> LoadFailed
  Dirty -> Conflict
  Saving -> SaveFailed | Conflict | RecoveryRequired
  Dirty -> CloseConfirmation -> Dirty | Saving | Closed

InspectorState:
  Closed -> Opening(tab) -> Open(tab)
  Open(tab) -> Loading(tab) -> Ready(tab) | Empty(tab) | Failed(tab)
  Open(tabA) -> Opening(tabB)

HistoryState:
  Idle -> LoadingInitial -> Ready | Empty | Failed
  Ready -> LoadingMore -> Ready | Failed

DiffState:
  Idle -> Loading -> Ready | Accepted | TooLarge | Failed
  Accepted -> Running -> Ready | Cancelled | Expired | Failed

RestoreUiState:
  Idle -> Previewing -> PreviewReady -> Applying
  Applying -> Repairing -> Completed
  Previewing | Applying -> Conflict | BlockedMissingAsset | RecoveryRequired | Failed

AttachmentUiState:
  Idle -> Selecting -> Validating -> Staging -> Storing
  Storing -> PreparingRevision -> PrimaryCommitted -> Associating
  Associating -> Projecting -> Verifying -> Completed
  AnyPreCommit -> Cancelled | Failed
  AnyMutation -> Conflict | RecoveryRequired
```

- 각 state는 화면에 허용되는 action, disabled action, status copy, focus target을 함께 정의한다.
- usecase state와 presentation state의 mapping을 presenter test로 고정한다.
- `isLoading`, `isSaving`, `hasError`, `isRestoring` 조합으로 유효 상태를 추론하지 않는다.
- primary commit 이후 UI를 이전 상태로 되돌려 실패를 숨기지 않는다.

#### 5.3.9 화면별 세부 요구사항

##### Document header와 toolbar

- header에는 이전 context, 첫 줄 파생 제목, 저장 상태, save action, inspector toggle만 우선 표시한다.
- 제목이 비어 있으면 catalog의 `제목 없는 문서`를 표시하되 실제 문서 본문에 자동 삽입하지 않는다.
- 저장 상태는 `저장됨`, `저장 중`, `저장하지 않은 변경`, `저장 실패`, `충돌`, `복구 필요`로 구분한다.
- raw timestamp 대신 상대 시간과 접근 가능한 절대 시간 tooltip을 제공한다.
- 문서 파일명과 경로는 header, subtitle, tooltip, status bar에 표시하지 않는다.
- Markdown formatting action은 icon toolbar와 tooltip으로 제공한다. 기능 설명 문장이나 shortcut 안내 문구를 작업면에 상시 노출하지 않는다.

##### Editor와 preview

- source mode는 CodeMirror를 사용하고 preview mode는 동일 source snapshot의 render projection을 사용한다.
- split mode에서 editor와 preview scroll sync는 사용자가 끌 수 있는 명시적 preference로 처리하고 기본값은 bootstrap-config가 아닌 app-local UI preference로 저장한다.
- table, checklist, fenced code, callout, diagram, asset reference, wikilink의 source/preview round-trip을 검증한다.
- render error는 전체 preview를 빈 화면으로 만들지 않고 실패 block과 source line context action을 제공한다.
- editor content와 preview HTML을 Product/Field Debug Log에 기록하지 않는다.

##### 연결 panel

- outgoing link, backlink, local graph를 section으로 구분하고 count와 문서 제목을 표시한다.
- raw edge ID와 document ID를 표시하지 않는다.
- 문서 선택은 같은 Document route 계약을 사용하고 현재 Dirty 상태를 먼저 해결한다.
- 데이터가 없으면 `연결된 문서가 없습니다`와 문서 링크 삽입 action만 표시한다.

##### 첨부 파일 panel

- 각 항목은 사용자 label, file type, size, availability, 연결 상태, preview/open, unlink action을 표시한다.
- filesystem path, content hash, object key는 표시하지 않는다.
- preview 불가 형식은 OS 기본 앱 열기 action을 제공한다.
- missing object는 삭제된 것으로 단정하지 않고 `파일을 찾을 수 없음` 상태와 진단/복구 action을 표시한다.
- attach progress가 여러 파일인 경우 item별 상태와 전체 summary를 제공하되 동일 오류를 toast로 반복하지 않는다.

##### 이력 panel

- revision label은 `현재`, `버전 N`, 상대 시각, 변경 종류 summary로 구성한다.
- internal version ID, hash, commit 표현을 표시하지 않는다.
- 현재 revision은 선택 상태와 badge로 구분하고 복원 action을 비활성화한다.
- load-more 실패는 기존 목록을 유지하고 목록 끝에서 재시도하게 한다.
- attachment-only revision은 `첨부 파일 변경`으로 표시한다.

##### Diff workspace

- 상단에 비교 대상 두 label과 방향을 표시한다.
- 본문은 hunk navigation, 이전/새 줄 번호, 추가/삭제/context를 제공한다.
- 제목 변화와 첨부 변화는 본문 hunk와 별도 section에 표시한다.
- unchanged context는 접을 수 있고 keyboard로 펼칠 수 있어야 한다.
- 큰 diff는 virtualized hunk list를 사용하고 `Accepted/Running/Expired` 상태를 분명히 구분한다.
- line content를 aria-label에 중복 삽입하지 않고 semantic row/column label로 screen reader 탐색을 지원한다.

##### Empty, loading, error, recovery surface

- empty state는 원인과 다음 action 하나 또는 둘을 제공한다. 기능 설명이나 마케팅 문구를 넣지 않는다.
- 150ms 이내 완료되는 local query에는 loading spinner를 즉시 표시하지 않고 layout placeholder를 유지한다.
- 150ms를 넘으면 skeleton 또는 status를 표시하되 300ms 목표 위반을 정상 UX로 간주하지 않는다.
- error copy는 안정적인 사용자 category를 사용하고 raw error code는 diagnostic detail에도 기본 표시하지 않는다.
- recovery required는 일반 실패 toast가 아니라 지속되는 status region과 명시적 복구 action으로 표시한다.

#### 5.3.10 접근성, keyboard, focus 계약

- sidebar, topbar, main, inspector, dialog에 적합한 landmark와 heading hierarchy를 부여한다.
- 모든 icon action은 catalog 기반 accessible name을 갖고 tooltip과 이름이 모순되지 않게 한다.
- save 상태는 `aria-live="polite"`, 사용자 action이 필요한 오류는 `role="alert"` 또는 동등한 semantics로 알린다.
- modal/drawer는 focus trap, Escape 처리, 닫은 뒤 호출 control로 focus 복귀를 구현한다.
- inspector tab은 arrow key 이동과 selected semantics를 지원한다.
- diff hunk navigation은 다음/이전 hunk action을 제공하고 focus가 virtualized item 소멸로 사라지지 않게 한다.
- CodeMirror shortcut과 app shortcut의 충돌을 명시적 command routing test로 검증한다.
- `Cmd+S` 저장, `Cmd+K` 검색, `Escape` overlay 닫기를 지원하되 화면 본문에 shortcut 설명을 상시 표시하지 않는다.
- text와 interactive component는 WCAG AA contrast를 만족한다. selected/error 상태를 색상만으로 전달하지 않는다.
- 200% zoom과 macOS increased contrast에서 action이 잘리거나 겹치지 않아야 한다.

#### 5.3.11 문구와 사용자 식별 정보 정책

- visible text, aria-label, title, tooltip, empty/error copy는 `ko_kr_catalog` 또는 동등한 typed catalog key로만 공급한다.
- 핵심 용어를 `문서`, `연결`, `첨부 파일`, `이력`, `비교`, `복원`, `현재`, `저장됨`, `복구 필요`로 고정한다.
- `Source`, `History`, `Commit`, `Revision ID`, `Asset ID`, `Workspace ID` 같은 영어/내부 용어를 한국어 locale에 표시하지 않는다.
- opaque action token은 controller closure, in-memory view model 또는 transport input에만 둔다.
- raw ID/path/token을 text node, aria attribute, title, URL query/hash, clipboard payload, toast, native dialog message에 넣지 않는다.
- 테스트 selector는 의미 기반 `role`, accessible name, stable semantic test key를 사용한다. domain ID를 selector에 포함하지 않는다.

#### 5.3.12 UI 성능 예산

- route shell 전환과 tab 선택은 입력 후 100ms 안에 visible state를 바꾼다.
- current document, history first page, attachment metadata, link/backlink/local graph query는 표준 profile p95 300ms 이내 결과를 표시한다.
- CodeMirror 입력 처리 p95는 16ms frame budget을 반복적으로 넘지 않아야 한다.
- 100개 이상 history와 1,000개 이상 diff hunk는 virtualization을 사용한다.
- 동일 document generation 안의 history/attachment/link query는 중복 호출을 합치고, 문서 변경 시 명시적으로 invalidate한다.
- stale async response는 generation token 또는 abortable request로 폐기한다.
- loading indicator로 300ms 위반을 완료 처리하지 않는다. 측정 결과와 query plan을 release evidence에 기록한다.

#### 5.3.13 UI TDD와 시각 검증

UI 변경은 다음 순서로 검증한다.

1. presenter가 usecase result를 typed view state와 catalog key로 변환하는 실패 테스트를 작성한다.
2. controller의 route, generation, state transition, retry/cancel flow 실패 테스트를 작성한다.
3. component semantic render test로 heading, landmark, role, accessible name, disabled state, copy를 검증한다.
4. transport adapter를 test double로 교체한 integration test로 save/history/diff/restore/attachment flow를 검증한다.
5. in-app browser에서 `1440x900`, `1180x800`, `960x720`, `760x640` viewport screenshot을 생성한다.
6. screenshot과 DOM geometry 검사로 overlap, clipping, hidden action, unexpected page overflow, blank editor/preview/canvas를 검증한다.
7. packaged macOS WebView smoke에서 keyboard, file picker boundary, restart persistence를 검증한다.

필수 fixture는 다음을 포함한다.

- 제목 없음, 200자 제목, 한글과 영문 혼합 제목
- dirty/saving/saved/save-failed/conflict/recovery-required 문서
- 이력 없음, 1개, 50개, 200개 version
- 동일 문서, title-only, one-line insert/delete, attachment-only, large diff
- 첨부 없음, 1개, 100개, missing object, preview 불가 형식, 중복 content
- outgoing/backlink 없음과 다수 연결
- clean profile, migrated profile, recovery pending profile

#### 5.3.14 UI 작업 흐름과 main Phase 연결

| UI Workstream              | 선행 조건                         | 구현 범위                                                                       | Primary Phase | Exit gate                                                        |
| -------------------------- | ----------------------------- | --------------------------------------------------------------------------- | ------------- | ---------------------------------------------------------------- |
| `U0. Foundation`           | Phase 0 baseline              | shell geometry, semantic tokens, catalog 완전성, icon system, exposure scanner | 0             | 7개 route에서 위치·언어·control state가 같고 ID/path scan이 통과한다.           |
| `U1. Document workspace`   | U0, current document contract | header, toolbar, editor/preview, tabbed inspector, last-document fallback   | 0, 5          | 저장/재진입/Dirty navigation과 최소 viewport 검증이 통과한다.                   |
| `U2. History and diff`     | Phase 1~3                     | cursor history, compare mode, diff workspace, virtualization                | 5             | current-version/version-version/large diff와 keyboard flow가 통과한다. |
| `U3. Restore safety`       | Phase 4, U2                   | authoritative preview, confirmation, conflict/recovery UI                   | 5             | stale preview 무변경, recovery action, success readback UI가 통과한다.   |
| `U4. Document attachments` | Phase 2~4, U1                 | attachment inspector, attach/open/preview/unlink, history invalidation      | 6             | attachment-only version/diff/restore와 restart E2E가 통과한다.         |
| `U5. Release polish`       | U0~U4, Phase 7                | responsive/accessibility/visual regression/performance/package smoke        | 7, 8          | 네 viewport, 200% zoom, keyboard, packaged macOS, p95 gate가 통과한다. |

각 workstream은 component 수가 아니라 사용자 기능 2~3개 단위의 review slice로 나눈다. U0의 token/icon/catalog 정리는 기능 연결과 별도 commit으로 유지한다. U2~U4는 선행 domain/usecase exit gate가 통과하기 전 mockup 외 기능 구현을 시작하지 않는다.

#### 5.3.15 UI 범위 제외

- 서버 연결 상태, tenant/workspace 전환, 멤버, 댓글, 실시간 cursor, RBAC, SSO, SCIM UI를 만들지 않는다.
- 결제, 관리자 console, 운영 dashboard, SaaS onboarding을 만들지 않는다.
- iOS/Android/Web/Windows/Linux 전용 navigation과 responsive product layout을 release gate에 넣지 않는다.
- 사용자가 요청하지 않은 AI chat, 자동 요약, 외부 provider 설정 화면을 이 문서 중심 계획의 완료 조건으로 추가하지 않는다.
- raw filesystem browser를 문서 navigation 대체물로 사용하지 않는다.

## Phase 0. 기준선 고정과 경계 정리

- Goal: 현재 작업 트리와 이전 phase 증거를 분리하고 이후 기능 변경의 신뢰 가능한 기준선을 만든다.
- Scope:
  - 문서 메뉴 재진입 변경을 독립적으로 검증한다.
  - 현재 document/history/diff/restore/attachment port와 DTO 목록을 확정한다.
  - 내부 ID가 생성되고 전달되고 표시되는 위치를 표로 기록한다.
- Required Changes:
  - `desktop_document_menu_target` 변경을 route, home, navigator 테스트로 검증한다.
  - 현재 저장/복원/첨부 테스트 fixture가 공유할 수 있는 domain-neutral fixture만 정리한다.
  - 기존 phase 결과와 현재 source fingerprint를 구분하는 baseline evidence를 남긴다.
- Architecture Notes:
  - 동작 변경 없이 port 소비 위치와 composition root를 확인한다.
  - UI가 생성하는 restored version metadata를 제거할 후속 경계를 문서화하되 이 phase에서 의미를 바꾸지 않는다.
- TDD Requirements:
  - 기존 회귀 테스트를 먼저 실행한다.
  - 메뉴 재진입의 “마지막 문서 있음”, “없음”, “삭제됨”, “손상된 저장값” 케이스를 검증한다.
- Configuration Rules:
  - 새 설정을 추가하지 않는다.
  - 마지막 문서 식별은 app-local storage adapter를 통해 다루고 숨겨진 환경 조회를 추가하지 않는다.
- Logging Rules:
  - 메뉴 이동 정상 동작에는 Product Log를 추가하지 않는다.
  - 복구할 수 없는 마지막 문서 식별 오류는 안정적인 error code만 남긴다.
  - Field Debug Log는 이 Phase에서 기본적으로 추가하지 않는다. 진단이 필요하면 local owner가 명시적으로 시작한 만료형 diagnostic session에만 target 결정 결과를 기록한다.
  - Development Log는 test double 호출 확인에만 사용하고 production build에서 비활성화한다.
- State Management:
  - 문서 메뉴 target 결정은 `LastDocumentAvailable`, `NoLastDocument`, `LastDocumentUnavailable`의 명시적 결과로 표현한다.
- Validation:
  - Node route/render 테스트와 전체 desktop 관련 테스트를 실행한다.
  - 현재 문서 화면에 내부 ID와 파일 경로가 노출되지 않는지 DOM assertion으로 확인한다.
- Done Criteria:
  - 기준선 테스트가 모두 통과한다.
  - 현재 미커밋 변경을 이후 기능과 구분할 수 있다.
  - port/DTO/ID exposure inventory가 다음 phase 입력으로 사용 가능하다.
- Risks:
  - 오래된 static dist 증거를 현재 구현 증거로 오인할 수 있다. 새 fingerprint를 생성해 방지한다.

## Phase 1. 순서 기반 문서 diff 도메인 완성

- Goal: 삽입과 삭제를 정확히 처리하는 순수 diff service와 제품 DTO를 완성한다.
- Scope:
  - current-to-version 비교
  - version-to-version 비교
  - restore preview용 동일 diff engine
- Required Changes:
  - 기존 positional `line_diff`를 sequence diff로 교체한다.
  - 결정적 Myers sequence diff 계약을 사용한다. 검증된 library를 채택할 경우에도 domain-facing 계약과 테스트는 library 타입에 의존하지 않으며 dependency version을 고정한다.
  - hunk, context line, 이전/새 줄 번호, added/removed count를 반환한다.
  - 첫 줄 제목 변경을 body diff와 함께 summary로 반환한다.
  - line ending과 마지막 newline 처리 규칙을 명시한다.
  - sync limit 초과 시 `TooLarge`와 background operation token을 반환하는 query contract를 정의한다.
  - background diff는 취소 가능한 process-local job으로 실행하고 `GetDiffOperationStatus` query로 polling한다. 앱 재시작 뒤 기존 query job은 `Expired`로 반환하고 사용자가 다시 요청하게 한다.
- Architecture Notes:
  - diff 계산은 외부 I/O가 없는 domain service 또는 usecase 내부 순수 service로 둔다.
  - version load는 usecase가 port로 수행하고 diff service에는 문자열 snapshot만 전달한다.
  - compare와 restore preview가 같은 diff service를 사용한다.
- TDD Requirements:
  - 한 줄 삽입 후 후속 줄이 context로 유지되는 실패 테스트를 먼저 작성한다.
  - 한 줄 삭제, 연속 변경, 문서 시작/끝 변경, 빈 문서, 동일 문서, CRLF/LF, 한글, 긴 단일 줄을 테스트한다.
  - current-version과 version-version이 같은 입력에서 같은 hunk를 반환하는 계약 테스트를 작성한다.
  - 무작위 line sequence에 대해 patch 적용 결과가 target과 같은 property test를 작성한다.
- Configuration Rules:
  - context line 수, sync 계산 최대 byte/line, 최대 반환 hunk 수를 `DiffPolicy`로 주입한다.
  - 환경 변수로 동적 변경하지 않는다.
- Logging Rules:
  - Product Log에는 diff 본문을 기록하지 않는다.
  - slow diff 발생 시 byte count, line count, duration bucket, truncated 여부만 기록한다.
  - Field Debug는 local owner가 시작한 만료형 diagnostic session에서 line-count bucket, algorithm result와 background job state만 기록한다.
  - Development Log에만 알고리즘 통계치를 기록하고 production 기본에서 비활성화한다.
- State Management:
  - 순수 계산 자체는 외부 side effect와 재시도가 없으므로 상태머신을 만들지 않고 `Complete`, `TooLarge`, `InvalidInput` 결과로 표현한다.
  - background query는 `Accepted -> Running -> Completed`와 `Cancelled/Expired/Failed` 상태를 명시한다.
  - `TooLarge`를 빈 diff로 처리하지 않는다.
- Validation:
  - compare/preview 기존 테스트를 새 hunk 계약으로 갱신한다.
  - standard profile에서 p95 계산 시간을 측정한다.
- Done Criteria:
  - 한 줄 삽입이 이후 모든 줄을 변경으로 표시하지 않는다.
  - compare와 preview가 같은 diff 결과를 사용한다.
  - line content가 어떤 운영 로그에도 포함되지 않는다.
- Risks:
  - worst-case diff가 CPU와 메모리를 과도하게 사용할 수 있다. sync 한계와 `TooLarge` fallback을 강제한다.

## Phase 2. 첨부 관계를 포함하는 문서 버전 모델과 migration

- Goal: 새 문서 버전이 본문뿐 아니라 해당 시점의 첨부 관계를 재현할 수 있게 한다.
- Scope:
  - version snapshot schema 확장
  - legacy snapshot 호환
  - attachment-only 변경의 문서 이력 기록
- Required Changes:
  - `AttachmentSnapshotState::Known`과 `LegacyUnknown`을 domain 값으로 추가한다.
  - local version store에 additive metadata 또는 sidecar를 추가한다.
  - 기존 body-only snapshot을 읽으면 `LegacyUnknown`으로 mapping한다.
  - history entry에 immutable monotonic `revision_number`를 추가하고 legacy history를 oldest-to-newest 순서로 migration한다.
  - create/update/attach/link/unlink/restore가 공통 `DocumentRevisionCommitPort`를 사용하도록 commit 계약을 정의한다.
  - 공통 `DocumentOperationJournalPort`를 정의하고 mutation kind별 idempotency record를 저장한다.
  - create/update command 입력에서 version ID와 snapshot reference를 제거하고 usecase가 주입된 ID generator, snapshot reference generator, clock으로 생성한다.
  - update/attach/link/unlink는 `operation_id`와 `expected_current_version`을 요구하고 create는 `operation_id`와 expected-current 없음 조건을 요구한다.
  - 파일 첨부, 기존 asset 연결, 연결 해제 시 `DocumentRevisionCommitPort`로 expected-current를 검증하고 새 문서 revision을 commit한다.
  - 새 version에는 정렬된 asset reference와 표시 label을 저장한다.
  - asset bytes는 기존 content-addressed store 한 곳에만 둔다.
  - backup/export와 restore fixture에 새 attachment snapshot metadata를 포함한다.
- Architecture Notes:
  - version store port는 infrastructure schema가 아니라 내부 snapshot DTO를 반환한다.
  - attachment association catalog와 version snapshot mapper를 분리한다.
  - link/unlink usecase가 concrete filesystem을 호출하지 않는다.
- TDD Requirements:
  - 새 snapshot round-trip 테스트를 먼저 작성한다.
  - legacy body-only snapshot이 `LegacyUnknown`으로 읽히는 테스트를 작성한다.
  - legacy restore가 현재 attachment를 제거하지 않는 테스트를 작성한다.
  - attach/unlink가 각각 한 개의 새 문서 version만 만드는 idempotency 테스트를 작성한다.
  - create/update 동일 operation 재시도가 revision을 중복 생성하지 않는 테스트를 작성한다.
  - create/update 입력에 version ID와 snapshot reference를 전달할 수 없는 compile/contract test를 작성한다.
  - 같은 asset을 여러 문서가 공유할 때 한 문서 unlink가 object를 삭제하지 않는 테스트를 유지한다.
  - migration 재실행이 동일 결과를 내는 테스트를 작성한다.
- Configuration Rules:
  - migration은 최초 app bootstrap의 local store 초기화에서 자동 실행한다.
  - 수동 설정 파일 편집이나 migration command 실행을 요구하지 않는다.
- Logging Rules:
  - Product Log에는 migration version, 성공/실패, 영향 record count만 기록한다.
  - 파일명과 경로, 문서 제목을 기록하지 않는다.
  - Field Debug는 명시적 활성화 시 association count와 missing object count만 기록한다.
  - Development Log에는 legacy fixture mapper 결과와 migration step을 기록할 수 있으나 production 기본 경로에서는 비활성화한다.
- State Management:
  - attachment mutation은 Section 9.2의 `Requested -> Selecting/Resolving -> Validating -> Staging/Storing -> PreparingRevision -> PrimaryCommitted -> Associating -> Projecting -> Verifying -> Completed` 전이를 사용한다.
  - schema migration은 Section 11.1의 migration 상태머신을 사용한다.
  - 실패 상태는 `Cancelled`, `Conflict`, `RecoveryRequired`, `Failed`를 구분한다.
- Validation:
  - 기존 workspace fixture와 새 workspace fixture 모두 app bootstrap에 성공해야 한다.
  - clean install, legacy migration, 재시작, backup/restore를 검증한다.
- Done Criteria:
  - 새 attachment 관계 변경이 문서 이력에 나타난다.
  - legacy snapshot 복원으로 현재 첨부가 사라지지 않는다.
  - asset object가 version마다 복제되지 않는다.
  - create/update/attach/link/unlink가 공통 commit/journal 계약을 사용하고 동일 operation 재시도에서 revision을 중복 생성하지 않는다.
  - presentation command에는 version ID와 snapshot reference 생성 책임이 없다.
  - 사용자 version label의 revision number가 pagination과 재시작 뒤에도 안정적이다.
- Risks:
  - 빈 attachment 목록과 legacy unknown을 혼동하면 데이터 손실이 발생한다. 타입 수준에서 구분하고 serializer 계약 테스트로 막는다.

## Phase 3. Attachment-aware diff와 이력 query 계약

- Goal: 본문 변경과 첨부 관계 변경을 하나의 문서 diff 결과로 제공하고 이력 pagination을 모든 경계에 연결한다.
- Scope:
  - attachment association delta
  - diff command/transport
  - cursor history pagination
- Required Changes:
  - `CompareDocumentVersions`가 title, body hunk, attachment delta를 반환하게 확장한다.
  - `LegacyUnknown`이 한쪽에 포함되면 attachment diff를 추정하지 않고 unknown 상태로 반환한다.
  - asset metadata resolver port로 user-facing label과 availability를 batch 조회한다.
  - current desktop command adapter에 current-version, version-version compare 입력을 추가한다.
  - history request/response에 opaque cursor와 has-more 정보를 연결한다.
  - adapter가 내부 version ID를 사용자 label과 opaque action token으로 mapping한다.
  - sync limit 초과 compare는 `Accepted`를 반환하고 status query가 `Running/Completed/Cancelled/Expired/Failed`를 반환하게 연결한다.
- Architecture Notes:
  - asset metadata batch 조회는 usecase port로 요청한다.
  - presentation layer는 domain version ID를 해석하지 않는다.
  - cursor는 UI가 저장하되 내부 구조를 파싱하지 않는 opaque 값이다.
- TDD Requirements:
  - attachment added/removed/unchanged, missing object, legacy unknown 조합 테스트를 작성한다.
  - desktop command serialization/mapper 계약 테스트를 작성한다.
  - cursor 첫 페이지, 중간 페이지, 마지막 페이지, invalid cursor, 중복 요청 테스트를 작성한다.
  - stale async response가 현재 선택 문서를 덮어쓰지 않는 generation 테스트를 작성한다.
- Configuration Rules:
  - page size 기본값과 최대값은 `HistoryPagePolicy`로 bootstrap에서 주입한다.
  - UI request가 최대값을 넘으면 안정적인 validation error를 반환한다.
- Logging Rules:
  - normal page query와 diff 성공을 Product Log에 반복 기록하지 않는다.
  - slow query에는 document/version raw ID 대신 masked scope, item count, duration을 기록한다.
  - invalid cursor는 원문을 기록하지 않는다.
  - Field Debug는 local owner가 시작한 만료형 diagnostic session에서 cursor page count, cache hit, background job state만 기록한다.
  - Development Log는 serializer와 stale-response test 결과에 한정하고 production 기본에서 비활성화한다.
- State Management:
  - history UI 상태를 `Idle, LoadingInitial, Ready, LoadingMore, Empty, Failed`로 표현한다.
  - diff UI 상태를 `Idle, Loading, Ready, TooLarge, Failed`로 표현한다.
- Validation:
  - usecase, adapter, current desktop command transport, presenter를 계층별로 테스트한다.
  - 100개 이상 version fixture에서 중복/누락 없이 pagination되는지 확인한다.
- Done Criteria:
  - UI가 사용할 수 있는 typed diff와 cursor contract가 완성된다.
  - attachment 변경을 본문 변경과 구분해 표시할 수 있다.
  - 모든 내부 ID는 adapter 바깥에서 opaque token으로만 취급된다.
- Risks:
  - per-asset metadata N+1 조회가 300ms 목표를 깨뜨릴 수 있다. batch port와 bounded result를 강제한다.

## Phase 4. 복원 유스케이스 원자성, 충돌 감지, 복구 journal

- Goal: 복원을 중복 버전 생성, stale overwrite, 부분 성공 없이 안전하게 실행한다.
- Scope:
  - authoritative preview/current guard
  - idempotent restore operation
  - durable recovery
- Required Changes:
  - `RestoreDocumentVersionInput`에 `operation_id`와 `expected_current_version`을 추가한다.
  - stale guard를 desktop runtime이 아니라 core usecase 규칙으로 이동한다.
  - preview가 authoritative current를 직접 읽고 apply에 사용할 expected token을 반환한다.
  - UI가 생성하던 restored version ID와 snapshot reference 생성을 제거한다.
  - ID generator, clock, snapshot reference generator port를 usecase에 주입한다.
  - `DocumentRevisionCommitPort`가 prepared snapshot 저장, expected-current pointer CAS, history publication을 단계별로 수행하게 한다.
  - current pointer CAS를 primary commit 선형화 지점으로 고정하고 current document record와 attachment association catalog는 revision-tagged projection으로 갱신한다.
  - 공통 `DocumentOperationJournalPort`에 restore-specific step과 결과를 저장한다.
  - 동일 operation ID 재시도 시 기존 result 또는 미완료 step을 반환한다.
  - startup recovery가 `PrimaryCommitted` 이후 projection/readback을 재개한다.
  - known attachment snapshot에 missing asset가 있으면 preview를 `BlockedMissingAsset`으로 반환하고 apply가 어떤 write도 수행하지 않게 한다. asset이 복구된 뒤 새 preview를 생성해야 한다.
- Architecture Notes:
  - 상태 전이 결정은 domain/usecase에 둔다.
  - 파일/DB commit과 journal 저장은 infrastructure port 뒤에 둔다.
  - projection side effect는 primary commit 이후 실행한다.
  - adapter는 error code를 번역할 뿐 conflict 규칙을 다시 구현하지 않는다.
- TDD Requirements:
  - preview 후 다른 저장이 발생한 stale restore 실패 테스트를 먼저 작성한다.
  - 같은 operation ID를 두 번 실행해 version이 하나만 생성되는 테스트를 작성한다.
  - prepared snapshot 저장 전/후, pointer CAS 전/후, history publication, attachment projection, 파생 projection, readback 중 failure injection 테스트를 작성한다.
  - 재시작 후 journal recovery 테스트를 작성한다.
  - legacy attachment snapshot은 current associations를 보존하는 테스트를 작성한다.
  - known snapshot은 association 집합을 정확히 복원하는 테스트를 작성한다.
  - missing object가 broken reference를 만들지 않는 테스트를 작성한다.
- Configuration Rules:
  - recovery retry limit과 backoff policy는 불변 `RestoreRecoveryPolicy`로 주입한다.
  - 실행 중 retry policy를 환경 변수로 바꾸지 않는다.
- Logging Rules:
  - Product Log: `document.restore.requested`, `conflict`, `primary_committed`, `completed`, `recovery_required`, `failed`를 최소 필드로 기록한다.
  - Field Debug: 명시적 scope와 만료 조건에서 state/step, retry count, projection 이름만 기록한다.
  - Development Log: fake port 호출과 failure injection step만 기록한다.
  - 본문, diff line, 첨부 파일명/경로를 기록하지 않는다.
- State Management:
  - Section 9.1의 `Idle -> Previewing -> PreviewReady -> Applying -> LoadingAuthoritativeCurrent -> LoadingTarget -> Validating -> PreparingCommit -> Prepared -> PrimaryCommitted -> Projecting -> Verifying -> Completed` 전이를 사용한다.
  - 종료/실패 상태를 `BlockedMissingAsset, Cancelled, Conflict, RecoveryRequired, Failed`로 정의한다.
  - `PrimaryCommitted` 이후 실패는 일반 `Failed`가 아니라 `RecoveryRequired`로 전이한다.
  - 허용되지 않은 전이는 안정적인 error code를 반환한다.
- Validation:
  - 상태 전이 table test와 failure injection integration test를 실행한다.
  - restore 후 current, latest version, attachment association, search/link/graph projection을 readback한다.
  - 재시작 후 미완료 operation이 자동 수렴하는지 검증한다.
- Done Criteria:
  - stale preview로 복원할 수 없다.
  - 동일 operation 재시도로 새 version이 중복 생성되지 않는다.
  - primary commit 이후 실패가 사용자에게 성공 또는 단순 실패로 오인되지 않는다.
  - startup recovery 후 모든 projection이 authoritative version으로 수렴한다.
- Risks:
  - 기존 current record와 pointer가 이미 어긋난 workspace가 있을 수 있다. pointer-selected snapshot을 기준으로 migration 진단을 수행하고 current record를 revision-tagged projection으로 재생성한다.

## Phase 5. 이력, diff, 복원 사용자 인터페이스 완성

- Goal: 사용자가 내부 저장 구조를 몰라도 버전 비교와 복원을 이해하고 실행할 수 있게 한다.
- Scope:
  - history pagination UI
  - current-version 및 version-version diff viewer
  - restore preview/apply/recovery UI
- Required Changes:
  - 이력 panel은 첫 50개 revision을 표시하고 목록 끝의 `이전 이력 더 보기` action으로 다음 cursor page를 요청한다.
  - 누적 이력이 100개를 넘으면 list virtualization을 적용하고 현재 focus와 선택 revision을 유지한다.
  - 이력, 연결, 첨부, 정보는 Section 5.3의 tabbed `DocumentInspector`에서 한 panel씩 표시한다.
  - 현재 버전과 과거 버전 비교를 기본 action으로 제공한다.
  - 두 과거 버전 선택을 명시적인 compare mode로 제공한다.
  - diff viewer는 inspector 폭에 넣지 않고 중앙 `DiffWorkspace`로 전환해 hunk, 줄 번호, 추가/삭제/context, 제목 변경, 첨부 추가/제거를 표시한다.
  - restore preview는 변경 줄 수만 표시하지 않고 실제 변경과 첨부 결과를 표시한다.
  - restore confirmation에는 대상 사용자 label과 현재 변경 요약만 표시한다.
  - conflict, legacy attachment unknown, missing attachment, recovery required를 서로 다른 사용자 메시지와 action으로 표현한다.
  - 큰 diff는 UI를 멈추지 않고 진행/축약/재시도 상태를 표시한다.
  - 모든 visible/aria/tooltip/error 문구는 typed 한국어 catalog에서 공급한다.
  - 이력과 비교 action에는 공통 icon set과 tooltip을 사용하고 텍스트 기호를 제거한다.
- Architecture Notes:
  - presentation component는 compare/restore usecase 결과를 렌더링하고 diff를 다시 계산하지 않는다.
  - user label presenter를 재사용해 화면마다 다른 버전 이름을 만들지 않는다.
  - internal token은 action callback에만 전달하고 text/aria-label/title/URL/clipboard에 넣지 않는다.
- TDD Requirements:
  - history initial/load-more/empty/error render test를 작성한다.
  - 삽입/삭제/context hunk render와 keyboard navigation 테스트를 작성한다.
  - title-only, attachment-only, body+attachment diff render 테스트를 작성한다.
  - preview -> conflict -> refresh -> preview -> restore 성공 흐름을 controller test로 작성한다.
  - recovery required 상태에서 중복 apply가 아닌 “복구 계속” action을 노출하는 테스트를 작성한다.
  - internal ID/path/Git terminology 비노출 DOM assertion을 작성한다.
- Configuration Rules:
  - 사용자 설정 없이 기본 page size, context size, diff 표시 정책이 동작해야 한다.
  - UI local preference는 명시적 settings adapter로만 저장한다.
- Logging Rules:
  - UI click을 Product Log로 남발하지 않는다.
  - 사용자 영향이 있는 compare/restore failure와 recovery action만 안정적 event로 기록한다.
  - accessibility/debug 정보에 본문을 로깅하지 않는다.
  - Field Debug는 local owner가 시작한 만료형 diagnostic session에서 UI state와 stable error category만 기록한다.
  - Development Log는 presenter fixture와 stale-response generation 확인에만 사용하고 production 기본에서 비활성화한다.
- State Management:
  - diff와 restore를 boolean 조합으로 관리하지 않는다.
  - history UI는 `Idle, LoadingInitial, Ready, LoadingMore, Empty, Failed`를 사용한다.
  - diff UI는 `Idle, Loading, Accepted, Running, Ready, TooLarge, Cancelled, Expired, Failed`를 사용한다.
  - restore UI는 usecase 상태와 대응하는 `Idle, Previewing, PreviewReady, Applying, Repairing, Completed, BlockedMissingAsset, Cancelled, Conflict, RecoveryRequired, Failed`를 사용한다.
  - 문서 선택이 바뀌면 이전 async response를 generation token으로 폐기한다.
- Validation:
  - component test, controller test, current desktop command-adapter integration test를 실행한다.
  - in-app browser와 패키지 WebView에서 `1440x900`, `1180x800`, `960x720`, `760x640` viewport의 overflow, clipping, toolbar visibility를 확인한다.
  - keyboard only로 이력 열기, version 선택, diff 이동, 복원 취소가 가능해야 한다.
  - 200개 version fixture와 1,000개 hunk fixture에서 focus 유지와 virtualization을 확인한다.
- Done Criteria:
  - 사용자가 현재와 과거, 과거와 과거를 비교할 수 있다.
  - 복원 전 실제 변경 내용을 볼 수 있다.
  - 내부 ID와 경로가 모든 사용자-facing surface에서 보이지 않는다.
  - 오류마다 사용자가 취할 다음 행동이 명확하다.
- Risks:
  - 큰 diff DOM이 렌더링을 막을 수 있다. hunk virtualization과 접힌 context를 적용한다.

## Phase 6. 문서 화면의 첨부 파일 UX 연결

- Goal: 문서를 떠나지 않고 첨부 파일의 전체 lifecycle을 사용할 수 있게 한다.
- Scope:
  - 문서별 첨부 panel
  - attach/open/preview/unlink
  - attachment-only history refresh
- Required Changes:
  - authoring/reader surface의 `DocumentInspector`에 `첨부 파일` tab을 추가한다.
  - 파일 선택 후 validation, staging, 저장, association, version append, projection 상태를 표시한다.
  - 첨부 목록에 사용자 label, type, size, availability, 연결 상태를 표시한다.
  - OS 기본 앱 열기와 지원 형식 preview를 명확히 구분한다.
  - unlink 전 영향 범위를 설명하고 확인을 받는다.
  - unlink는 association만 제거하고 asset object를 삭제하지 않는다.
  - attach/link/unlink command에 `operation_id`와 `expected_current_version`을 포함한다.
  - 완료 후 문서 이력과 diff를 invalidate/refetch해 attachment-only version을 즉시 반영한다.
  - 같은 asset이 여러 문서에 연결된 경우 공유 상태를 사용자에게 안전하게 설명한다.
- Architecture Notes:
  - 기존 asset controller/transport를 재사용하고 문서 component에 파일시스템 호출을 추가하지 않는다.
  - file picker 결과는 platform adapter가 safe file input DTO로 변환한다.
  - document UI는 content-addressed 경로나 asset object key를 알지 않는다.
- TDD Requirements:
  - picker cancel, invalid type/size, duplicate content, storage failure, association failure, versioning failure, projection failure 테스트를 작성한다.
  - attach 성공 후 history에 새 version이 나타나는 UI integration test를 작성한다.
  - unlink 후 object가 남고 다른 문서 association이 유지되는 테스트를 작성한다.
  - attachment-only diff와 restore round-trip E2E를 작성한다.
  - preview 불가 형식의 fallback open action을 테스트한다.
- Configuration Rules:
  - 기본 저장 경로는 platform path adapter가 자동 결정한다.
  - 최대 파일 크기와 허용 정책은 `AttachmentPolicy`로 주입한다.
  - 사용자가 외부 config 파일을 편집하지 않아도 된다.
- Logging Rules:
  - Product Log에는 operation type, masked IDs, byte-size bucket, result/error code만 기록한다.
  - 파일명, 원문 경로, 파일 내용은 기록하지 않는다.
  - Field Debug는 만료 조건이 있는 경우에만 storage stage와 retry count를 기록한다.
  - Development Log는 picker/test double과 operation transition 확인에만 사용하고 production 기본에서 비활성화한다.
- State Management:
  - `Idle, Selecting, Validating, Staging, Storing, PreparingRevision, PrimaryCommitted, Associating, Projecting, Verifying, Completed, Cancelled, Conflict, RecoveryRequired, Failed`를 사용한다.
  - upload/import boolean 여러 개로 흐름을 표현하지 않는다.
- Validation:
  - document 화면에서 파일 attach/open/preview/unlink를 수행한다.
  - 앱 재시작 후 association과 history가 유지되는지 확인한다.
  - 같은 파일을 여러 문서에 연결한 뒤 한 문서에서 unlink해도 다른 문서가 정상인지 확인한다.
- Done Criteria:
  - 문서 화면에서 첨부 workflow가 끝까지 동작한다.
  - attachment-only 변경이 이력/diff/restore에 연결된다.
  - 실패 시 중간 object나 association을 성공으로 노출하지 않는다.
- Risks:
  - 중간 단계 실패가 orphan object를 남길 수 있다. operation journal과 orphan reconciliation을 사용한다.

## Phase 7. Projection 일관성, 복구 UX, 데이터 유지보수

- Goal: 저장과 복원 후 제목, 링크, 검색, 그래프, 첨부 목록이 같은 authoritative version으로 수렴하게 한다.
- Scope:
  - projection rebuild
  - startup reconciliation
  - orphan/missing asset 진단
- Required Changes:
  - body/title/link/backlink/search/graph/attachment projection의 expected revision을 기록한다.
  - stale projection update가 최신 revision을 덮어쓰지 않게 revision guard를 추가한다.
  - startup에서 incomplete restore/import operation과 projection lag을 검사한다.
  - repair usecase가 authoritative current snapshot에서 projection을 재생성한다.
  - unreferenced asset와 missing referenced asset을 구분하는 진단 결과를 제공한다.
  - 실제 asset 삭제는 명시적 사용자 action과 reference count zero 검증을 거친 별도 usecase로만 허용한다.
- Architecture Notes:
  - repair 규칙은 usecase에, index/filesystem 작업은 adapter에 둔다.
  - UI는 “복구 필요” 상태와 action만 표시하고 index 구현을 알지 않는다.
- TDD Requirements:
  - projection별 stale update rejection 테스트를 작성한다.
  - restore primary commit 후 각 projection failure와 startup repair 테스트를 작성한다.
  - title 변경 후 home/search/link/graph/history가 같은 제목을 표시하는 contract test를 작성한다.
  - referenced missing asset과 unreferenced existing asset 진단 테스트를 작성한다.
- Configuration Rules:
  - startup repair 범위와 batch size는 불변 policy로 주입한다.
  - 사용자 문서 조회를 무기한 차단하지 않도록 bounded batch로 실행한다.
- Logging Rules:
  - Product Log에 repair 시작/완료/실패, 대상 count, duration만 기록한다.
  - Field Debug에 projection 이름과 revision mismatch count를 제한적으로 기록한다.
  - 원문 title/body/path는 기록하지 않는다.
  - Development Log는 손상 fixture와 repair step 검증에만 사용하고 production 기본에서 비활성화한다.
- State Management:
  - `ScanRequested -> Scanning -> Repairing -> Verifying -> Healthy`를 사용한다.
  - 실패 상태는 `PartiallyHealthy, RecoveryRequired, Failed`로 구분한다.
- Validation:
  - 인위적으로 index와 association projection을 손상시킨 fixture로 repair를 검증한다.
  - 재시작 후 사용자 문서와 이력이 접근 가능한지 확인한다.
- Done Criteria:
  - 모든 projection이 authoritative revision을 확인할 수 있다.
  - projection failure가 조용히 성공으로 처리되지 않는다.
  - 사용자는 raw 진단 ID 없이 복구 상태와 결과를 이해할 수 있다.
- Risks:
  - startup 전체 스캔이 시작 시간을 악화시킬 수 있다. journal 우선 복구와 bounded incremental scan을 사용한다.

## Phase 8. 성능, 보안, 패키지 릴리스 게이트

- Goal: 문서 기능 전체가 성능, 데이터 안전성, 사용자 경험 기준을 충족한다는 최신 증거를 만든다.
- Scope:
  - p95 benchmark
  - packaged macOS E2E
  - clean install/migration/restart/backup 검증
- Required Changes:
  - diff와 restore preview를 performance target registry에 추가한다.
  - standard/large document dataset과 version/attachment 규모를 고정한다.
  - large diff는 300ms 이내 `Accepted`를 반환하고 process-local background job과 status polling으로 완료하는 계약을 검증한다.
  - packaged app smoke에 문서 작성, 제목 변경, 첨부, history, diff, restore, restart를 포함한다.
  - sensitive log scanner와 internal identifier UI scanner를 release gate에 포함한다.
  - 현재 source fingerprint와 test evidence를 생성한다.
- Architecture Notes:
  - benchmark harness는 public usecase/adapter 경계를 사용한다.
  - production code에 benchmark 전용 분기를 넣지 않는다.
- TDD Requirements:
  - 성능 threshold test는 데이터 크기, warm/cold 조건, sample 수를 명시한다.
  - clean profile과 migrated profile을 별도 fixture로 검증한다.
  - restore 중 crash를 모사하고 재시작 recovery를 검증한다.
- Configuration Rules:
  - release test가 환경 변수 순서나 개인 경로에 의존하지 않는다.
  - 테스트 config 객체를 composition root에 명시적으로 주입한다.
- Logging Rules:
  - Product Log scanner가 operation terminal event와 slow-query event에 원문 또는 raw ID가 없는지 검사한다.
  - production bundle에 Development Log가 기본 활성화되지 않았는지 검사한다.
  - log fixture에서 문서 본문, title, file path, token이 검출되면 실패한다.
  - Field Debug Log가 기본 비활성화되고 scope와 expiry 없는 활성화 요청이 거부되는지 검사한다.
- State Management:
  - package smoke는 각 operation terminal state를 기다리고 timeout을 실패로 처리한다.
  - spinner 존재만으로 성공 처리하지 않는다.
- Validation:
  - standard profile의 current/history/diff/restore preview/attachment metadata/search/link/graph 조회 p95가 300ms 이내인지 측정한다.
  - large diff 요청 수락 또는 제한 결과가 300ms 이내 반환되고 UI가 응답성을 유지하는지 확인한다.
  - macOS clean install 후 한 번의 실행으로 workspace가 자동 생성되는지 확인한다.
  - 앱 재시작 후 마지막 문서, 현재 내용, 이력, 첨부, 복원 결과를 검증한다.
  - backup/export 후 새 profile import에서 같은 현재/이력/첨부 관계를 확인한다.
- Done Criteria:
  - 최신 source fingerprint 기준 모든 release gate가 통과한다.
  - 패키징된 앱에서 핵심 문서 흐름을 사용자 관점으로 검증한다.
  - 미검증 항목을 완료로 표시하지 않는다.
- Risks:
  - 개발 서버와 packaged WebView의 차이가 문제를 숨길 수 있다. 두 환경을 구분해 검증하되 packaged 결과를 최종 gate로 사용한다.

## 6. TDD Strategy

### 6.1 테스트 피라미드

#### Domain unit tests

- sequence diff 정확성
- attachment snapshot `Known/LegacyUnknown` 규칙
- restore state transition과 guard
- title derivation
- attachment reconciliation 결정

외부 DB, filesystem, platform command framework, UI framework 없이 실행해야 한다.

#### Usecase tests

- fake version store, fake current repository, fake asset catalog, fake object store, fake operation journal, fake projection, fake clock, fake ID generator를 주입한다.
- 정상, conflict, not found, invalid input, partial failure, retry, recovery를 검증한다.
- 입력 DTO와 출력 DTO를 명시적으로 assertion한다.

#### Adapter contract tests

- local version snapshot serialization과 migration
- opaque cursor
- current desktop command mapping
- asset metadata batch resolver
- operation journal persistence
- platform file picker/open adapter

#### UI/controller tests

- route와 마지막 문서 복귀
- history pagination
- diff selection/render
- restore confirmation/conflict/recovery
- document inline attachment
- stale response 폐기
- internal identifier 비노출

#### Packaged E2E tests

1. clean profile에서 앱을 실행한다.
2. 문서를 생성하고 첫 줄로 제목을 정한다.
3. 본문을 저장하고 재시작 후 다시 연다.
4. 파일을 첨부한다.
5. 본문과 제목을 다시 변경한다.
6. history를 여러 페이지 조회한다.
7. current-version과 version-version diff를 확인한다.
8. 과거 버전 복원 미리보기를 확인한다.
9. 복원하고 재시작한다.
10. 본문, 제목, 첨부 관계, 검색, 링크, 그래프를 확인한다.

### 6.2 필수 failure injection 지점

- prepared version snapshot 저장 전/후
- current pointer compare-and-set 전/후
- history publication 전/후
- current document projection 전/후
- attachment association projection 전/후
- operation journal write 실패
- search projection 실패
- link/backlink projection 실패
- graph projection 실패
- UI 응답 전달 직전 process 종료

각 실패는 다음을 검증한다.

- 사용자가 잘못된 성공을 보지 않는다.
- 동일 operation 재시도로 중복 version이 생기지 않는다.
- 재시작 recovery가 가능한 상태가 durable하게 남는다.
- Product Log에 안정적인 error code가 남는다.
- 원문 데이터는 로그에 남지 않는다.

## 7. Configuration and Runtime Environment Policy

### 7.1 허용

- composition root에서 앱 시작 시 환경과 platform path를 한 번 읽는다.
- 읽은 값은 즉시 검증해 불변 `ApplicationConfig`와 policy 객체로 변환한다.
- repository, usecase, controller 생성자에 명시적으로 전달한다.
- local version store, asset store, search index, operation journal은 최초 실행 시 자동 생성한다.
- migration은 동일 bootstrap 절차에서 자동 실행한다.

### 7.2 거부

- usecase 또는 domain에서 환경 변수를 다시 읽는 코드
- restore 중간에 config 값을 바꾸는 코드
- global singleton config/logger/repository
- 사용자가 config 파일을 편집해야만 attachment/diff/history를 사용할 수 있는 구조
- 별도 DB, 검색 서버, Git CLI, Node.js가 필요한 로컬 기본 실행
- 테스트가 process environment 변경 순서에 의존하는 구조

### 7.3 정책 객체

```text
DiffPolicy
  context_lines
  sync_max_bytes
  sync_max_lines
  max_hunks

HistoryPagePolicy
  default_page_size
  max_page_size

RestoreRecoveryPolicy
  retry_limit
  retry_backoff
  startup_batch_size

AttachmentPolicy
  max_file_size
  supported_preview_types
  staging_retention
```

모든 정책은 시작 시 한 번 구성하고 실행 중 불변으로 사용한다.

## 8. Logging Strategy

### 8.1 Product Log

목적:

- 사용자에게 영향을 준 핵심 상태 변화와 복구가 필요한 장애를 최소 정보로 추적한다.

사용 위치:

- command usecase의 terminal 결과
- primary commit과 `RecoveryRequired` 전이
- migration/repair 시작 및 terminal 결과
- p95 목표를 넘긴 query

허용 이벤트:

- `document.save.completed/failed`
- `document.restore.conflict`
- `document.restore.primary_committed`
- `document.restore.completed`
- `document.restore.recovery_required`
- `document.attachment.completed/failed`
- `document.projection.repair.completed/failed`
- `document.query.slow`

허용 필드:

- correlation/operation ID
- masked document/asset ID
- usecase name
- stable error code
- state transition
- count와 duration bucket

금지 필드:

- 문서 본문과 제목 원문
- diff line
- 파일명, 로컬 경로, 파일 내용
- snapshot reference
- secret/token/session

예시:

```text
INFO document.restore.completed operation_id=masked:... document_id=masked:... revision=12 duration_bucket=100_299ms
WARN document.attachment.recovery_required operation_id=masked:... step=association_projection retryable=true
WARN document.query.slow query=version_diff duration_bucket=300_999ms input_size_bucket=256k_1m
```

리뷰 기준:

- 사용자 영향이나 복구 판단에 필요하지 않은 정상 UI action 로그는 제거한다.
- 자유 텍스트 메시지만 있고 stable event name/error category가 없으면 거부한다.
- 같은 상태 전이를 usecase와 adapter가 중복 기록하면 usecase 경계의 한 이벤트만 유지한다.
- 원문 문서, 제목, 파일명, 경로 또는 내부 객체 dump가 포함되면 거부한다.

### 8.2 Field Debug Log

- 목적: 재현이 어려운 로컬 저장, projection, diff 성능 문제를 제한된 시간 동안 진단한다.
- 사용 위치: operation journal step, projection revision mismatch, cache/index hit, retry count 확인에 한정한다.
- 기본 비활성화한다.
- 개인용 로컬 앱에서는 local owner가 진단 화면에서 명시적으로 시작한 동작을 관리자 승인으로 취급한다.
- 특정 operation/component scope와 최대 30분의 만료 시간을 요구한다.
- 진단 활성화는 environment 또는 immutable `ApplicationConfig`를 변경하지 않는다. 승인 결과로 생성한 immutable `DiagnosticContext`를 해당 operation/request에 명시적으로 전달한다.
- state, retry count, cache/index hit, projection revision mismatch count만 기록한다.
- 원문 query, 본문, 제목, 파일명은 hash 또는 count로 대체한다.
- 활성화와 만료를 Product Log에 기록한다.
- 자동 외부 전송을 금지하고 app-local diagnostic storage에만 저장한다.
- 세션 종료 시 즉시 삭제할 수 있게 하며 최대 보존 기간은 24시간으로 제한한다.

금지 정보:

- 문서 본문, diff hunk, 첨부 bytes
- 제목과 파일명 원문
- 절대 경로, snapshot reference, secret
- scope 없는 전체 application trace

예시:

```text
DEBUG field.restore.transition operation_id=masked:... from=Projecting event=ProjectionFailed to=RecoveryRequired projection=search
DEBUG field.diff.job operation_id=masked:... state=Running line_count_bucket=1000_4999 elapsed_bucket=100_299ms
```

리뷰 기준:

- local owner의 명시적 시작, scope, expiry 중 하나라도 없으면 활성화를 거부한다.
- Field Debug가 Product Log와 같은 이벤트를 중복 기록하면 상세 진단 필드만 남긴다.
- session expiry와 24시간 삭제를 자동 테스트하지 않으면 완료로 인정하지 않는다.

### 8.3 Development Log

- 목적: 로컬 개발과 자동 테스트에서 mapper, serializer, state transition, test double 호출을 확인한다.
- 사용 위치: 단위/통합 테스트와 개발 build에 한정한다.
- fake port 호출, serializer 중간 결과, diff algorithm 통계, failure injection step을 로컬 테스트에서만 사용한다.
- production bundle 기본 경로에 포함하지 않는다.
- 개발 로그가 테스트 assertion이나 정상 기능 동작의 필수 조건이 되지 않게 한다.

금지 정보:

- 실제 사용자 workspace의 원문 데이터
- production build의 기본 logger sink
- secret, token, credential

예시:

```text
DEV fake.revision_commit event=CurrentCompareAndSetSucceeded operation_id=test-operation-1
DEV diff.algorithm result=Complete old_lines=10 new_lines=11 hunk_count=1
```

리뷰 기준:

- Development Log feature/build option이 production 기본에서 꺼지는지 binary/package 검사로 확인한다.
- 임시 print가 남거나 테스트 assertion을 log text parsing으로 대체하면 거부한다.
- 실제 사용자 데이터 fixture를 개발 로그에 출력하면 거부한다.

## 9. State Machine Strategy

### 9.1 Restore operation

```text
Idle
  -> Previewing
  -> PreviewReady
  -> Applying
  -> LoadingAuthoritativeCurrent
  -> LoadingTarget
  -> Validating
  -> PreparingCommit
  -> Prepared
  -> PrimaryCommitted
  -> Projecting
  -> Verifying
  -> Completed

Terminal/exception:
  Cancelled
  Conflict
  RecoveryRequired
  Failed
```

전이 규칙:

- preview는 read-only query이며 current pointer, target snapshot, diff와 attachment availability를 읽는 것 외의 side effect를 수행하지 않는다.
- `ApplyRequested`는 preview가 반환한 expected current token과 새 `operation_id`를 요구한다.
- expected current가 다르면 `Conflict`로 끝내고 prepared snapshot, pointer, history, projection을 변경하지 않는다.
- `PrimaryCommitted` 이전 실패는 retryable 여부에 따라 `Failed` 또는 재시도한다.
- `PrimaryCommitted` 이후 실패는 `RecoveryRequired`로 전이한다.
- 동일 operation ID는 완료된 transition을 다시 수행하지 않는다.

| Current state      | Event                           | Guard                                       | Next state            | Side effect request                                              | Product Log                          |
| ------------------ | ------------------------------- | ------------------------------------------- | --------------------- | ---------------------------------------------------------------- | ------------------------------------ |
| `Idle`             | `PreviewRequested`              | 문서와 target token 형식이 유효함                    | `Previewing`          | authoritative current와 target snapshot 조회                        | 없음                                   |
| `Previewing`       | `PreviewLoaded`                 | target이 존재하고 known attachment가 모두 available | `PreviewReady`        | diff 결과와 expected-current token 반환                               | 없음                                   |
| `Previewing`       | `MissingAssetDetected`          | known attachment object 누락                  | `BlockedMissingAsset` | 누락 label summary 반환, write 없음                                    | `document.restore.blocked`           |
| `Previewing`       | `PreviewLoadFailed`             | 조회 또는 데이터 검증 실패                             | `Failed`              | write 없음                                                         | `document.restore.preview_failed`    |
| `PreviewReady`     | `ApplyRequested`                | operation ID와 preview token 존재              | `Applying`            | durable operation journal 생성 또는 기존 operation 조회                  | `document.restore.requested`         |
| `Applying`         | `AuthoritativeCurrentLoaded`    | actual current = expected current           | `LoadingTarget`       | target snapshot 재조회                                              | 없음                                   |
| `Applying`         | `CurrentMismatchDetected`       | actual current != expected current          | `Conflict`            | write 없음                                                         | `document.restore.conflict`          |
| `LoadingTarget`    | `TargetLoaded`                  | target identity와 schema가 유효함                | `Validating`          | restore candidate 계산                                             | 없음                                   |
| `Validating`       | `RestoreValidated`              | attachment policy와 body policy 통과           | `PreparingCommit`     | 새 revision metadata 생성 요청                                        | 없음                                   |
| `PreparingCommit`  | `SnapshotPrepared`              | operation ID로 prepared snapshot이 durable함   | `Prepared`            | prepared marker 저장, history에는 비공개                                | 없음                                   |
| `Prepared`         | `CurrentCompareAndSetSucceeded` | current가 expected와 일치                       | `PrimaryCommitted`    | current pointer를 새 revision으로 전환                                 | `document.restore.primary_committed` |
| `Prepared`         | `CurrentCompareAndSetConflict`  | current가 expected와 불일치                      | `Conflict`            | prepared snapshot cleanup/reconciliation 예약, history 비공개         | `document.restore.conflict`          |
| `PrimaryCommitted` | `ProjectionRequested`           | commit marker가 durable함                     | `Projecting`          | history/current/title/attachment/search/link/Graph projection 갱신 | 없음                                   |
| `Projecting`       | `ProjectionCompleted`           | 모든 projection revision = current pointer    | `Verifying`           | durable readback 실행                                              | 없음                                   |
| `Projecting`       | `ProjectionFailed`              | primary commit 완료 상태                        | `RecoveryRequired`    | 재개 가능한 step 저장                                                   | `document.restore.recovery_required` |
| `Verifying`        | `ReadbackMatched`               | current, history, projections가 같은 revision  | `Completed`           | terminal result 저장                                               | `document.restore.completed`         |
| `Verifying`        | `ReadbackMismatched`            | 하나 이상 stale 또는 unavailable                  | `RecoveryRequired`    | repair step 저장                                                   | `document.restore.recovery_required` |
| 비terminal          | `CancelledByUser`               | primary commit 전                            | `Cancelled`           | staging cleanup                                                  | 없음                                   |
| 비terminal          | `PermanentFailure`              | primary commit 전, retry 불가                  | `Failed`              | failure result 저장                                                | `document.restore.failed`            |

- `BlockedMissingAsset`, `Conflict`, `Cancelled`, `Completed`, `Failed`는 terminal이다.
- `RecoveryRequired`는 durable nonterminal 상태이며 `RecoveryRequested` 이벤트로 마지막 미완료 step부터 재개한다.
- 상태 전이 함수는 동일 state/event/context 입력에서 같은 next state, side effect request, error code를 반환해야 한다.

### 9.2 Attachment mutation

```text
Requested
  -> Selecting
  -> Selected
  -> Validating
  -> Staging
  -> Storing
  -> PreparingRevision
  -> Prepared
  -> PrimaryCommitted
  -> Associating
  -> Projecting
  -> Verifying
  -> Completed
```

picker 취소는 `Cancelled`이며 오류로 기록하지 않는다. 기존 asset link/unlink는 `AssetResolved` 이벤트로 Staging/Storing을 건너뛴다. pointer CAS 전 association은 변경하지 않으며 primary commit 뒤 association 또는 projection 실패는 `RecoveryRequired`다.

| Current state       | Event                            | Guard                                  | Next state          | Side effect request                                              | Product Log                             |
| ------------------- | -------------------------------- | -------------------------------------- | ------------------- | ---------------------------------------------------------------- | --------------------------------------- |
| `Requested`         | `SelectionRequested`             | attach action                          | `Selecting`         | platform picker 호출                                               | 없음                                      |
| `Requested`         | `ExistingAssetMutationRequested` | link 또는 unlink action과 operation ID 존재 | `Validating`        | 대상 asset과 current attachment snapshot 조회                         | 없음                                      |
| `Selecting`         | `FileSelected`                   | picker가 safe input 반환                  | `Selected`          | 없음                                                               | 없음                                      |
| `Selecting`         | `SelectionCancelled`             | 사용자 취소                                 | `Cancelled`         | write 없음                                                         | 없음                                      |
| `Selected`          | `ValidationRequested`            | operation ID 존재                        | `Validating`        | size/type/name policy 검증                                         | 없음                                      |
| `Validating`        | `ValidationSucceeded`            | 새 파일 import                            | `Staging`           | private staging write                                            | 없음                                      |
| `Validating`        | `AssetResolved`                  | link/unlink 대상 asset 존재                | `PreparingRevision` | 현재 attachment snapshot 계산                                        | 없음                                      |
| `Staging`           | `StageCompleted`                 | staged bytes 검증 완료                     | `Storing`           | content-addressed object publish                                 | 없음                                      |
| `Storing`           | `ObjectStored`                   | object identity와 metadata가 durable함    | `PreparingRevision` | 새 attachment snapshot과 revision 준비                               | 없음                                      |
| `PreparingRevision` | `RevisionPrepared`               | prepared snapshot과 journal readback 성공 | `Prepared`          | history 비공개 prepared marker 저장                                   | 없음                                      |
| `Prepared`          | `CurrentCompareAndSetSucceeded`  | actual current = expected current      | `PrimaryCommitted`  | current pointer CAS                                              | `document.attachment.primary_committed` |
| `Prepared`          | `CurrentCompareAndSetConflict`   | actual current != expected current     | `Conflict`          | association/history 변경 없음, unreferenced object reconciliation 예약 | `document.attachment.conflict`          |
| `PrimaryCommitted`  | `AssociationProjectionRequested` | commit marker durable                  | `Associating`       | association catalog를 snapshot에 맞게 갱신                             | 없음                                      |
| `Associating`       | `AssociationProjected`           | association revision = current pointer | `Projecting`        | history/title/search/link/Graph projection 갱신                    | 없음                                      |
| `Associating`       | `AssociationProjectionFailed`    | primary commit 완료                      | `RecoveryRequired`  | 재개 step 저장                                                       | `document.attachment.recovery_required` |
| `Projecting`        | `ProjectionCompleted`            | 모든 대상 projection 갱신                    | `Verifying`         | current/history/association readback                             | 없음                                      |
| `Projecting`        | `ProjectionFailed`               | primary commit 완료                      | `RecoveryRequired`  | repair step 저장                                                   | `document.attachment.recovery_required` |
| `Verifying`         | `ReadbackMatched`                | 모든 revision 일치                         | `Completed`         | terminal result 저장                                               | `document.attachment.completed`         |
| `Verifying`         | `ReadbackMismatched`             | 하나 이상 stale                            | `RecoveryRequired`  | repair step 저장                                                   | `document.attachment.recovery_required` |
| primary commit 전    | `RetryableFailure`               | retry budget 남음                        | 현재 단계               | 동일 operation ID로 재시도                                             | 없음                                      |
| primary commit 전    | `PermanentFailure`               | retry 불가                               | `Failed`            | staging cleanup 또는 orphan reconciliation                         | `document.attachment.failed`            |

- `Cancelled`, `Conflict`, `Completed`, `Failed`는 terminal이다.
- `RecoveryRequired`는 durable nonterminal이며 앱 재시작 뒤 재개한다.
- unlink는 `Staging/Storing`을 수행하지 않고 asset bytes 삭제 side effect를 생성하지 않는다.

### 9.3 Diff/history UI

```text
History: Idle | LoadingInitial | Ready | LoadingMore | Empty | Failed
Diff: Idle | Loading | Accepted | Running | Ready | TooLarge | Cancelled | Expired | Failed
RestoreUI: Idle | Previewing | PreviewReady | Applying | Repairing | Completed | BlockedMissingAsset | Conflict | RecoveryRequired | Failed
```

각 상태는 discriminated union 또는 enum으로 표현한다. `isLoading`, `hasError`, `isRestoring` 같은 독립 boolean 조합으로 불가능한 상태를 만들지 않는다.

### 9.4 Projection repair

| Current state | Event                | Guard                | Next state              | Side effect request                         | Product Log                            |
| ------------- | -------------------- | -------------------- | ----------------------- | ------------------------------------------- | -------------------------------------- |
| `Idle`        | `ScanRequested`      | startup 또는 명시적 복구    | `Scanning`              | incomplete operation과 revision mismatch 조회  | `document.projection.repair_started`   |
| `Scanning`    | `MismatchFound`      | bounded batch에 대상 존재 | `Repairing`             | authoritative snapshot에서 projection rebuild | 없음                                     |
| `Scanning`    | `NoMismatchFound`    | 대상 없음                | `Healthy`               | 없음                                          | `document.projection.repair_completed` |
| `Repairing`   | `BatchRepaired`      | batch write 성공       | `Verifying`             | revision readback                           | 없음                                     |
| `Verifying`   | `ReadbackMatched`    | 대상 revision 일치       | `Healthy` 또는 `Scanning` | 다음 batch 또는 종료                              | `document.projection.repair_completed` |
| `Verifying`   | `ReadbackMismatched` | retry 가능             | `RecoveryRequired`      | 재개 위치 저장                                    | `document.projection.repair_failed`    |
| 비terminal     | `PermanentFailure`   | 손상 또는 retry 불가       | `Failed`                | 자동 덮어쓰기 중단                                  | `document.projection.repair_failed`    |

`Healthy`와 `Failed`는 terminal이며 `RecoveryRequired`는 사용자 승인 또는 다음 startup에서 재개 가능한 상태다.

### 9.5 Generic document revision mutation

create/update는 restore나 attachment의 도메인별 준비 단계가 필요하지 않더라도 같은 commit 경계를 사용한다.

```text
Requested
  -> Validating
  -> PreparingRevision
  -> Prepared
  -> PrimaryCommitted
  -> Projecting
  -> Verifying
  -> Completed

Exception:
  Conflict
  RecoveryRequired
  Failed
```

| Current state       | Event                           | Guard                                            | Next state          | Side effect request                                   |
| ------------------- | ------------------------------- | ------------------------------------------------ | ------------------- | ----------------------------------------------------- |
| `Requested`         | `ValidationRequested`           | operation ID 존재, body policy 입력 가능               | `Validating`        | body/title/link parse                                 |
| `Validating`        | `ValidationSucceeded`           | create는 current 없음, update는 expected token 형식 유효 | `PreparingRevision` | usecase 내부 ID/clock으로 snapshot 생성                     |
| `PreparingRevision` | `RevisionPrepared`              | snapshot과 journal readback 성공                    | `Prepared`          | history 비공개 prepared marker 저장                        |
| `Prepared`          | `CurrentCompareAndSetSucceeded` | create: current 없음, update: actual = expected    | `PrimaryCommitted`  | current pointer CAS                                   |
| `Prepared`          | `CurrentCompareAndSetConflict`  | guard 불일치                                        | `Conflict`          | prepared cleanup/reconciliation, history 비공개          |
| `PrimaryCommitted`  | `ProjectionRequested`           | commit marker durable                            | `Projecting`        | history/current/title/search/link/Graph projection 갱신 |
| `Projecting`        | `ProjectionCompleted`           | projection revision 일치                           | `Verifying`         | durable readback                                      |
| `Projecting`        | `ProjectionFailed`              | primary commit 완료                                | `RecoveryRequired`  | 마지막 완료 step 저장                                        |
| `Verifying`         | `ReadbackMatched`               | current/history/projection 일치                    | `Completed`         | terminal result 저장                                    |
| `Verifying`         | `ReadbackMismatched`            | 하나 이상 stale                                      | `RecoveryRequired`  | repair step 저장                                        |
| primary commit 전    | `PermanentFailure`              | retry 불가                                         | `Failed`            | terminal failure 저장                                   |

- 동일 operation ID 재시도는 prepared revision 또는 terminal result를 재사용한다.
- conflict는 current, history, projection을 변경하지 않는다.
- primary commit 뒤 실패는 `Failed`가 아니라 `RecoveryRequired`다.
- UI/presentation은 version ID, snapshot reference, revision number를 입력으로 만들지 않는다.

## 10. Performance Plan

### 10.1 측정 대상

- 현재 문서 조회
- 문서 이력 첫 페이지와 다음 페이지
- 특정 version 조회
- current-version diff
- version-version diff
- restore preview
- 문서별 첨부 metadata 조회
- 검색, 링크, 백링크, 그래프 조회

### 10.2 표준 profile

최소 다음 profile을 고정 fixture로 정의한다.

- workspace: 10,000 documents
- 대상 문서 history: 100 versions
- standard document: 최대 256 KiB 또는 5,000 lines
- attachment catalog: 10,000 metadata records
- 대상 문서 attachments: 100 associations
- history page: 50 entries 이하
- diff sample: warm-up 이후 최소 30회 측정

하드웨어, build mode, cold/warm cache, sample 수를 결과와 함께 기록한다. 기준 profile에서 각 사용자-facing query의 p95는 300ms 이내여야 한다.

### 10.3 큰 문서 정책

- sync limit을 넘는 diff를 무제한 동기 계산하지 않는다.
- 300ms 이내 `TooLarge` 또는 accepted 상태를 반환한다.
- background 계산은 process-local job으로 실행하고 status query polling으로 진행 상태를 제공한다.
- 앱 종료 시 미완료 diff query는 폐기하며 다음 실행에서 `Expired`를 반환한다. diff는 read-only이므로 durable recovery journal을 만들지 않는다.
- UI는 hunk를 virtualize하고 context를 접는다.
- loading spinner만으로 성능 문제를 숨기지 않는다.

## 11. Migration and Compatibility

- version snapshot schema는 additive migration으로 확장한다.
- 기존 body-only version을 삭제하거나 재작성하지 않는다.
- 첨부 정보가 없는 기존 version은 `LegacyUnknown`으로 읽는다.
- legacy restore는 현재 attachment association을 보존한다.
- migration 시작 전 store readability, 지원 schema version, 쓰기 권한, 임시 공간, backup 생성 가능 여부를 preflight한다.
- migration 첫 write 전에 원본 manifest와 current pointer를 포함하는 자동 backup checkpoint를 생성한다.
- 새 metadata는 sidecar 또는 새 schema record로 작성하고 기존 body snapshot과 history source를 덮어쓰지 않는다.
- migration 중 실패하면 이전 reader로 안전하게 열 수 있거나 `MigrationRecoveryRequired` 상태와 마지막 완료 batch를 남긴다.
- migration은 idempotent해야 하며 여러 번 실행해도 같은 결과를 반환해야 한다.
- export/import format에는 schema version과 attachment snapshot state를 포함한다.
- 알 수 없는 미래 schema version을 빈 데이터로 읽지 않고 안정적인 unsupported error를 반환한다.
- deferred platform/server adapter가 공통 port 변경으로 compile failure가 발생하면 계약 호환을 위한 mapper/test double만 수정한다. 현재 범위 밖의 제품 기능은 추가하지 않는다.

### 11.1 Migration state machine

```text
NotStarted
  -> Preflighting
  -> BackupCheckpointCreated
  -> Migrating
  -> Verifying
  -> Completed

Exception:
  Blocked
  MigrationRecoveryRequired
  Failed
```

| Current state             | Event                | Guard                                     | Next state                  | Side effect                             |
| ------------------------- | -------------------- | ----------------------------------------- | --------------------------- | --------------------------------------- |
| `NotStarted`              | `MigrationRequested` | 지원되는 source schema                        | `Preflighting`              | read-only health/space/permission 검사    |
| `Preflighting`            | `PreflightPassed`    | backup과 write 가능                          | `BackupCheckpointCreated`   | 원본 checkpoint를 atomic publish           |
| `Preflighting`            | `PreflightBlocked`   | 공간/권한/미지원 schema                          | `Blocked`                   | 사용자 행동 가능한 error 반환, write 없음           |
| `BackupCheckpointCreated` | `MigrationStarted`   | checkpoint readback 성공                    | `Migrating`                 | bounded batch sidecar write             |
| `Migrating`               | `BatchCommitted`     | batch checksum 성공                         | `Migrating` 또는 `Verifying`  | progress cursor 저장                      |
| `Migrating`               | `RetryableFailure`   | source 원본 유지, cursor 존재                   | `MigrationRecoveryRequired` | 마지막 완료 batch 저장                         |
| `Verifying`               | `MigrationVerified`  | record count/checksum/revision mapping 일치 | `Completed`                 | new schema active marker atomic publish |
| `Verifying`               | `VerificationFailed` | new schema 불일치                            | `MigrationRecoveryRequired` | active marker 미게시, 원본 유지                |
| 비terminal                 | `CorruptionDetected` | source 자체 손상                              | `Failed`                    | 자동 덮어쓰기 중단                              |

- `Blocked`, `Completed`, `Failed`는 terminal이다.
- `MigrationRecoveryRequired`는 progress cursor로 재개할 수 있는 durable nonterminal 상태다.
- Product Log에는 schema version, batch count, terminal error code만 기록하고 문서/파일 원문을 기록하지 않는다.
- clean install, legacy migration, 중간 실패 재개, migration 재실행, backup rollback reader를 각각 테스트한다.

## 12. Risk and Mitigation

| 위험                                    | 영향                             | 완화                                                                                                           |
| ------------------------------------- | ------------------------------ | ------------------------------------------------------------------------------------------------------------ |
| current record와 pointer의 이중 진실 소스     | 복원 후 다른 화면이 서로 다른 내용 표시        | immutable snapshot과 current pointer를 authoritative로 고정하고 current record를 revision-tagged projection으로 재생성한다. |
| legacy attachment snapshot을 빈 목록으로 해석 | 복원 시 첨부 전부 해제                  | `LegacyUnknown` 타입과 migration 계약 테스트를 강제한다.                                                                  |
| positional line diff                  | 사용자가 실제 변경을 판단할 수 없음           | sequence diff와 insertion/deletion/property test를 적용한다.                                                       |
| 동일 복원 재시도 중복 version                  | 이력 오염과 사용자 혼란                  | durable operation ID와 idempotent result를 사용한다.                                                               |
| projection 실패를 성공으로 표시                | 검색/그래프/제목 불일치                  | `PrimaryCommitted -> RecoveryRequired`와 startup repair를 사용한다.                                                |
| asset metadata N+1 조회                 | 300ms 초과                       | batch port, pagination, bounded result를 사용한다.                                                                |
| 큰 diff DOM                            | UI 정지                          | sync limit, hunk virtualization, async fallback을 사용한다.                                                       |
| 내부 ID가 새 UI에 재노출                      | 제품 정체성 훼손                      | presenter contract와 DOM/accessibility/clipboard scanner를 release gate에 둔다.                                   |
| attachment operation orphan           | 디스크 누수 또는 이력 불일치               | operation journal, orphan reconciliation, explicit delete guard를 사용한다.                                       |
| 오래된 phase 증거 재사용                      | 미검증 코드를 완료로 오인                 | current source fingerprint의 새 evidence만 인정한다.                                                                |
| 공통 port 변경이 deferred adapter까지 확산     | 현재 범위와 무관한 기능 구현 또는 compile 파손 | compile 호환 mapper/test double만 수정하고 새 server/타 OS 기능은 금지한다.                                                  |
| migration 도중 공간 부족 또는 process 종료      | 새 schema 일부만 작성                | preflight, automatic checkpoint, bounded batch cursor, active marker atomic publish를 사용한다.                   |

## 13. Dependency and Boundary Rules

- Domain은 framework crate/package를 import하지 않는다.
- UseCase 입력과 출력은 명시적 DTO/result로 정의한다.
- 파일시스템, local DB, network, environment 접근은 infrastructure/platform adapter에서만 수행한다.
- UI는 diff를 계산하거나 복원 version metadata를 생성하지 않는다.
- version store adapter는 title 파생 규칙을 구현하지 않는다.
- attachment catalog는 문서 복원 정책을 결정하지 않는다.
- projection adapter는 최신 revision guard 없이 update를 적용하지 않는다.
- current query가 history 전체를 scan하지 않는다.
- diff query가 current document projection을 변경하지 않는다.
- restore query와 command를 구분한다. preview는 side effect가 없어야 한다.
- 테스트 더블로 version, current, asset, operation, projection port를 각각 교체할 수 있어야 한다.

### 13.1 Change surface map

| Layer           | 변경 책임                                                                                                                  | 포함하면 안 되는 것                                                        |
| --------------- | ---------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------ |
| Domain          | revision number, attachment snapshot state, diff hunk value, restore/attachment transition rule                        | 저장 경로, serializer schema, UI state, logger implementation          |
| UseCase         | current/history/compare/preview/restore/attachment/repair의 입력·출력과 orchestration                                        | concrete filesystem, command framework request, presentation model |
| Ports           | version prepare/commit, current pointer, asset object, association projection, operation journal, projection repair 계약 | adapter-specific error와 external library type                      |
| Infrastructure  | local snapshot/sidecar, pointer CAS, journal, migration, content-addressed object, projection index                    | 제목 파생 규칙, conflict 사용자 문구                                          |
| Command Adapter | 외부 command DTO validation, opaque token mapping, stable error category mapping                                         | diff 계산, restore guard, ID 생성 규칙                                   |
| Presentation    | history/diff/restore/attachment 상태 렌더링과 사용자 action                                                                     | filesystem 호출, version metadata 생성, domain rule 복제                 |
| Bootstrap       | 외부 환경 1회 수신, policy 검증, port 구현 조립, startup migration/recovery                                                         | runtime 중간 설정 변경, global mutable singleton                         |
| Tests           | domain unit, usecase double, adapter contract, UI flow, package E2E, performance evidence                              | 실제 외부 환경 순서 의존, 로그 출력만으로 기능 검증                                     |

### 13.2 Mandatory architecture validation

다음 검증은 각 Phase completion report와 최종 release evidence에 모두 포함한다.

1. domain dependency manifest 또는 import scan으로 도메인 계층이 외부 framework, DB, filesystem, network, environment에 의존하지 않는지 확인한다.
2. 변경된 모든 usecase가 명시적 input DTO와 output/result type을 갖고 framework request/response를 받지 않는지 확인한다.
3. process environment 접근 위치를 정적 검색하고 bootstrap 이후 암묵적으로 재조회되지 않는지 확인한다.
4. 설정 객체가 immutable이며 process 중간에 삽입, mutation, reload되지 않는지 unit/composition test로 확인한다.
5. 외부 API, DB, filesystem, network 접근이 infrastructure/platform boundary에만 존재하는지 dependency/import scan으로 확인한다.
6. version, pointer, asset, operation journal, projection, clock, ID generator를 test double로 교체해 usecase가 외부 시스템 없이 실행되는지 확인한다.
7. 새 로그 event가 Product, Field Debug, Development 중 정확히 하나로 분류되는지 log contract test로 확인한다.
8. production package에서 Development Log sink와 기본 활성화 경로가 없는지 build/package 검사로 확인한다.
9. 상태가 3개 이상이거나 실패·재시도·종료가 있는 절차가 boolean flag 조합이 아닌 state/event/guard transition으로 표현되는지 transition table test로 확인한다.
10. Tidy First 변경과 기능 변경의 diff/commit/evidence가 분리되어 있고 정리 전후 기존 테스트가 통과하는지 확인한다.

## 14. Review Checklist

### Architecture

- [x] 도메인 계층이 UI framework, command framework, filesystem, DB, network, 환경 변수에 의존하지 않는다.
- [x] 유스케이스가 명시적 입력과 출력을 가진다.
- [x] 외부 API, DB, filesystem, network I/O가 경계 port/adapter 뒤에 있다.
- [x] UI가 version ID/snapshot reference를 생성하지 않는다.
- [x] current와 history query path가 분리되어 있다.
- [x] restore preview와 apply가 같은 diff/attachment 규칙을 사용한다.
- [x] immutable snapshot과 current pointer가 authoritative이고 current/association/search/link/Graph record는 revision-tagged projection이다.

### Data integrity

- [x] expected current guard가 core usecase에 있다.
- [x] restore operation이 idempotent하다.
- [x] partial failure가 durable recovery 상태를 남긴다.
- [x] legacy attachment snapshot과 빈 attachment snapshot이 구분된다.
- [x] unlink가 asset object를 암묵적으로 삭제하지 않는다.
- [x] restore 후 모든 projection이 authoritative revision으로 수렴한다.

### Configuration

- [x] 환경 값은 bootstrap에서 한 번만 읽는다.
- [x] 프로그램 시작 이후 환경 값이 암묵적으로 재조회되지 않는다.
- [x] 실행 중 환경/설정 삽입, mutation, reload가 없다.
- [x] 설정은 불변 policy/config 객체로 명시적으로 전달된다.
- [x] clean install에 외부 DB, Git CLI, Node.js, 수동 config가 필요하지 않다.

### Logging

- [x] 모든 로그가 Product, Field Debug, Development 중 하나로 분류된다.
- [x] 문서 본문, 제목 원문, diff line, 파일명, 경로가 로그에 없다.
- [x] Field Debug는 기본 비활성화되며, 현재 제품에는 활성화 UI/API가 없어 local owner 승인, scope, 30분 이내 expiry와 24시간 이내 삭제 없이 켤 수 없다.
- [x] Development Log가 production 기본 동작에 포함되지 않는다.

### UI/UX

- [x] 모든 route에서 sidebar, topbar, content origin, typography, control height와 locale이 동일하다.
- [x] route 변경이 전체 surface의 색상 체계와 layout geometry를 바꾸지 않는다.
- [x] 문서 메뉴가 마지막 작업 문서로 돌아간다.
- [x] 마지막 문서가 없거나 유효하지 않을 때 Search로 이동하지 않고 Document empty state를 표시한다.
- [x] 문서 제목은 첫 번째 물리적 Markdown line에서만 파생되고 별도 제목 입력이 없다.
- [x] 문서 header에 문서 파일명과 로컬 경로가 표시되지 않는다.
- [x] 연결, 첨부 파일, 이력, 정보가 한 개의 tabbed inspector 안에서 동작한다.
- [x] 문서 화면에서 첨부 전체 workflow를 수행할 수 있다.
- [x] current-version과 version-version diff를 볼 수 있다.
- [x] restore 전에 실제 변경과 첨부 결과를 확인할 수 있다.
- [x] conflict와 recovery required가 다른 상태로 표시된다.
- [x] 내부 ID, 파일 경로, Git 용어가 visible/accessibility/URL/clipboard에 없다.
- [x] visible, aria, tooltip, empty/error 문구가 typed 한국어 catalog에서 공급된다.
- [x] action icon이 공통 icon set, accessible name, tooltip을 사용하고 텍스트 기호나 수동 SVG를 사용하지 않는다.
- [x] `1440x900`, `1180x800`, `960x720`, `760x640`에서 overlap, clipping, unexpected page overflow가 없다.
- [x] 200% zoom에서 제목, toolbar, inspector action이 겹치거나 사라지지 않는다.
- [x] 키보드와 screen reader로 주요 action을 식별할 수 있다.
- [x] modal/drawer가 focus trap, Escape, 호출 control focus 복귀를 지원한다.
- [x] 장식용 card, nested card, route별 marketing surface가 문서 작업면에 없다.

### Test and performance

- [x] 실패 테스트를 먼저 작성했다.
- [x] 외부 의존성을 test double로 교체했다.
- [x] failure injection과 restart recovery를 검증했다.
- [x] standard profile p95 300ms를 측정했다.
- [x] packaged macOS 앱에서 E2E를 실행했다.
- [x] 현재 source fingerprint와 evidence가 일치한다.

### Tidy First

- [x] 이름/파일/port 정리와 기능 변경이 task/review slice에서 분리되어 있다.
- [x] 독립 리팩터링 commit은 만들지 않았고, 동작 변경 없는 harness/helper 추출은 계약 테스트 전후로 검증했다.
- [x] 정리 전후 기존 테스트가 통과한다.

## 15. Definition of Done

이번 계획은 다음 조건을 모두 충족해야 완료다.

1. 문서 저장 후 첫 줄 제목이 home, navigator, editor, history, search, link, graph에서 일치한다.
2. 문서 메뉴 재진입 시 마지막 유효 문서를 열고, 유효하지 않으면 명확한 fallback을 사용한다.
3. 문서 화면에서 파일 attach, list, preview/open, unlink가 동작한다.
4. attachment-only 변경도 새 문서 version을 만든다.
5. current-version과 version-version diff가 sequence hunk로 표시된다.
6. 제목, 본문, 첨부 association 변경이 diff에 포함된다.
7. history pagination이 중복/누락 없이 동작한다.
8. restore preview가 authoritative current와 비교한 실제 변경을 표시한다.
9. stale preview restore가 side effect 없이 conflict로 끝난다.
10. restore는 기존 version을 변경하지 않고 새 version을 추가한다.
11. 동일 create/update/attach/link/unlink/restore operation retry가 version, object, association을 중복 생성하지 않는다.
12. legacy snapshot restore가 현재 첨부를 제거하지 않는다.
13. known snapshot restore가 attachment association을 정확히 복원한다.
14. partial failure와 process restart 후 recovery가 수렴한다.
15. current/title/search/link/graph/attachment projection readback이 같은 revision을 가리킨다.
16. 내부 ID, 경로, snapshot reference, Git 용어가 사용자-facing UI에 노출되지 않는다.
17. 표준 profile의 사용자-facing 검색/조회가 p95 300ms 이내다.
18. Development Log가 production 기본 build에 포함되지 않는다.
19. clean macOS profile에서 추가 설정 없이 실행되고 migration/restart/backup/import가 검증된다.
20. 이번 source fingerprint 기준 unit, integration, UI, packaged E2E가 모두 통과한다.
21. current query가 current pointer와 exact snapshot으로 결과를 결정하고 history 전체 scan에 의존하지 않는다.
22. create/update/attach/link/unlink/restore의 presentation input에 version ID와 snapshot reference 생성 책임이 없다.
23. migration이 중간 실패 뒤 재개되고 재실행해도 같은 revision number와 attachment snapshot state를 반환한다.
24. Field Debug가 기본 비활성화되고 local owner 승인, scope, expiry, 보존 제한 없이 활성화되지 않는다.
25. Home, Search, Document, Graph, Canvas, Assets, Backup route가 동일한 shell geometry, locale, typography와 neutral visual system을 사용한다.
26. 마지막 문서가 없거나 유효하지 않은 경우 Document route 내부 empty state가 표시되고 Search로 임의 이동하지 않는다.
27. 문서의 연결, 첨부 파일, 이력, 정보가 한 tabbed inspector에서 동작하고 중앙 editor를 가리는 중첩 card가 없다.
28. 이력은 50개 단위 cursor pagination과 100개 초과 virtualization을 사용하며 focus와 선택을 잃지 않는다.
29. diff는 중앙 compare workspace에서 표시되고 1,000개 hunk fixture에서도 UI thread와 keyboard 탐색을 차단하지 않는다.
30. visible text, aria-label, tooltip, error/empty copy가 typed 한국어 catalog에서 공급되고 혼합 locale이 없다.
31. 공통 icon set을 사용한 action에 accessible name과 tooltip이 있으며 텍스트 기호와 수동 action SVG가 없다.
32. `1440x900`, `1180x800`, `960x720`, `760x640`, 200% zoom에서 overlap, clipping, hidden primary action, unexpected page overflow가 없다.
33. save, attach, history, diff, restore의 presentation state가 명시적 state/event 전이로 구현되고 invalid transition이 테스트된다.
34. packaged macOS 앱에서 keyboard-only 문서 작성, 저장, 이력 비교, 복원 취소, 첨부 열기 흐름이 완료된다.

## 16. Prohibited Implementation Patterns

- 같은 줄 번호끼리만 비교하는 positional diff를 유지하지 않는다.
- UI/presentation에서 create/update/attach/link/unlink/restore용 version ID, revision number, snapshot reference를 생성하지 않는다.
- desktop adapter에만 stale restore guard를 두지 않는다.
- append 후 current/projection 실패를 일반 실패로만 반환하지 않는다.
- current document record 또는 attachment association catalog를 current pointer와 무관한 기준 상태로 사용하지 않는다.
- current pointer CAS 전 prepared version을 일반 history에 노출하지 않는다.
- legacy attachment snapshot을 빈 attachment 목록으로 해석하지 않는다.
- 문서 restore 시 asset bytes를 복제하거나 암묵적으로 삭제하지 않는다.
- attachment link/unlink를 문서 version 없이 current association만 변경하지 않는다.
- diff/history query에서 version history 전체를 매번 scan하지 않는다.
- asset metadata를 항목마다 별도 I/O로 조회하지 않는다.
- UI boolean flag 조합으로 restore/attachment 절차를 관리하지 않는다.
- UI boolean flag 조합으로 editor/history/diff/inspector 절차를 관리하지 않는다.
- route별로 sidebar 위치, topbar 높이, locale, typography, 전체 palette를 다시 정의하지 않는다.
- 문서 화면에서 연결, 첨부, 이력, 정보 card를 동시에 세로 적층하지 않는다.
- diff hunk를 좁은 inspector에 축소해 핵심 내용을 읽을 수 없게 만들지 않는다.
- visible/aria/tooltip/error 문구를 component에 직접 hard-code하지 않는다.
- raw ID, path, opaque token을 DOM text/attribute, URL, clipboard, native dialog에 넣지 않는다.
- action icon에 문자 기호, emoji, component별 수동 SVG를 사용하지 않는다.
- 10px 이하 visible text, viewport 기반 font scaling, 음수 letter spacing을 사용하지 않는다.
- loading spinner나 skeleton으로 300ms 성능 목표 위반을 숨기지 않는다.
- section을 장식용 card로 감싸거나 card 안에 다른 card를 넣지 않는다.
- Product Log에 문서/파일 원문을 남기지 않는다.
- Field Debug 활성화를 environment mutation, global flag 또는 runtime config 교체로 구현하지 않는다.
- 성능 문제를 spinner와 timeout 증가만으로 숨기지 않는다.
- 현재 phase에 서버, SaaS, 멀티 사용자, 타 OS 제품 기능을 끼워 넣지 않는다.
- 이전 phase 테스트 결과를 현재 build의 완료 증거로 재사용하지 않는다.

## 17. Execution Order and Review Slices

각 phase는 다음 순서의 작은 리뷰 단위로 실행한다.

1. 실패 테스트와 fixture
2. domain/value object 또는 port 계약
3. 최소 usecase 구현
4. infrastructure adapter 구현
5. transport/presenter 구현
6. UI 연결
7. 통합/성능/패키지 검증

한 리뷰 단위에 기능 4개 이상을 묶지 않는다. 권장 단위는 다음과 같다.

- diff sequence + hunk DTO + unit tests
- revision commit port + operation journal + create/update idempotency tests
- attachment snapshot schema + legacy mapper + migration tests
- attachment mutation version append + idempotency + integration tests
- compare transport + cursor pagination + mapper tests
- restore operation state machine + transition tests
- restore journal adapter + failure injection + restart tests
- diff/history UI + controller/render tests
- inline attachment UI + operation state + E2E
- projection repair + startup reconciliation + integration tests
- performance/release evidence

### 17.1 Review slice Definition of Ready

다음 조건을 모두 만족한 review slice만 구현을 시작한다.

- [x] 선행 Phase exit gate가 통과했다.
- [x] 기능 단위가 2~3개이며 하나의 review 목적을 가진다.
- [x] 현재 실패 또는 누락을 재현하는 첫 테스트가 식별되었다.
- [x] 변경할 domain/usecase/port/adapter/presentation 경계가 기록되었다.
- [x] input, output, stable error category가 초안으로 정의되었다.
- [x] 설정 추가 여부와 bootstrap 전달 경로가 정의되었다.
- [x] Product/Field Debug/Development Log 영향이 분류되었다.
- [x] 상태머신 필요 여부가 결정되고 필요한 경우 state/event/guard 초안이 있다.
- [x] 외부 I/O test double과 failure injection 지점이 식별되었다.
- [x] 현재 범위 밖 기능이 Excluded로 명시되었다.

### 17.2 Review slice Definition of Done

- [x] 실패 테스트가 먼저 실행되어 의도한 이유로 실패했다.
- [x] 최소 구현이 해당 테스트를 통과했다.
- [x] 동작을 바꾸지 않는 정리는 기능 변경과 분리되었다.
- [x] 관련 domain/usecase/adapter/UI 회귀 테스트가 통과했다.
- [x] 설정, 로그, 상태 전이, 오류와 retry 경로가 테스트되었다.
- [x] 외부 I/O가 경계 밖으로 누출되지 않았다.
- [x] 내부 ID, 경로, 원문 데이터 비노출 검사가 통과했다.
- [x] 실행 명령, exit code, 통과/실패 수와 source fingerprint가 기록되었다.
- [x] 후속 slice 제약과 남은 위험이 기록되었다.

### 17.3 Requirement traceability

| Requirement ID | 사용자 계약                                                          | Primary Phase | 필수 검증 증거                                                          |
| -------------- | --------------------------------------------------------------- | ------------- | ----------------------------------------------------------------- |
| `DOC-001`      | 첫 번째 물리적 Markdown 라인이 모든 화면의 제목이다                               | 0, 7          | 제목 변경 후 editor/home/search/link/Graph/history 일치 contract test    |
| `DOC-002`      | 저장 후 재시작해도 현재 문서가 유지된다                                          | 0, 8          | save readback 및 packaged restart E2E                              |
| `DOC-003`      | 문서 메뉴가 마지막 유효 문서를 연다                                            | 0, 5          | last/none/deleted/corrupted target route test                     |
| `DOC-004`      | 문서 화면에서 파일을 attach/open/preview/unlink한다                        | 2, 6          | inline attachment UI integration과 package E2E                     |
| `DOC-005`      | 첨부 bytes와 document association을 분리한다                            | 2             | object dedup, association snapshot, shared unlink adapter test    |
| `DOC-006`      | attachment-only 변경도 문서 이력에 남는다                                  | 2, 6          | attach/unlink revision append 및 history refresh test              |
| `DOC-007`      | 이력을 cursor로 중복·누락 없이 조회한다                                       | 3, 5          | 100+ revisions pagination contract/UI test                        |
| `DOC-008`      | 현재 대 version diff를 본다                                           | 1, 3, 5       | compare usecase, command mapper, diff render test                 |
| `DOC-009`      | version 대 version diff를 본다                                      | 1, 3, 5       | two-version compare contract와 UI selection test                   |
| `DOC-010`      | 한 줄 삽입이 이후 동일 줄을 변경으로 표시하지 않는다                                  | 1             | sequence diff insertion/property test                             |
| `DOC-011`      | 복원 전에 본문·제목·첨부 변경을 확인한다                                         | 1, 3, 5       | authoritative preview 및 title/body/attachment render test         |
| `DOC-012`      | 복원은 새 version을 추가하고 과거를 보존한다                                    | 4             | restore append/current/history readback test                      |
| `DOC-013`      | stale preview 복원은 아무 write 없이 conflict로 끝난다                     | 4             | pointer mismatch failure-injection test                           |
| `DOC-014`      | 같은 복원/첨부 operation 재시도가 중복을 만들지 않는다                             | 2, 4          | same-operation repeated execution test                            |
| `DOC-015`      | partial failure와 재시작 뒤 복구된다                                     | 4, 7          | journal failure-injection 및 restart recovery test                 |
| `DOC-016`      | legacy version 복원이 현재 첨부를 제거하지 않는다                              | 2, 4          | `LegacyUnknown` restore test                                      |
| `DOC-017`      | 내부 ID, 문서 파일 경로, Git 용어를 노출하지 않는다                               | 0, 5, 8       | visible/aria/title/URL/clipboard/package scanner                  |
| `DOC-018`      | 표준 조회와 diff preview가 p95 300ms 이내다                              | 1, 3, 8       | 고정 profile benchmark report                                       |
| `DOC-019`      | 설치 한 번으로 store/migration/recovery가 자동 준비된다                      | 2, 7, 8       | clean/migrated profile package smoke                              |
| `DOC-020`      | 현재 구현 범위에 서버·멀티 사용자·타 OS 제품 기능을 추가하지 않는다                        | 전체            | scope diff review 및 deferred capability check                     |
| `UI-001`       | 모든 route가 같은 shell geometry와 한국어 visual system을 사용한다            | 0, 5, 8       | 7개 route semantic render 및 4개 viewport screenshot 비교              |
| `UI-002`       | 문서 route는 마지막 유효 문서 또는 문서 전용 empty state를 연다                    | 0, 5          | last/none/deleted/corrupted navigation controller test            |
| `UI-003`       | 문서 제목과 사용자 label에서 파일명·경로·내부 ID를 분리한다                           | 0, 5, 8       | visible/aria/title/URL/clipboard/package exposure scan            |
| `UI-004`       | 연결·첨부·이력·정보를 한 tabbed inspector에서 사용한다                          | 5, 6          | tab semantics, focus restore, single-panel render test            |
| `UI-005`       | 50개 cursor page와 100개 초과 virtualization으로 이력을 탐색한다              | 3, 5          | 200 version focus/selection/pagination UI test                    |
| `UI-006`       | 현재/과거와 과거/과거 비교를 중앙 compare workspace에서 수행한다                    | 1, 3, 5       | hunk navigation, attachment delta, 1,000 hunk virtualization test |
| `UI-007`       | 복원 conflict, missing asset, recovery required를 다른 action으로 표현한다 | 4, 5          | presenter state mapping과 recovery flow controller test            |
| `UI-008`       | 모든 문구와 action 이름이 typed 한국어 catalog에서 공급된다                      | 0, 5, 6       | hard-coded visible copy scan과 mixed-locale render test            |
| `UI-009`       | 공통 icon, tooltip, accessible name과 keyboard/focus 계약을 지킨다       | 0, 5, 8       | accessibility tree, keyboard-only, focus trap/restore test        |
| `UI-010`       | 최소 창과 확대 환경에서 overlap·clipping·hidden action이 없다                | 5, 6, 8       | 4개 viewport, 200% zoom, geometry assertion, packaged screenshot   |

## 18. Next Actions

> Execution status: 아래 항목은 Task 078~089에서 순서대로 수행되었다. 현재 범위의 신규 작업 대기열이 아니며, 완료 증거는 19절의 current-source command receipt, 범위 감사와 34개 완료 기준 행렬을 기준으로 판정한다.

1. Phase 0의 현재 작업 트리 기준선을 고정한다.
2. U0의 첫 Tidy First slice로 shell geometry, direct color, hard-coded visible copy, 문자 icon inventory를 고정한다.
3. 공통 semantic token, typed 한국어 catalog, icon system을 각각 독립 review slice로 정리하고 7개 route 회귀 테스트를 실행한다.
4. 기존 positional diff의 한 줄 삽입 실패 테스트를 작성한다.
5. sequence diff 결과 계약을 hunk 기반 DTO로 확정한다.
6. attachment snapshot의 `Known/LegacyUnknown` serializer 계약 테스트를 작성한다.
7. immutable snapshot + current pointer 기준의 `DocumentRevisionCommitPort` 계약 테스트를 작성한다.
8. Phase 1~4 exit gate가 통과한 뒤 U1~U4의 document workspace, history/diff, restore, attachment UI를 순서대로 연결한다.
9. U5에서 4개 viewport, 200% zoom, keyboard-only, packaged macOS, p95 성능 증거를 함께 생성한다.
10. 각 작업은 실패 테스트, 최소 구현, 정리, 관련 전체 테스트, completion evidence 순서로 실행한다.

U0의 비동작 UI foundation 정리는 Phase 0과 함께 수행한다. history/diff/restore/attachment 기능 UI는 Phase 1~4의 정확성, attachment version semantics, restore 원자성이 고정되기 전에 확장하지 않는다. 이 순서로 화면이 임시 저장 구조와 잘못된 상태 계약을 영구화하는 것을 막는다.

## 19. Execution Completion Evidence

### 19.1 Completion Decision

- Status: `Completed`
- Decision scope: macOS 개인용 로컬 설치형 Sponzey Cabinet의 문서 중심 지식 관리 workflow
- Completed task range: `task078.md`~`task089.md`
- Final release marker: `phase014_completion_evidence=passed`
- Final source fingerprint: `d4d4b54c848b58bbd8e649eb43d398110a8a62969d2610d5c727596655600a03`
- Packaged app fingerprint: `ba7751bf6f402318f8eb930e20ccee5ac205db6223c04121f36af6ad7f28fa0b`
- Requirement evidence: Phase 013의 15개 family와 Phase 014의 `DOD-001`~`DOD-034`가 모두 `Passed`

현재 계획은 문서 첫 줄 제목, durable 저장과 재열기, cursor 이력, 현재/과거 및 과거/과거 diff, 복원 preview와 새 revision 복원, 문서별 첨부 연결, background large diff, 내부 식별자 비노출, 공통 한국어 UI, macOS package clean-profile 실행을 하나의 사용자 workflow로 연결했다. 아래 검증값이 모두 통과했으므로 현재 범위에 대한 추가 태스크는 생성하지 않는다.

### 19.2 Automated Test Evidence

- Phase 014 completion validator의 누락, 중복, failed, stale evidence RED/GREEN fixture: 모두 통과
- 현재 범위 `apps/desktop/tests/*.ts`: 318개 통과, 실패 0개
- `cargo test --workspace --all-targets`: 326개 test binary에서 1,320개 통과, 실패 0개
- background diff usecase operation 관련 테스트: 16개 통과
- native document diff runtime 관련 테스트: 8개 통과
- 최종 release script는 validator, Node suite, Rust all-target test, geometry, 200% 확대, performance, package build, clean-profile journey, current-scope audit와 34개 DoD validator를 순서대로 실행하고 exit code 0으로 종료했다.
- Node와 Rust command receipt, current-scope audit 및 completion matrix는 동일한 final source fingerprint를 기록한다.

### 19.3 UI and Responsive Evidence

- 기준 viewport는 `1440x900`, `1180x800`, `960x720`, `760x640`로 고정했다.
- 7개 route를 4개 viewport에서 총 28회 실행했다.
- 기준 viewport action은 135개이며 manifest gap, horizontal overflow와 clipped action은 모두 0건이다.
- 200% text zoom은 `1440x900`에서 7개 route를 별도로 실행했다.
- 200% 확대 action은 153개이며 manifest gap, horizontal overflow와 clipped action은 모두 0건이다.
- 정확한 viewport gate에서 발견된 Canvas toolbar action clipping은 toolbar wrap, bounded select와 vertical overflow 정책으로 수정하고 실제 브라우저 geometry로 재검증했다.
- 문서 UI의 background diff는 progress, cancel, retry와 terminal result를 제공하며 operation token과 내부 ID를 표시하지 않는다.

### 19.4 Performance Evidence

고정 fixture와 각 200개 sample에서 native query p95, desktop render p95와 25ms IPC allowance를 합산했다.

| Query            | Combined p95 |
| ---------------- | ------------ |
| current document | 25.643ms     |
| history page     | 29.775875ms  |
| search           | 107.97075ms  |
| link overview    | 25.563041ms  |
| local graph      | 34.06225ms   |
| global graph     | 39.643208ms  |
| canvas viewport  | 30.012833ms  |
| asset metadata   | 106.824666ms |

- 최대 p95는 107.97075ms로 사용자-facing 300ms budget 이내다.
- current document는 direct current pointer를 사용하고 history 전체 scan에 의존하지 않는다.
- history, search, graph, Canvas와 asset metadata는 bounded page/projection 경로를 사용한다.
- large diff는 동기 응답 budget을 넘길 때 background operation으로 accepted되고 polling, cancel, expiry와 retry 상태를 명시적으로 처리한다.

### 19.5 Packaged macOS Evidence

- clean local profile: 통과
- 외부 runtime 필수 여부: `false`
- package journey: Home, Document, Graph, Canvas, Assets, Backup/Restore와 Recovery
- package sample count: 200
- package route p95: 14ms
- 실행 action: 107회
- durable readback: 37회
- keyboard-only 문서 작성, 저장, 이력 비교, 복원 취소와 첨부 열기: 통과
- 저장, 재열기, 이력, diff, 복원과 첨부 계약은 package journey와 native/transport/UI 테스트의 결합 증거로 판정한다.
- release report에는 안정적 상태명, count, timing과 fingerprint만 기록하고 문서 원문, 파일명, 절대 경로, asset bytes와 credential을 제외했다.

### 19.6 Architecture and Policy Evidence

- Domain은 외부 framework, 파일시스템, UI와 환경 변수에 의존하지 않는다.
- Usecase는 명시적 input/output과 port를 사용하고 native/Tauri/React 타입을 받지 않는다.
- 파일시스템, process, native invoke와 package 실행은 adapter 또는 release harness 경계에만 있다.
- clean profile 설정은 시작 시 한 번 조립하며 실행 중 환경 재조회나 mutable global config를 추가하지 않았다.
- Product Log, Field Debug Log, Development Log 분리와 민감정보 제외 evidence가 통과했다.
- route, save, diff operation, restore, attachment mutation과 recovery의 복잡한 흐름은 명시적 상태와 terminal failure를 사용한다.
- current-scope audit는 181개 파일을 검사했고 domain/usecase 외부 I/O, runtime environment 재조회·변경, desktop Field Debug 기본 활성화와 release 민감정보 finding이 모두 0건이었다.
- Tidy First 정리와 기능 변경은 task/review slice 단위로 구분했고 89개 completion report를 evidence에 반영했다.

### 19.7 Deferred Scope

다음 항목은 미완성 결함이 아니라 `PROJECT.md`와 `AGENTS.md`가 명시한 `deferred_future`다. 사용자가 명시적으로 범위를 활성화하기 전에는 개발 계획, release gate 또는 기본 UI에 추가하지 않는다.

- Windows와 Linux native 제품 구현 및 인증
- 독립 Web, iOS와 Android 제품 구현
- 서버 호스팅, SaaS와 멀티 사용자
- 실시간 협업, 조직/RBAC UI, SSO/SCIM
- 과금, 관리자 콘솔과 remote server product smoke

### 19.8 Final Definition of Done

- [x] 문서 기능 요구사항 `DOC-001`~`DOC-020`의 구현 또는 명시적 scope 증거가 존재한다.
- [x] UI 요구사항 `UI-001`~`UI-010`의 자동 검증 증거가 존재한다.
- [x] 데스크톱 Node 테스트와 Rust workspace all-target test가 통과한다.
- [x] 4개 기준 viewport와 별도 200% 확대에서 action clipping과 overflow가 0건이다.
- [x] 모든 고정 profile 조회/렌더 p95가 300ms 이내다.
- [x] packaged macOS clean-profile journey가 durable readback으로 완료된다.
- [x] final source fingerprint와 app fingerprint가 release evidence에 기록된다.
- [x] current-source command receipt와 boundary/security audit가 같은 source fingerprint를 기록한다.
- [x] `DOD-001`~`DOD-034`가 누락과 중복 없이 모두 `Passed`다.
- [x] 내부 ID, path, token, Git 용어와 민감 원문을 사용자 UI와 release report에 노출하지 않는다.
- [x] 유예 범위를 현재 완료 판정에 포함하지 않는다.
- [x] 현재 계획의 최종 목표에 도달했으므로 다음 task를 자동 생성하지 않는다.