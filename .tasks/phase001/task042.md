# Task 042. Authoritative desktop current and history query boundary

## 1. Task Purpose

- [x] task041 mutation이 기록한 권위 version/current 저장소를 읽는 별도 desktop query command를 제공한다.
- [x] `.tasks/plan.md`의 현재 조회와 이력 조회 분리, cursor pagination, 내부 저장 경계 비노출 목표에 기여한다.
- [x] 완료 후 React 전환이 저장 직후 current/history/version을 같은 revision source에서 읽을 수 있어야 한다.

## 2. Current Context

- [x] task041은 `document-versions`, `document-current-pointers`, `authoring-current`에 create/update 결과를 기록한다.
- [x] 기존 desktop authoring query는 `authoring-versions`, `authoring-current-version`을 읽어 새 mutation 이력을 볼 수 없다.
- [x] 기존 command는 현재 UI 회귀를 위해 유지해야 하며 새 query는 독립적으로 리뷰 가능해야 한다.
- [x] legacy root migration과 restore mutation은 이 태스크 범위를 넘는다.

## 3. Scope

### Included

- [x] current document query를 권위 pointer와 immutable version record 조합으로 제공한다.
- [x] cursor 기반 history query를 권위 version store에서 제공한다.
- [x] 특정 version body query를 권위 version store에서 제공하고 Tauri command로 등록한다.

### Excluded

- [ ] React transport/controller 전환은 후속 태스크로 넘긴다.
- [ ] legacy `authoring-versions` 데이터 migration은 별도 태스크로 넘긴다.
- [ ] diff, restore preview/apply와 attachment mutation은 다루지 않는다.

## 4. Functional Units

이번 태스크는 기능 3개 단위로만 구성한다.

### Functional Unit 1

- [x] `current` 입력은 workspace/document token만 받고 authoritative pointer가 선택한 immutable record를 읽는다.
- [x] 성공 출력은 제목, 본문, current opaque version token만 포함한다.
- [x] pointer 또는 record가 없으면 NotFound, pointer/record가 손상되면 CorruptedData로 구분한다.
- [x] 파일 path와 snapshot reference를 출력하지 않는다.

### Functional Unit 2

- [x] `history` 입력은 workspace/document, optional opaque cursor, bounded limit를 받는다.
- [x] 출력은 revision number, author, summary, created time, opaque version token과 next cursor를 반환한다.
- [x] cursor/limit 오류와 저장소 실패를 stable error code로 구분한다.
- [x] history는 version snapshot body 전체를 응답하지 않는다.

### Functional Unit 3

- [x] `version` 입력은 workspace/document/version token을 받는다.
- [x] 성공 출력은 선택 version의 body와 revision label 정보를 반환한다.
- [x] 다른 document에 속한 version 또는 없는 version을 NotFound로 반환한다.
- [x] Tauri command 등록과 camelCase serialization을 검증한다.

## 5. Architecture Notes

- [x] desktop adapter는 DTO mapping과 command dispatch만 담당한다.
- [x] current/version은 새 권위 query usecase가 pointer/record-reader port를 소비하고 history는 기존 usecase가 VersionStore port를 소비한다.
- [x] concrete local stores는 composition root에서 app-data root와 body policy로 한 번 조립한다.
- [x] current query와 history query를 같은 enum command에 두되 내부 실행 branch와 저장소 호출은 분리한다.
- [x] filesystem 접근은 local adapter에만 남긴다.
- [x] 환경 조회, 전역 singleton, client-side token parsing을 추가하지 않는다.

## 6. Configuration Rules

- [x] app-data root와 body max는 bootstrap 입력만 사용한다.
- [x] query 실행 중 환경 변수나 외부 설정 파일을 읽지 않는다.
- [x] history limit은 명시적 request와 내부 상한으로 검증한다.
- [x] 설정 객체를 mutable global로 저장하지 않는다.
- [x] 테스트는 temp root와 명시적 body policy를 사용한다.
- [x] 외부 DB, 검색 서버, Git CLI를 요구하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] 정상 current/history/version 조회 로그는 추가하지 않는다.
- [x] 응답과 오류에 문서 본문, 제목 원문, path, snapshot reference를 로그로 기록하지 않는다.
- [x] stable error code만 command response에 포함한다.

### Field Debug Log

- [x] 이 태스크에서 Field Debug Log를 추가하지 않는다.
- [x] 향후 slow query는 masked scope, count, duration만 허용한다.
- [x] raw request/response dump를 금지한다.
- [x] 기본 비활성 정책을 유지한다.

### Development Log

- [x] durable readback과 serialization assertion을 테스트 증거로 사용한다.
- [x] print 기반 검증을 추가하지 않는다.
- [x] production 기본 경로에 개발 로그를 넣지 않는다.

## 8. State Machine Requirements

