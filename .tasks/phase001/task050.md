# Task 050. Revision-tagged attachment projection contract

## 1. Task Purpose

- [x] Authoritative document version의 attachment snapshot을 current association projection으로 전달하는 명시적 port 계약을 정의한다.
- [x] Projection 요청에 workspace/document/revision/정렬된 전체 attachment 집합을 포함해 adapter가 정확한 replace와 idempotency를 구현할 수 있게 한다.
- [x] `LegacyUnknown`을 빈 attachment 집합으로 projection하지 않는 usecase 규칙을 고정한다.

## 2. Current Context

- [x] Task 049는 attachment revision과 current document projection을 durable local runtime에 연결했다.
- [x] 기존 association catalog는 개별 link/unlink만 제공하고 어떤 document revision을 반영했는지 기록하지 않는다.
- [x] Primary commit 뒤 association projection이 실패하면 authoritative snapshot과 사용자 첨부 목록이 어긋날 수 있다.
- [x] Exact replacement와 revision marker의 concrete filesystem 구현은 port/usecase 계약 뒤에 수행해야 한다.

## 3. Scope

### Included

- [x] Revision-tagged full-set attachment projection request/outcome/error port를 정의한다.
- [x] Authoritative `VersionRecord`를 검증하고 Known snapshot만 projection writer에 전달하는 usecase를 정의한다.
- [x] Applied/AlreadyCurrent/LegacyPreserved와 conflict/storage/corruption mapping을 단위 테스트한다.

### Excluded

- [x] Durable filesystem replace, marker serializer, failure injection은 후속 adapter 태스크로 넘긴다.
- [x] Local mutation runtime 연결과 startup repair는 후속 태스크로 넘긴다.
- [x] Asset object 존재 검증과 UI는 다루지 않는다.

## 4. Functional Units

### Functional Unit 1

- [x] Projection request는 workspace ID, document ID, revision number, 정렬된 `AssetReference` 전체 집합을 가진다.
- [x] Writer는 `Applied`와 `AlreadyCurrent`를 구분하고 conflict/storage/corruption을 typed error로 반환한다.
- [x] Partial delta가 아니라 full desired state를 전달해 adapter 재시도가 멱등 가능하게 한다.

### Functional Unit 2

- [x] Usecase는 input workspace와 record identity/revision을 검증한다.
- [x] Known snapshot은 writer에 정확히 한 번 전달하고 결과를 typed output으로 mapping한다.
- [x] LegacyUnknown은 writer를 호출하지 않고 `LegacyPreserved`로 반환한다.

## 5. Architecture Notes

- [x] Port는 infrastructure schema를 노출하지 않는다.
- [x] Usecase는 concrete catalog/filesystem에 의존하지 않는다.
- [x] Domain snapshot을 projection request로 mapping하는 책임은 usecase에 둔다.
- [x] Exact filesystem write와 marker 저장은 adapter 책임으로 둔다.
- [x] UI와 Tauri type을 사용하지 않는다.
- [x] Dependency direction은 adapter -> port <- usecase를 유지한다.

## 6. Configuration Rules

- [x] 환경 변수와 외부 설정 파일을 추가하지 않는다.
- [x] Projection writer는 명시적 인자로 주입한다.
- [x] Runtime 중 설정 변경이나 전역 singleton을 추가하지 않는다.
- [x] Attachment limit은 이 태스크에서 임의 설정으로 도입하지 않는다.
- [x] 테스트는 in-memory fake writer만 사용한다.
- [x] 외부 서비스가 필요하지 않다.

## 7. Logging Requirements

### Product Log

- [x] Usecase 내부 로그를 추가하지 않는다.
- [x] 후속 runtime이 revision/result/error code만 기록할 수 있게 typed output을 제공한다.
- [x] Asset label/ID와 문서 제목/body를 로그 필드로 만들지 않는다.

### Field Debug Log

- [x] 새 Field Debug Log를 추가하지 않는다.
- [x] 향후 진단에는 desired/current count와 masked scope만 허용한다.

### Development Log

- [x] Fake writer call assertion으로 mapping을 검증한다.
- [x] Console output을 테스트 증거로 사용하지 않는다.

## 8. State Machine Requirements

