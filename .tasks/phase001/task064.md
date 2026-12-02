# Task 064. Batch attachment availability resolution contract

## 1. Task Purpose
- [x] attachment diff의 각 historical reference가 실제 로컬 object로 사용 가능한지 batch로 해석하는 port와 usecase를 만든다.
- [x] `.tasks/plan.md` Phase 3의 missing object와 N+1 방지 계약에 기여한다.
- [x] 완료 후 native adapter는 파일시스템 세부사항 없이 attachment diff에 availability를 결합할 수 있어야 한다.

## 2. Current Context
- [x] attachment diff는 historical label과 내부 asset identity를 정확히 보존한다.
- [x] UI/native 계약은 identity를 숨기고 label만 표시하지만 availability는 포함하지 않는다.
- [x] metadata/object 저장소 경계는 존재하나 diff 전용 batch resolver port는 없다.
- [x] Task 063 focused test 16개와 geometry 35 run/gap 0이 통과했다.

## 3. Scope
### Included
- [x] 소비 usecase 가까이에 batch asset availability port와 typed result/error를 정의한다.
- [x] Known attachment diff의 고유 asset identity를 한 번의 batch 호출로 조회하고 원래 delta에 결합한다.
- [x] 누락/중복/예상 밖 resolver 결과와 LegacyUnknown/empty 입력 규칙을 테스트한다.
### Excluded
- [x] local filesystem resolver adapter와 Tauri wiring은 후속 태스크로 넘긴다.
- [x] React UI와 wire DTO 변경은 후속 태스크로 넘긴다.
- [x] bytes hash 재검증이나 자동 복구는 다루지 않는다.

## 4. Functional Units
### Functional Unit 1
- [x] port 입력은 workspace와 결정적으로 정렬된 고유 asset ID 목록이다.
- [x] port 출력은 각 ID의 `Available | Missing` 상태이며 순서에 의존하지 않는다.
- [x] 저장소 장애와 손상 결과를 typed error로 구분한다.
### Functional Unit 2
- [x] usecase 입력은 workspace와 `AttachmentDiff`, 출력은 availability가 결합된 Known 또는 LegacyUnknown이다.
- [x] added/removed/relabelled가 같은 identity를 공유해도 한 번만 조회한다.
- [x] historical label과 deterministic delta 순서를 보존한다.
### Functional Unit 3
- [x] LegacyUnknown과 Known empty는 resolver를 호출하지 않는다.
- [x] 결과 누락, 중복, 요청하지 않은 ID는 corrupted-data failure로 처리한다.
- [x] 외부 I/O는 port 구현 뒤에만 남고 usecase는 concrete filesystem을 import하지 않는다.

## 5. Architecture Notes
- [x] port는 `cabinet-ports`, orchestration과 presentation-neutral result는 `cabinet-usecases`에 둔다.
- [x] domain 타입은 filesystem path나 metadata schema를 알지 않는다.
- [x] native/React 타입은 이번 태스크에서 usecase에 역의존하지 않는다.
- [x] mapper가 raw asset ID를 사용자 surface에 노출하지 않도록 후속 adapter 경계를 유지한다.

## 6. Configuration Rules
- [x] 환경 변수와 외부 설정을 추가하지 않는다.
- [x] batch 최대 크기는 후속 composition policy에서 주입하며 이번 core contract에 숨겨진 전역값을 넣지 않는다.
- [x] 런타임 중 설정을 재조회하거나 변경하지 않는다.

## 7. Logging Requirements
### Product Log
- [x] 정상 availability 조회 로그를 추가하지 않는다.
### Field Debug Log
- [x] 추가하지 않는다.
### Development Log
- [x] fake port 호출 assertion으로 대체하고 production log를 추가하지 않는다.

## 8. State Machine Requirements
- [x] 단일 동기 query이므로 상태머신을 추가하지 않는다.
- [x] completeness는 Known/LegacyUnknown, availability는 Available/Missing enum으로 명시한다.

## 9. TDD Plan
- [x] 결정적 dedup batch와 reversed port output 실패 테스트를 먼저 작성한다.
- [x] added/removed/relabel availability 결합 실패 테스트를 작성한다.
- [x] LegacyUnknown/empty no-call과 malformed batch 실패 테스트를 작성한다.
- [x] 최소 port/value/usecase 구현 뒤 attachment diff 회귀를 실행한다.

## 10. Implementation Checklist
- [x] usecase/port 계약 테스트를 먼저 작성하고 RED를 확인한다.
- [x] batch resolver port와 result/error를 구현한다.
- [x] resolution usecase와 output value를 구현한다.
- [x] module export와 dependency direction을 검증한다.
- [x] focused tests, fmt, diff check를 실행한다.

## 11. Validation Checklist
- [x] Known delta 전체가 단 한 번의 batch 호출로 해석된다.
- [x] port output 순서가 usecase result 순서를 바꾸지 않는다.
- [x] LegacyUnknown/empty에서 I/O가 없다.
- [x] malformed resolver 결과가 조용히 Missing으로 변환되지 않는다.
- [x] usecase가 filesystem/DB/UI framework에 의존하지 않는다.
- [x] raw path, file content, label 로그가 없다.

## 12. Completion Report
- [x] 변경 파일과 port 계약을 기록한다.
- [x] RED/GREEN 명령과 결과를 기록한다.
- [x] 후속 local adapter/native/UI 범위를 기록한다.

- `cabinet-ports`에 workspace + 결정 정렬된 asset ID slice를 한 번에 받는 `AssetAvailabilityBatchResolver`와 Available/Missing, storage/corruption 계약을 추가했다.
- `cabinet-usecases`에 Known delta를 deduplicate하고 resolver 결과 집합을 엄격히 검증한 뒤 historical label/순서에 availability를 결합하는 usecase를 추가했다.
- RED는 두 module import 부재로 컴파일 실패했다.
- GREEN은 availability 4개, attachment core 3개, authoritative 6개와 ports layer 1개 테스트가 모두 통과했으며 fmt/diff check도 통과했다.
- 후속 범위는 local object existence adapter, native composition, wire/UI availability 표시다.

## 13. Next Task Decision Hook
- [x] plan 최종 목표 달성 여부를 확인한다.
- [x] 미달성이면 local batch resolver adapter와 native composition wiring 태스크를 생성한다.
- [x] 실제 결과를 기준으로 다음 태스크를 즉시 실행한다.

## 14. Stop Conditions
- [ ] plan 최종 목표에 도달했다.
- [ ] 기존 asset 저장소가 object existence를 안전하게 판별할 수 없다.
- [ ] batch 계약이 기존 port와 충돌한다.
- [ ] 테스트 환경이 없다.
- [ ] AGENTS와 충돌한다.
