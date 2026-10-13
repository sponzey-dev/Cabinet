# Task 061. Attachment-aware authoritative document diff

## 1. Task Purpose
- [x] 문서 revision의 `AttachmentSnapshotState`를 비교해 본문 diff와 독립적인 첨부 추가/제거 결과를 만든다.
- [x] `.tasks/plan.md` Phase 3의 attachment-aware diff 계약을 core usecase 수준에서 완성한다.
- [x] 완료 후 UI/transport가 첨부 전용 revision을 “첨부 파일 변경”으로 표시할 수 있어야 한다.

## 2. Current Context
- [x] sequence body diff, title delta, hunk와 sync limit는 구현돼 있다.
- [x] version record에는 `Known` 또는 `LegacyUnknown` attachment snapshot이 저장된다.
- [x] authoritative compare usecase는 두 record의 body만 diff service에 전달하고 attachment state를 무시한다.
- [x] document attachment mutation은 revision을 남기지만 현재 diff output으로는 그 차이를 설명할 수 없다.

## 3. Scope
### Included
- [x] 외부 I/O 없는 attachment snapshot diff value/service를 추가한다.
- [x] Known-to-Known의 added/removed/unchanged count와 label-at-version을 결정적으로 반환한다.
- [x] 한쪽이라도 LegacyUnknown이면 추정하지 않고 explicit unknown 결과를 반환하도록 authoritative output을 확장한다.
### Excluded
- [x] asset metadata availability batch 조회와 missing object 판정은 후속 adapter/usecase 태스크로 넘긴다.
- [x] Tauri DTO, client-core DTO, React diff section은 후속 태스크로 넘긴다.
- [x] attachment binary 내용 diff는 구현하지 않는다.

## 4. Functional Units
### Functional Unit 1
- [x] 입력은 left/right `AttachmentSnapshotState`, 출력은 `Known { added, removed, unchanged_count } | LegacyUnknown`이다.
- [x] asset identity로 비교하고 결과는 asset identity 기준 결정적 순서를 가진다.
- [x] 같은 asset의 label이 달라지면 removed old + added new 또는 명시적 relabeled 정책 중 하나로 고정한다.
### Functional Unit 2
- [x] authoritative current-to-version과 version-to-version output에 attachment diff를 포함한다.
- [x] body가 같고 attachment만 다른 revision도 complete diff로 반환한다.
- [x] attachment diff는 sync body limit와 독립적으로 계산하되 body가 TooLarge인 결과 계약은 깨뜨리지 않는다.
### Functional Unit 3
- [x] LegacyUnknown을 Known(empty)로 변환하지 않는다.
- [x] duplicate/invalid attachment snapshot은 domain 생성 단계에서 차단된 기존 invariant를 재사용한다.
- [x] raw asset path나 binary 내용은 결과와 로그에 포함하지 않는다.

## 5. Architecture Notes
- [x] attachment set 비교는 domain 또는 외부 I/O 없는 usecase pure service에 둔다.
- [x] authoritative usecase가 VersionRecord port 결과를 조합하며 adapter 타입에 의존하지 않는다.
- [x] asset label enrichment와 availability는 별도 port 뒤의 후속 경계로 남긴다.
- [x] 기존 body diff service와 attachment diff service는 독립적으로 테스트 가능해야 한다.

## 6. Configuration Rules
- [x] 환경 변수/외부 설정 파일을 추가하지 않는다.
- [x] attachment 결과 정렬/label change 정책은 런타임 설정이 아닌 불변 domain 규칙으로 둔다.
- [x] 프로세스 중간 설정 조회나 변경을 추가하지 않는다.

## 7. Logging Requirements
### Product Log
- [x] 정상 diff 로그를 추가하지 않는다.
- [x] asset label, ID, 본문을 기록하지 않는다.
### Field Debug Log
- [x] 추가하지 않는다.
### Development Log
- [x] 테스트 assertion으로 대체하고 production log를 추가하지 않는다.

## 8. State Machine Requirements
- [x] 이 태스크의 순수 비교는 장기 절차가 아니므로 새 상태머신을 추가하지 않는다.
- [x] 결과 completeness는 `Known | LegacyUnknown` 명시적 enum으로 표현한다.

## 9. TDD Plan
- [x] Known added/removed/unchanged와 deterministic ordering 실패 테스트를 먼저 작성한다.
- [x] label change 정책과 empty-to-empty 테스트를 작성한다.
- [x] LegacyUnknown 조합 테스트를 작성한다.
- [x] authoritative attachment-only current/version 및 version/version 테스트를 먼저 실패시킨다.
- [x] 최소 pure diff와 output wiring 후 기존 sequence diff 회귀를 실행한다.

## 10. Implementation Checklist
- [x] 실패 테스트와 RED를 확인한다.
- [x] attachment diff result/value를 구현한다.
- [x] pure compare function/service를 구현한다.
- [x] authoritative output에 attachment result를 추가한다.
- [x] current/version 및 version/version 경계를 연결한다.
- [x] domain/usecase tests, fmt, clippy 범위 검증, diff check를 실행한다.

## 11. Validation Checklist
- [x] Known 추가/제거/유지가 정확하다.
- [x] 순서가 입력 vector 순서와 무관하게 결정적이다.
- [x] label 변경 정책이 테스트로 고정된다.
- [x] LegacyUnknown은 empty로 오인되지 않는다.
- [x] attachment-only revision이 complete output을 만든다.
- [x] 도메인/유스케이스가 filesystem, DB, UI framework에 의존하지 않는다.
- [x] 설정/로그 정책을 위반하지 않는다.

## 12. Completion Report
- [x] 변경 파일과 선택한 label change 정책을 기록한다.
- [x] RED/GREEN 명령과 결과를 기록한다.
- [x] 후속 transport/UI/missing metadata 범위를 기록한다.

- 변경 파일: `attachment_diff.rs`, `authoritative_document_diff.rs`, usecase module export와 두 전용 테스트 파일을 추가/수정했다.
- label 정책: 같은 asset identity의 label 변경은 제거+추가로 부풀리지 않고 `relabeled { before, after }`로 표현한다.
- RED: attachment diff module과 authoritative output accessor가 없어 전용 테스트가 컴파일 실패하는 것을 확인했다.
- GREEN: `cargo test -p cabinet-usecases --test attachment_diff_tests --test authoritative_document_diff_tests --test document_diff_tests` 결과 18개 테스트가 모두 통과했다.
- 품질 검사: `cargo fmt --all`과 `git diff --check`를 통과했다. 패키지 strict clippy는 이번 파일과 무관한 기존 경고 64건 때문에 실패했으며 새 attachment diff 파일을 지목한 경고는 없었다.
- 후속 범위: native DTO/client transport, React diff 표시, asset availability enrichment는 아직 남아 있다.

## 13. Next Task Decision Hook
- [x] plan 최종 목표 달성 여부를 확인한다.
- [x] 미달성이면 native DTO/client transport로 attachment delta를 연결하는 태스크를 생성한다.
- [x] 실제 결과에 따라 다음 태스크를 즉시 실행한다.

## 14. Stop Conditions
- [ ] plan 최종 목표에 도달했다.
- [ ] label change 의미에 데이터 손실 위험이 생긴다.
- [ ] 기존 persisted snapshot 계약과 호환 불가 충돌이 발견된다.
- [ ] 테스트 환경이 없다.
- [ ] AGENTS와 충돌한다.