- [x] Projection 결과를 Applied/AlreadyCurrent/LegacyPreserved로 명시한다.
- [x] Conflict/StorageUnavailable/CorruptedState를 성공으로 위장하지 않는다.
- [x] Full-set request는 같은 revision/내용으로 재호출해도 같은 결과를 낼 수 있어야 한다.
- [x] Partial write state 관리는 후속 concrete adapter 상태머신에서 정의한다.
- [x] Boolean flag 조합을 추가하지 않는다.
- [x] Writer 호출은 authoritative record 검증 뒤에만 수행한다.

## 9. TDD Plan

- [x] 존재하지 않는 port/usecase를 참조하는 RED를 먼저 작성한다.
- [x] Known snapshot의 identity/revision/reference mapping test를 작성한다.
- [x] AlreadyCurrent mapping test를 작성한다.
- [x] LegacyUnknown writer 비호출 test를 작성한다.
- [x] Record identity/revision 누락과 writer error mapping test를 작성한다.
- [x] Attachment snapshot/domain 회귀를 실행한다.

## 10. Implementation Checklist

- [x] Port contract test와 usecase test를 먼저 추가한다.
- [x] Projection request/outcome/error/trait를 정의하고 export한다.
- [x] Usecase input/output/error를 정의한다.
- [x] Identity/revision validation과 Known/LegacyUnknown 분기를 구현한다.
- [x] Writer outcome/error mapping을 구현한다.
- [x] Module export와 stable error code를 추가한다.
- [x] Targeted/regression/format checks를 실행한다.

## 11. Validation Checklist

- [x] Known snapshot 전체 집합과 revision이 손실 없이 writer에 전달된다.
- [x] Empty Known은 명시적 empty replacement request가 된다.
- [x] LegacyUnknown은 empty replacement로 변환되지 않는다.
- [x] Identity mismatch와 revision 누락이 writer 호출 전에 거부된다.
- [x] Writer conflict/storage/corruption이 구분된다.
- [x] External I/O는 port 뒤에 있다.
- [x] Environment를 읽거나 변경하지 않는다.
- [x] 사용자-facing 내부 ID 노출을 추가하지 않는다.

## 12. Completion Report

- [x] `current_document_attachment_projection.rs` port와 `project_current_document_attachments.rs` usecase를 추가하고 각 crate module에서 export했다.
- [x] 존재하지 않는 port/usecase import의 RED를 확인한 뒤 typed full-set request, writer outcome/error, record mapper를 최소 구현해 usecase test 5개와 port contract test 2개를 GREEN으로 전환했다.
- [x] Known snapshot은 revision number와 정렬된 전체 reference 집합으로 전달되고 Known empty도 명시적인 empty replacement가 됨을 검증했다.
- [x] LegacyUnknown은 `LegacyPreserved`로 반환되고 writer가 호출되지 않아 기존 association을 빈 목록으로 오인해 삭제하지 않음을 검증했다.
- [x] Document identity mismatch/revision 누락은 writer 전에 `CorruptedRecord`, writer conflict/storage/corruption은 각각 stable error로 mapping됨을 검증했다.
- [x] attachment mutation/snapshot 회귀, `cargo check -p cabinet-usecases`, format/diff check가 통과했다.
- [x] 후속 태스크는 이 full-set request를 revision marker와 함께 durable하게 적용하고 실패 후 같은 request 재호출로 수렴하는 local adapter를 구현한다.

## 13. Next Task Decision Hook

- [x] `.tasks/plan.md` 최종 목표 도달 여부를 확인한다.
- [x] 미달성이면 revision marker를 가진 durable exact-replace adapter를 최우선으로 평가한다.
- [x] Task 050 실제 결과 기준 다음 기능 2~3개만 선택한다.
- [x] `AGENTS.md`와 충돌하지 않는지 확인한다.
- [x] 다음 번호 task를 생성하고 즉시 실행한다.

## 14. Stop Conditions

- [ ] `.tasks/plan.md` 최종 목표에 도달했다.
- [ ] Full-set projection port로 데이터 손실 없이 계약을 표현할 수 없다.
- [ ] 사용자 변경을 되돌려야 한다.
- [ ] 외부 권한 또는 비밀값이 필요하다.
- [ ] 테스트 환경이 없어 검증할 수 없다.
- [ ] `AGENTS.md`와 충돌한다.
