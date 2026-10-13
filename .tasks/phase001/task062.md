# Task 062. Attachment diff native and client contract

## 1. Task Purpose
- [x] Task 061의 authoritative attachment diff를 macOS native command와 client-core 경계까지 전달한다.
- [x] `.tasks/plan.md` Phase 3의 attachment-aware diff와 내부 식별자 비노출 목표에 기여한다.
- [x] 완료 후 React 계층은 파일 경로나 asset ID 없이 첨부 변경 의미를 표시할 수 있어야 한다.

## 2. Current Context
- [x] authoritative usecase는 `Known` 또는 `LegacyUnknown` attachment diff를 본문 크기 제한과 독립적으로 반환한다.
- [x] native DTO와 TypeScript `DocumentDiffView`는 본문 hunk와 제목 변경만 전달한다.
- [x] 현재 transport는 새 필드를 검증하지 않아 첨부 전용 revision을 설명할 수 없다.
- [x] Task 061의 core 테스트 18개가 통과했으며 package strict clippy에는 기존 경고 64건이 있다.

## 3. Scope
### Included
- [x] native diff DTO에 label 기반 attachment delta를 추가하고 `LegacyUnknown`을 명시한다.
- [x] client-core `DocumentDiffView`에 동일한 discriminated contract를 추가한다.
- [x] Tauri transport가 complete와 too-large 모두에서 필드를 엄격히 검증하고 매핑한다.
### Excluded
- [x] React 렌더링과 이력 선택 UX는 후속 태스크로 넘긴다.
- [x] asset existence/preview availability 조회는 후속 enrichment 태스크로 넘긴다.
- [x] attachment binary 비교와 raw path/asset ID 공개는 다루지 않는다.

## 4. Functional Units
### Functional Unit 1
- [x] 입력은 authoritative `AttachmentDiff`, 출력은 serializable native `known | legacy_unknown` DTO다.
- [x] Known은 added/removed label, relabeled before/after label, unchanged count를 반환한다.
- [x] 출력 JSON에 asset ID, snapshot ref, 파일시스템 경로가 없어야 한다.
### Functional Unit 2
- [x] client-core는 `Known`과 `LegacyUnknown`을 구분하는 읽기 전용 view type을 제공한다.
- [x] body가 TooLarge여도 attachment diff를 잃지 않는다.
- [x] 기존 diff command input과 stable error 계약은 변경하지 않는다.
### Functional Unit 3
- [x] transport validator는 누락, 음수 count, 잘못된 relabel shape를 bridge failure로 거부한다.
- [x] complete와 too-large 응답 모두 동일한 attachment contract를 매핑한다.
- [x] 사용자 표시용 label 외 원문 본문이나 내부 식별자를 새로 전달하지 않는다.

## 5. Architecture Notes
- [x] usecase result에서 native DTO로의 변환은 Tauri adapter에 둔다.
- [x] client-core는 UI 프레임워크와 Tauri 타입에 의존하지 않는 presentation contract만 가진다.
- [x] transport는 snake/camel native wire representation을 client-core view로 매핑한다.
- [x] 의존성은 desktop adapter -> client-core/usecase 방향을 유지한다.
- [x] 외부 I/O, 환경 조회, 전역 mutable state를 추가하지 않는다.

## 6. Configuration Rules
- [x] 외부 설정과 환경 변수를 추가하지 않는다.
- [x] wire mapping 규칙은 불변 코드 계약으로 둔다.
- [x] 시작 이후 설정 재조회나 런타임 변경을 추가하지 않는다.

## 7. Logging Requirements
### Product Log
- [x] 정상 diff 결과 로그를 추가하지 않고 label/본문/ID를 기록하지 않는다.
### Field Debug Log
- [x] 추가하지 않는다.
### Development Log
- [x] wire shape 검증은 테스트 assertion으로 수행하고 production log를 추가하지 않는다.

## 8. State Machine Requirements
- [x] 장기 절차가 아니므로 새 상태머신을 만들지 않는다.
- [x] attachment completeness는 `Known | LegacyUnknown` discriminated union으로 명시한다.

## 9. TDD Plan
- [x] native runtime serialization의 Known, LegacyUnknown, TooLarge 보존 테스트를 먼저 실패시킨다.
- [x] client-core type fixture와 transport 정상/오류 shape 테스트를 먼저 실패시킨다.
- [x] 최소 DTO와 mapper를 구현한다.
- [x] 기존 본문 diff 및 transport 회귀 테스트를 실행한다.

## 10. Implementation Checklist
- [x] 테스트 파일을 먼저 수정하고 RED를 확인한다.
- [x] native attachment diff DTO와 authoritative output wiring을 구현한다.
- [x] client-core attachment diff view contract를 구현한다.
- [x] Tauri transport mapper와 validator를 구현한다.
- [x] Rust/TypeScript focused tests, format, diff check를 실행한다.

## 11. Validation Checklist
- [x] added/removed/relabeled/unchanged가 native와 client에서 보존된다.
- [x] LegacyUnknown은 Known empty로 오인되지 않는다.
- [x] TooLarge에도 attachment diff가 포함된다.
- [x] malformed attachment payload가 bridge failure가 된다.
- [x] wire JSON에 asset ID, snapshot ref, path가 없다.
- [x] 환경/로그/계층 규칙을 위반하지 않는다.

## 12. Completion Report
- [x] 변경 파일과 wire contract를 기록한다.
- [x] RED/GREEN 명령과 결과를 기록한다.
- [x] 남은 React/enrichment 범위를 기록한다.

- native contract는 `attachmentDiff.kind`를 `known | legacy_unknown`으로 구분하고 Known에 `added/removed` label, `relabeled.beforeLabel/afterLabel`, `unchangedCount`만 포함한다.
- client-core는 이를 `Known | LegacyUnknown` discriminated view로 노출하며 Tauri validator는 누락/잘못된 배열/count/relabel shape를 거부한다.
- RED: Rust DTO의 `attachment_diff` 부재로 컴파일 실패했고 TypeScript transport의 결과 누락으로 2개 테스트가 실패했다.
- GREEN: native runtime 5개, transport/client 4개 테스트가 모두 통과했고 desktop asset build와 `git diff --check`도 통과했다.
- mapper JSON 검증으로 asset ID, snapshot ref와 path가 새 wire payload에 포함되지 않음을 확인했다.
- 남은 범위는 React diff 영역 표시, legacy 안내, attachment availability enrichment다.

## 13. Next Task Decision Hook
- [x] plan 최종 목표 달성 여부를 확인한다.
- [x] 미달성이면 diff UI에 attachment delta와 legacy 안내를 연결하는 다음 태스크를 만든다.
- [x] 실제 결과를 기준으로 다음 태스크를 즉시 실행한다.

## 14. Stop Conditions
- [ ] plan 최종 목표에 도달했다.
- [ ] wire contract가 내부 식별자 노출 없이 표현 불가능하다.
- [ ] native/client 호환성 충돌이 발견된다.
- [ ] 테스트 환경이 없다.
- [ ] AGENTS와 충돌한다.
