# 작업 004: import publication과 revisioned linker의 동일 authority
Status: Completed

## 목표와 범위
- [x] 파일/inline-image import outer가 object publish 이전부터 metadata/association/readback/Graph·Search handoff까지 common claim을 유지한다.
- [x] staged identity를 publish 전에 reservation 검증하고 inner linker에 동일 lease를 전달해 중첩 취득하지 않는다.
- 제외: startup cleanup/recovery 전체, 다른 current writers, original-delete UI/package.

## 방법 선택
- 현재 순간: import execution은 Root→document guard와 complete old-reference scope를 취득하며 publisher의 read-only 준비/예약 검사/identity 재검증 후 저장한다. inner linker는 같은 guards/baseline을 빌린다. startup recovery는 아직 별도다.
- 대상 언어·실행 단위: Rust import runtime/publisher/explicit-guard linker.
- 지배적 위험: pending 삭제 원본의 bytes/metadata 재등장과 inner nested claim.
- 선택한 방법론·패턴: 실제 journal/claim TDD; staged hash의 read-only preparation과 publish identity 검증, 명시적 borrowed lease 전달.
- 검증 근거·종료 기준: pending same digest/old ref 차단과 독립 asset 허용, root conflict, import replay/conflict/cleanup 및 inline-image/native restart 회귀.

## 검증
- [x] RED: `revision_guarded_import_does_not_republish_reserved_original_digest` exit 101; 예약된 digest를 가져오기가 completed로 publish/link함을 재현.
- [x] GREEN: publication 전에 scoped reservation guard, 동일 lease에서 모든 효과/hand-off; replay의 durable asset도 검사.
- [x] REFACTOR: opaque prepared identity와 explicit borrowed guards, 같은 크기 변경/foreign root/symlink/손상 원본 fail-closed; task-owned Rust formatting과 영향 회귀.
- [x] DOCS: public/module 계약, adapter/native source indexes 및 주요 5개 문서/plan 동기화.
- [x] REVIEW: private staging ownership와 hash 재검증, Root→document, replay/cleanup 및 no nested claim; paths/whitespace PASS.

## 결과
- 변경: read-only prepared staging identity를 authorize한 뒤 정확히 그 identity만 publish. Root/document guards는 metadata/association/Search/Graph까지 유지하며 borrowed linker는 document guard/root/workspace를 검증한다. pending old/new asset과 claim 충돌은 no canonical object/metadata/reference write; 무관한 reservation은 허용.
- 테스트: `cargo test -p cabinet-desktop-shell --test asset_import_operation_runtime_tests revision_guarded_import_does_not_republish --locked --offline` -> FAIL (예상 RED, compile 성공).
- 추가 검증: `cargo test -p cabinet-adapters --test local_content_addressed_asset_publisher_tests --test local_mutate_document_attachments_runtime_tests --locked --offline` 5+13 PASS; native import/attachment/Assets/migration 4 suites 19+13+16+9=57 PASS. prepare API RED, 같은 크기 손상 원본/symlink 기능 RED 후 GREEN. 기존 inline-image, conflict/replay/metadata cleanup/restart 회귀 포함.
- 문서: 주요 5개 문서/plan 및 source indexes 완료; plan 9,841자/98줄, 변경 index의 실제 path와 git diff --check PASS.
- 위험/다음: guard는 private staging의 실제 ownership을 전제로 하며 다른 production staging/recovery writer도 참여해야 한다. task005 startup metadata cleanup 및 이후 current writers/startup projection/나머지 경계와 최신 package는 미완료다.
