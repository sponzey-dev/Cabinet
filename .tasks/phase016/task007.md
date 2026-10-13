# 작업 007: 첨부 import와 durable association
Status: Completed

## 목표와 범위
- [x] synthetic local file 선택→검증→staging→원본 저장→문서 association 성공 흐름이 명확한 결과를 반환한다.
- [x] 등록된 asset identity, metadata, object bytes와 문서 연결은 분리 보관되고 runtime/process reopen 뒤 함께 읽힌다.
- [x] import operation 재시도가 asset이나 association을 중복 생성하지 않는다.
- 제외: 실제 사용자 파일·app-data, Canvas unlink/failure matrix(후속 task), UI 시각 변경, OCR/import 기능 확대.

## 방법 선택
- 현재 순간: Phase 1/2 문서·복원 기능 계획이 같은 current-source receipt package까지 통과했다. Phase 3는 asset 원본·metadata·association을 분리한 첨부 lifecycle이며 synthetic source와 profile만 사용한다.
- 대상 언어·실행 단위: desktop asset selection/import runtime, asset storage/metadata/association adapters와 Rust tests; 필요한 desktop controller/transport tests.
- 지배적 위험: 파일 선택/validation/store 도중 실패가 orphan metadata나 partial document association을 남기거나 같은 operation replay가 원본을 중복 저장하는 것.
- 선택한 방법론·패턴: TDD. 성공 readback과 duplicate-operation/failure boundary tests를 먼저 실행하고 실제 gap만 최소 수정한다.
- 검증 근거·종료 기준: exact synthetic bytes, bounded metadata, stable asset identity, one document association, current version linkage and restart readback; repeated operation remains idempotent.

## 검증
- [x] BASELINE: asset selection/import/association/attachment runtime과 controller tests를 current source에서 실행했다.
- [x] RED: 동일 attachment operation ID를 두 번째 import 명령에 재사용하는 테스트가 asset-import operation ID 불일치(새 asset 생성)를 재현했다.
- [x] GREEN: attachment operation ID를 durable import ID로 사용하고 published asset ID를 operation record에 저장해 완료 결과를 replay한다. Schema 2 write와 schema 1 read 호환을 유지했다.
- [x] REFACTOR: Tidy First 정리는 필요하지 않았다. operation result 저장을 도메인→usecase→adapter 경계 안에 추가했다.
- [x] DOCS: domain/usecase/adapter/desktop source indexes를 동기화했다. Phase 3 overall product status는 해당 phase 완료 전까지 유지한다.
- [x] REVIEW: 임시 fixture, synthetic bytes, 다른 user data/Keychain 미사용, restart asset-result readback, 단일 추가 revision/association 및 `git diff --check`를 확인했다.

## 결과
- 변경: revision-guarded import가 attachment operation ID를 stable import ID로 사용한다. 완료된 asset ID는 import lifecycle operation과 함께 durable하게 저장되고 재시도 결과로 반환된다. 이전 schema 1 operation은 읽고 schema 2로 신규 기록한다.
- 테스트: `asset_import_operation_runtime_tests` 11/11, selection 2/2, attachment mutation 7/7, shared attachment/restore/backup E2E 1/1, import-operation adapter 5/5, source 5/5, association catalog 5/5, usecase import 6/6, staging 3/3, recovery 2/2, attachment transport/presenter/library TypeScript 26/26. `cargo check -p cabinet-desktop-shell --locked --offline --all-targets` 통과.
- 문서: domain/usecase/adapter/desktop `source.md` 인덱스와 이 작업 기록을 갱신했다. Phase 3의 최종 package receipt는 아직 만들지 않았고 이 task 완료 근거로 주장하지 않는다.
- 위험/다음: 기존 공유 asset 연결/해제가 다른 문서와 Canvas reference 및 원본을 보존하는지 `task008`에서 재시작 후 검증한다. 취소·부분 실패/recovery matrix도 별도 후속 task로 남긴다.