- [x] read-only 단일 query는 별도 장기 상태머신이 필요하지 않음을 기록한다.
- [x] command 결과는 `Success`, `NotFound`, `InvalidInput`, `StorageUnavailable`, `CorruptedData`로 명시한다.
- [x] pointer가 선택한 record를 직접 읽어 projection mismatch를 성공으로 숨기지 않는다.
- [x] query는 저장소를 변경하지 않는다.
- [x] stale async UI generation 처리는 후속 controller 태스크로 넘긴다.
- [x] query failure는 partial success로 반환하지 않는다.

## 9. TDD Plan

- [x] 새 query DTO/runtime 부재 compile RED 테스트를 먼저 작성한다.
- [x] create/update 후 current readback이 동일 version/body/title을 반환하는 테스트를 작성한다.
- [x] 3개 revision history pagination과 next cursor를 테스트한다.
- [x] 특정 version body 조회와 cross-document/missing version 실패를 테스트한다.
- [x] pointer 선택 record 손상 error mapping을 테스트한다.
- [x] 실제 local adapters를 사용하고 외부 I/O는 temp root로 제한한다.
- [x] response에 path/snapshot reference가 없는 serialization 테스트를 작성한다.
- [x] Tauri registration source contract를 테스트한다.
- [x] rustfmt, binary check, targeted/regression tests를 실행한다.
- [x] 기존 authoring runtime 회귀를 유지한다.

## 10. Implementation Checklist

- [x] desktop integration test를 먼저 작성한다.
- [x] RED 실패 원인을 확인한다.
- [x] query request/response DTO와 stable error mapping을 구현한다.
- [x] authoritative current/history/version runtime을 구현한다.
- [x] pointer가 선택한 immutable record 직접 조회를 구현한다.
- [x] bounded cursor history mapping을 구현한다.
- [x] Tauri command와 managed runtime을 등록한다.
- [x] targeted tests를 통과시킨다.
- [x] 기존 desktop authoring 회귀와 binary check를 실행한다.
- [x] completion evidence를 기록한다.

## 11. Validation Checklist

- [x] current와 history query path가 분리되어 있다.
- [x] current query가 history 전체 scan을 수행하지 않는다.
- [x] history는 cursor와 bounded limit을 사용한다.
- [x] current/history/version이 `document-versions` 권위 저장소와 연결된다.
- [x] response에 path와 snapshot reference가 없다.
- [x] 제목은 immutable body의 첫 Markdown line에서 domain 규칙으로 파생된다.
- [x] pointer가 선택하지 않은 record를 current로 반환하지 않는다.
- [x] command 중간 환경 조회가 없다.
- [x] temp local adapter로 검증 가능하다.
- [x] 관련 테스트와 formatting 검사가 모두 통과한다.

## 12. Completion Report

- [x] `GetAuthoritativeDocumentRevisionUsecase`, `DesktopDocumentQueryRuntime`, `execute_desktop_document_query`로 pointer-selected current와 별도 cursor history/version query를 연결했다.
- [x] `crates/cabinet-usecases/src/authoritative_document_query.rs`, usecase export, desktop lib/main, `document_query_runtime_tests.rs`를 생성 또는 수정했다.
- [x] compile RED 후 query 4 GREEN, desktop authoring/mutation 16 GREEN, adapter version/create/update 24 GREEN을 확인했다.
- [x] create와 두 update 후 current revision 2, 과거 revision 1 body, 3 revision의 2-page cursor 결과를 durable readback으로 검증했다.
- [x] serialized query data에 path/snapshotRef가 없고 손상 record는 data 없이 `DOCUMENT_QUERY_CORRUPTED_DATA`임을 검증했다.
- [x] desktop binary check, rustfmt check, diff check가 통과했다. legacy roots migration과 React transport 전환은 남았다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표에 아직 도달하지 않았음을 확인했다.
- [x] legacy authoring roots의 무손실 migration이 React 전환보다 먼저 필요함을 확인했다.
- [x] legacy current pointer/history를 새 권위 store로 옮기는 태스크를 다음으로 선택했다.
- [x] migration 완료 전 TS mutation/query transport를 전환하지 않기로 결정했다.
- [x] 다음 범위를 migration plan/execute/verify 3개 단위로 제한한다.
- [x] TDD와 `AGENTS.md` 경계를 확인했다.
- [x] 다음 파일명을 `task043.md`로 결정했다.
- [x] 현재 태스크 완료 후에만 다음 태스크를 생성한다.
- [x] 생성 즉시 다음 태스크를 실행한다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] query가 client-generated storage identity를 요구하면 중지한다.
- [ ] query가 current/history 전체 scan을 요구하면 중지한다.
- [ ] legacy 데이터를 덮어써야 하면 중지한다.
- [ ] 사용자 변경을 되돌려야 하면 중지한다.
- [ ] `AGENTS.md`와 충돌하면 중지한다.
- [ ] 외부 권한, 비밀값 또는 범위 밖 플랫폼 결정이 필요하면 중지한다.
