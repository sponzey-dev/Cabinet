# Task 046. Authoritative document diff query and history compare UI

## 1. Task Purpose

- [x] Current-to-version과 version-to-version diff를 authoritative immutable records에서 계산한다.
- [x] Desktop Tauri/client transport에 typed diff query를 연결한다.
- [x] 문서 이력에서 현재 문서와 비교하고 hunk를 사용자에게 표시한다.

## 2. Current Context

- [x] Task 045로 current/history/version query가 authoritative command로 전환됐다.
- [x] Sequence diff engine과 hunk/title delta 계약은 core에 구현돼 있다.
- [x] 기존 compare usecase의 current 경로는 legacy current projection을 읽는다.
- [x] History UI에는 복원 미리보기만 있고 명시적 비교 action과 hunk workspace가 없다.

## 3. Scope

### Included

- [x] Pointer와 committed version reader를 사용하는 authoritative diff usecase/runtime을 만든다.
- [x] Client-core/TypeScript transport에 current-to-version diff query와 typed result를 추가한다.
- [x] History panel에 `현재 문서와 비교` action과 diff loading/ready/too-large/failed UI를 추가한다.

### Excluded

- [x] Background diff operation polling은 후속 태스크로 넘긴다.
- [x] Attachment delta와 version-to-version 선택 UI는 후속 태스크로 넘긴다.
- [x] Restore mutation은 변경하지 않는다.

## 4. Functional Units

### Functional Unit 1

- [x] Current pointer가 선택한 version과 대상 immutable record를 직접 읽는다.
- [x] Version pair는 지정된 두 record만 읽고 history를 스캔하지 않는다.
- [x] Complete/TooLarge/Invalid/NotFound/Storage/Corrupted 결과를 stable response로 매핑한다.

### Functional Unit 2

- [x] Diff request는 opaque version token만 전달한다.
- [x] Result는 title delta, added/removed count, bounded hunks와 line coordinates를 반환한다.
- [x] Body line content는 command response에만 존재하고 로그에는 기록하지 않는다.

### Functional Unit 3

- [x] History entry의 compare action이 현재 snapshot과 선택 version을 비교한다.
- [x] UI는 Loading/Ready/TooLarge/Failed 상태를 명시적으로 렌더링한다.
- [x] Ready state는 사용자 version label, change count, semantic added/removed lines를 표시한다.

## 5. Architecture Notes

- [x] Diff 계산은 순수 `DocumentLineDiffService`를 재사용한다.
- [x] Usecase는 pointer/committed-reader ports에만 의존한다.
- [x] Desktop runtime은 filesystem adapter를 composition하고 DTO mapping만 수행한다.
- [x] TypeScript transport는 domain diff를 재계산하지 않는다.
- [x] React component는 typed presentation state만 렌더링한다.
- [x] Internal storage path와 snapshot reference를 노출하지 않는다.

## 6. Configuration Rules

- [x] DiffPolicy는 runtime 생성자에서 명시적으로 주입하거나 검증된 기본값을 사용한다.
- [x] Environment와 외부 설정 파일을 추가하지 않는다.
- [x] Runtime 중간 policy 변경을 금지한다.
- [x] UI에 algorithm threshold를 하드코딩하지 않는다.
- [x] 테스트는 temp root와 deterministic fixture를 사용한다.
- [x] 외부 서비스가 필요하지 않다.

## 7. Logging Requirements

### Product Log

- [x] 정상 diff query 로그를 추가하지 않는다.
- [x] Failure는 stable error code와 retry/repair flags만 반환한다.
- [x] Line text, title, version token 원문을 기록하지 않는다.

### Field Debug Log

- [x] 새 Field Debug Log를 추가하지 않는다.
- [x] 향후 diagnostic은 line/byte/hunk count bucket만 허용한다.
- [x] 원문 payload dump를 금지한다.

### Development Log

- [x] Test assertion으로 hunk mapping을 검증한다.
- [x] Production console output을 추가하지 않는다.
- [x] Fixture body는 test process에만 존재한다.

## 8. State Machine Requirements

- [x] Sync diff usecase는 Complete/TooLarge/failure 결과로 표현하고 별도 상태머신을 만들지 않는다.
- [x] UI diff state는 Idle -> Loading -> Ready | TooLarge | Failed로 제한한다.
- [x] 새 compare request는 이전 Ready/Failed 상태를 Loading으로 대체한다.
- [x] Document generation이 바뀌면 이전 diff state를 폐기한다.
- [x] Background Accepted 상태는 이번 태스크에서 성공으로 위장하지 않는다.
- [x] Restore state와 diff state를 분리한다.

## 9. TDD Plan

