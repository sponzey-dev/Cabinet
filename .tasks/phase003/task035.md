# Task 035. 첨부 연결 문서 제목 정합성

## 1. Task Purpose
- [x] asset detail이 홈 최근 문서 목록이 아니라 authoritative current document title을 반환하게 한다.
- [x] `.tasks/plan.md`의 `ASSET-014`와 Phase 6 linked document title convergence 목표를 구현한다.
- [x] 문서 첫 줄 제목 변경이 첨부 메뉴의 연결 문서에도 재조회 시 반영되게 한다.

## 2. Current Context
- [x] native asset detail은 linked document ID만 반환하던 기준선을 확인했다.
- [x] UI가 홈 최근 문서 최대 목록으로 제목을 추측해 오래된 실제 문서를 missing으로 오판하는 재현 테스트를 작성했다.
- [x] `LocalDocumentRepository`의 `DocumentTitleReader` batch port와 current metadata 첫 줄 파생 제목을 사용했다.
- [x] asset detail의 linked document 수는 기존 page limit 200으로 bounded다.

## 3. Scope
### Included
- [x] native detail adapter가 bounded linked document title reference DTO를 반환한다.
- [x] TypeScript transport가 reference DTO를 엄격히 검증하고 immutable detail로 변환한다.
- [x] Assets UI가 detail reference를 사용하고 missing 문서는 내부 ID 없이 표시한다.
### Excluded
- [ ] asset association domain record에 문서 제목을 복제 저장하지 않는다.
- [ ] 문서 제목 변경 시 association record를 rewrite하지 않는다.
- [ ] 서버/SaaS 또는 durable asset 검색을 추가하지 않는다.

## 4. Functional Units
### Functional Unit 1. Native title resolution
- [x] association의 document identities를 `DocumentTitleReader.get_current_titles`에 bounded batch로 전달한다.
- [x] 존재하는 current document는 현재 title과 available 상태를 반환한다.
- [x] 삭제된 document는 제목 원문이나 identity를 label로 대체하지 않고 missing 상태를 반환한다.

### Functional Unit 2. Transport contract
- [x] detail DTO의 linked references는 document ID, bounded title과 `available | missing` 상태만 허용한다.
- [x] linked IDs와 references의 순서/identity 불일치를 거부한다.
- [x] path, body, version token과 raw storage metadata를 허용하지 않는다.

### Functional Unit 3. UI convergence
- [x] Assets detail은 native linked references를 사용하고 최근 문서 fallback에 의존하지 않는다.
- [x] available reference는 현재 제목으로 exact document route를 연다.
- [x] missing reference는 `찾을 수 없는 문서`로 표시하고 내부 ID를 visible text에 노출하지 않으며 열기 action을 비활성화한다.

## 5. Architecture Notes
- [x] domain association은 stable identity만 유지한다.
- [x] title I/O는 native infrastructure adapter가 `DocumentTitleReader` port를 통해 수행한다.
- [x] TypeScript transport는 external DTO mapper이며 UI는 safe reference만 소비한다.
- [x] title을 association metadata에 중복 저장하지 않는다.

## 6. Configuration Rules
- [x] 기존 immutable page limit 200을 사용하고 새 설정을 추가하지 않는다.
- [x] 환경 값 재조회와 런타임 설정 변경을 추가하지 않는다.

## 7. Logging Requirements
- [x] Product/Field/Development Log에 document title과 identity를 추가하지 않는다.
- [x] 제목 저장소 오류는 원문 없이 안정적인 `asset_detail.document_titles_unavailable`과 retryable 상태로 반환한다.

## 8. State Machine Requirements
- [x] bounded read query이므로 별도 상태머신을 추가하지 않는다.
- [x] UI detail generation guard가 stale response를 거부하는 기존 계약을 유지한다.

## 9. TDD Plan
- [x] transport가 linked reference를 요구하고 malformed/mismatched DTO를 거부하는 테스트를 먼저 작성했다.
- [x] native runtime이 recent 목록과 무관한 current title을 재시작 뒤 반환하는 테스트를 먼저 작성했다.
- [x] React가 native reference 제목과 missing 비활성 상태를 표시하는 테스트를 먼저 작성했다.
- [x] 최소 구현 후 TypeScript/Rust focused suite와 bundle build를 실행했다.

## 10. Implementation Checklist
- [x] 실패 테스트 네 건을 먼저 작성하고 확인했다.
- [x] native DTO와 title resolution mapper를 구현했다.
- [x] TypeScript detail contract와 validator를 확장했다.
- [x] Assets UI reference source를 detail DTO로 전환했다.
- [x] 관련 테스트와 build를 실행했다.

## 11. Validation Checklist
- [x] 최근 문서에 없는 실제 연결 문서 제목이 표시된다.
- [x] 제목 변경 후 runtime 재시작과 detail 재조회에서 새 제목 `Source`를 표시한다.
- [x] missing 문서의 내부 ID가 visible text에 없고 action이 비활성화된다.
- [x] linked identity mismatch와 unsafe DTO를 transport가 거부한다.
- [x] domain/usecase가 UI 또는 filesystem에 의존하지 않는다.

## 12. Completion Report
- [x] 변경: native asset detail DTO/runtime, TypeScript transport, Assets UI와 관련 fixture/test를 수정했다.
- [x] 검증: desktop asset bundle 생성, 관련 TypeScript 98건과 focused TypeScript 42건, native cross-surface restart 1건이 모두 통과했다.
- [x] title convergence: current title을 association에 복제하지 않고 bounded batch read로 해결하며 missing은 제목/ID 대체 없이 비활성 상태로 표시한다.
- [x] 남은 목표: shared asset unlink가 다른 document/Canvas 참조와 원본을 보존하는지 cross-menu restart로 검증한다.

## 13. Next Task Decision Hook
- [x] Phase 6 완료 기준을 다시 평가했다.
- [x] shared reference unlink 및 cross-menu restart readback을 다음 우선순위로 선택했다.
- [x] `task036.md`를 생성해 즉시 실행한다.

## 14. Stop Conditions
- [ ] title reader port가 현재 runtime과 안전하게 조립될 수 없다.
- [ ] DTO migration이 기존 package compatibility를 깨뜨리며 fallback 정책 결정이 필요하다.
- [ ] Rust/TypeScript 검증 환경이 없다.
