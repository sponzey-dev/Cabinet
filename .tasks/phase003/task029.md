# Task 029. Canvas text card 편집 도메인·유스케이스

## 1. Task Purpose
- [x] `CANVAS-013`의 선행 조건인 bounded text edit command를 core usecase로 정의한다.
- [x] UI나 native adapter가 Canvas aggregate를 직접 변경할 수 없게 revisioned 계약을 만든다.
- [x] 성공한 편집은 geometry와 edge를 보존한 새 revision을 만들고 원문을 로그에 남기지 않아야 한다.

## 2. Current Context
- [x] text card 생성과 표시는 있지만 편집 mutation은 존재하지 않는다.
- [x] 모든 기존 Canvas write는 expected revision과 durable repository 교체를 사용한다.
- [x] archived, stale revision과 잘못된 node는 write 전에 실패해야 한다.
- [x] task028에서 실제 미니맵과 DOM budget을 검증했다.

## 3. Scope
### Included
- [x] `UpdateCanvasTextCardInput`과 `UpdateCanvasTextCardUsecase`를 추가한다.
- [x] text 길이를 명시적 상한으로 제한하고 빈 값/control character를 거부한다.
- [x] text card가 아닌 node, stale revision, archived Canvas와 missing node를 구분한다.
### Excluded
- [x] Tauri DTO와 TypeScript transport는 후속 task로 둔다.
- [x] React 편집 dialog와 UX는 후속 task로 둔다.
- [x] rich text와 Markdown block editor는 추가하지 않는다.

## 4. Functional Units
### Functional Unit 1. Revisioned text mutation
- [x] 입력은 workspace, Canvas, expected revision, node와 새 text다.
- [x] 출력은 revision이 1 증가한 Canvas record다.
- [x] 대상 node의 geometry와 기존 edge는 보존한다.
### Functional Unit 2. 실패와 안전 로그
- [x] 잘못된 입력과 node kind는 repository write를 수행하지 않는다.
- [x] archived/stale/missing 경로는 안정적 error code를 반환한다.
- [x] Product Log는 Canvas identity, revision과 changed count만 기록하고 text 원문은 포함하지 않는다.

## 5. Architecture Notes
- [x] Domain value object와 usecase/repository port만 사용한다.
- [x] 외부 프레임워크, DB, filesystem과 UI 타입에 의존하지 않는다.
- [x] 저장은 기존 `CanvasRepository` port와 revision guard를 재사용한다.

## 6. Configuration Rules
- [x] text 상한은 usecase policy 상수로 정의하며 환경 변수를 읽지 않는다.
- [x] runtime 설정 삽입이나 mutable global을 추가하지 않는다.

## 7. Logging Requirements
- [x] 성공 시 Product Log event 하나만 기록한다.
- [x] text 원문, title, document/asset identity는 기록하지 않는다.
- [x] Field Debug와 Development Log는 추가하지 않는다.

## 8. State Machine Requirements
- [x] 별도 상태머신은 필요하지 않다. 단일 revision guard command다.
- [x] lifecycle `Archived` guard는 기존 명시적 상태 규칙을 사용한다.

## 9. TDD Plan
- [x] 성공 시 text만 변경되고 geometry/edge/revision이 보존되는 실패 테스트를 먼저 작성한다.
- [x] missing/wrong-kind/invalid/stale/archived no-write 테스트를 먼저 작성한다.
- [x] Product Log에 원문이 없는지 구조적으로 검증한다.
- [x] 최소 구현 후 usecase 전체 테스트를 실행한다.

## 10. Implementation Checklist
- [x] 실패 테스트를 확인한다.
- [x] input, error와 event 계약을 구현한다.
- [x] usecase 최소 구현을 추가한다.
- [x] 전체 usecase와 domain Canvas Rust 테스트를 실행한다.
- [x] 변경 파일 rustfmt와 `git diff --check`를 실행한다.

## 11. Validation Checklist
- [x] domain은 외부 계층에 의존하지 않는다.
- [x] usecase 입력과 출력이 명시적이다.
- [x] stale/archived/invalid 실패가 durable record를 바꾸지 않는다.
- [x] text 원문이 Product Log event에 없다.
- [x] 기존 Canvas mutation이 회귀하지 않는다.

## 12. Completion Report
- [x] `UpdateCanvasTextCardInput/Usecase`를 추가하고 20,000자 상한, 빈 값/control character 검증을 write 전에 수행한다.
- [x] text card가 아닌 node는 `CANVAS_NODE_TARGET_MISMATCH`, missing/stale/archived는 기존 안정적 오류로 구분한다.
- [x] 성공 시 node geometry와 edge를 보존하고 revision을 1 증가시킨다.
- [x] `TextCardUpdated` Product event는 Canvas identity, revision과 changed count만 포함하고 text 원문 필드가 없다.
- [x] Canvas mutation usecase 9건과 domain Canvas 5건이 모두 통과했다.
- [x] 전체 `cargo fmt --check`는 기존 다른 파일의 미포맷 변경 때문에 사용할 수 없어 변경한 두 파일만 rustfmt하고 diff whitespace를 검증했다.
- [x] 후속 범위는 native request DTO/runtime와 TypeScript discriminated transport다.

## 13. Next Task Decision Hook
- [x] core command가 검증되어 native DTO/runtime/TypeScript transport를 task030으로 정의한다.
- [x] 실패한 관련 테스트가 남아 있지 않다.

## 14. Stop Conditions
- [ ] text edit가 기존 geometry나 edge를 손상한다.
- [ ] error code 추가가 외부 호환성을 깨고 migration 결정이 필요하다.
- [ ] 테스트가 실패한 채 원인을 해결할 수 없다.