- [x] Pointer-selected current와 특정 version만 읽는 usecase 실패 테스트를 먼저 작성한다.
- [x] Version pair, missing, corrupt, TooLarge 테스트를 작성한다.
- [x] Desktop DTO에 storage metadata가 없는 serialization/runtime 테스트를 작성한다.
- [x] TypeScript transport request/result mapping RED를 작성한다.
- [x] React compare action과 semantic hunk rendering RED를 작성한다.
- [x] Entry loading/ready/failure generation contract를 테스트한다.
- [x] Related Rust/TypeScript regressions와 build/check를 실행한다.

## 10. Implementation Checklist

- [x] Usecase tests를 먼저 작성하고 RED를 확인한다.
- [x] Authoritative diff usecase를 최소 구현한다.
- [x] Desktop runtime/command/DTO tests를 먼저 작성한다.
- [x] Tauri command를 등록한다.
- [x] Client-core type과 Tauri transport를 구현한다.
- [x] History presentation state/callback/UI를 구현한다.
- [x] Entry controller flow를 연결한다.
- [x] Targeted tests, regressions, build/check를 통과시킨다.

## 11. Validation Checklist

- [x] Current diff가 pointer-selected record를 사용한다.
- [x] Version pair가 history/current projection을 읽지 않는다.
- [x] Missing/corrupt/too-large가 빈 diff success가 아니다.
- [x] Response는 hunk/coordinates/title delta/count를 보존한다.
- [x] Request/response에 path/snapshot reference가 없다.
- [x] UI에 raw version token이 visible text로 노출되지 않는다.
- [x] Added/removed line이 semantic class와 label을 가진다.
- [x] Document 전환 시 stale diff가 남지 않는다.
- [x] 관련 tests/build/check가 통과한다.

## 12. Completion Report

- [x] Usecase/runtime/transport/UI 변경을 기록한다.
- [x] RED/GREEN 결과를 기록한다.
- [x] Direct record read와 no-history-scan evidence를 기록한다.
- [x] DTO leakage 검증을 기록한다.
- [x] UI rendering evidence를 기록한다.
- [x] 실행한 tests/build/check를 기록한다.
- [x] Background/attachment/version-pair UI 잔여를 기록한다.

### 완료 결과

- `CompareAuthoritativeDocumentRevisionsUsecase`를 추가하고 current-to-version은 current pointer 1회와 지정 committed record 2개만, version pair는 pointer 없이 지정 record 2개만 읽도록 고정했다.
- `DesktopDocumentDiffRuntime`과 `execute_desktop_document_diff` Tauri command를 추가했다. DTO는 `complete/too_large`, title delta, bounded hunk, line coordinate만 직렬화하며 path와 snapshot reference를 포함하지 않는다.
- client-core에 typed `DocumentDiffQuery/DocumentDiffView`와 `compareDocumentVersions`를 추가하고 전용 Tauri transport를 composite transport에 연결했다.
- History entry에 `현재 문서와 비교` action을 추가하고 중앙 작업면을 `mode-compare`로 전환해 Loading/Ready/TooLarge/Failed, 제목 변화, 추가/삭제 수, semantic hunk를 표시한다.
- opaque version token은 command/data attribute에만 사용하며 visible UI에는 `버전 N` label만 표시한다. 문서 generation 또는 target이 바뀐 stale response는 폐기한다.
- RED: authoritative usecase module 부재, desktop runtime 부재, client method/transport 부재, compare UI/entry 연결 부재를 각각 실패 테스트로 확인했다.
- GREEN: authoritative usecase 4개, desktop diff runtime 4개, 관련 TypeScript 18개 및 중앙 compare UI 10개 테스트가 통과했다.
- 회귀 검증에서 기존 diff/query/mutation 테스트, desktop asset build, Tauri binary check, rustfmt check, `git diff --check`가 통과했다.
- 잔여 범위는 attachment delta, background diff polling/virtualization, version 두 개 직접 선택 UI, authoritative restore mutation이다.

## 13. Next Task Decision Hook

- [x] `.tasks/plan.md` 최종 목표 도달 여부를 확인한다.
- [x] 미달성이면 restore authoritative mutation과 attachment-aware history 중 우선순위를 평가한다.
- [x] Task 046 실제 결과 기준 다음 기능 2~3개를 선택한다.
- [x] `AGENTS.md`와 충돌하지 않는지 확인한다.
- [x] 다음 번호 task를 생성하고 즉시 실행한다.

## 14. Stop Conditions

- [ ] `.tasks/plan.md` 최종 목표에 도달했다.
- [ ] Diff engine 계약이 UI 요구를 표현할 수 없다.
- [ ] 사용자 변경을 되돌려야 한다.
- [ ] 외부 권한/비밀값이 필요하다.
- [ ] 테스트 환경이 없어 검증할 수 없다.
- [ ] `AGENTS.md`와 충돌한다.
