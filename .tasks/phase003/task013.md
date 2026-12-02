# Task 013. 검색 Snippet 경계 보존과 안전 표시

## 1. Task Purpose
- [x] native 검색 snippet을 navigator mapping에서 보존하고 결과 문서 구분에 표시한다.
- [x] `SEARCH-006`, `SEARCH-007`을 충족한다.
- [x] snippet은 bounded plain text로만 표시하고 ID/path 대체값으로 사용하지 않는다.

## 2. Current Context
- [x] `SearchResultView.snippet`은 존재하지만 `mapSearchPage`가 navigator item으로 복사하지 않는다.
- [x] React 결과는 제목과 안전한 위치 label만 표시한다.
- [x] 일반 navigator 결과에는 snippet이 없으므로 optional presentation이어야 한다.

## 3. Scope
### Included
- [x] navigator item에 optional snippet contract를 추가한다.
- [x] 검색 mapping에서 snippet을 보존하고 presenter로 공백/길이를 제한한다.
- [x] React가 snippet을 text로 렌더링하고 빈 값은 숨긴다.
### Excluded
- [x] ranking, highlight HTML과 query mark 삽입은 제외한다.
- [x] attachment/OCR snippet은 제외한다.

## 4. Functional Units
### Functional Unit 1
- [x] search mapping만 snippet을 설정하고 일반 navigator DTO는 호환성을 유지한다.
### Functional Unit 2
- [x] 연속 공백을 하나로 줄이고 최대 160자로 제한한다.
- [x] HTML/script-like 입력을 실행하지 않고 plain text로 표시한다.
### Functional Unit 3
- [x] 결과 row에 title, snippet, safe location 순서를 적용한다.
- [x] filename/path/internal ID를 snippet fallback으로 표시하지 않는다.

## 5. Architecture Notes
- [x] transport DTO -> UI model mapper -> presenter -> React 방향을 유지한다.
- [x] Domain과 native search usecase는 변경하지 않는다.

## 6. Configuration Rules
- [x] 160자 제한은 immutable presentation policy다.

## 7. Logging Requirements
- [x] snippet과 query를 어떤 로그에도 추가하지 않는다.

## 8. State Machine Requirements
- [x] 새 상태머신은 필요 없고 기존 generation-bound result에 포함한다.

## 9. TDD Plan
- [x] mapping 보존, normalization, escaping RED를 먼저 작성한다.
- [x] focused/전체 test와 asset build를 실행한다.

## 10. Implementation Checklist
- [x] RED에서 mapping 손실과 React 표시 부재를 확인했다.
- [x] DTO, mapper, presenter, React를 최소 변경한다.
- [x] 전체 회귀를 검증한다.

## 11. Validation Checklist
- [x] 본문 snippet이 검색 결과에 표시된다.
- [x] script-like text가 markup으로 실행되지 않는다.
- [x] 160자보다 긴 snippet이 제한된다.
- [x] 일반 navigator 결과에는 불필요한 빈 영역이 없다.

## 12. Completion Report
- [x] client-core optional DTO, search mapper, snippet presenter, React와 CSS를 변경했다.
- [x] focused 9/9, 전체 desktop 471/471와 asset build를 통과해 Phase 1 검색 요구사항을 다시 완료했다.

## 13. Next Task Decision Hook
- [x] Phase 1 완료 후 Phase 2 Home summary/current convergence로 복귀한다.

## 14. Stop Conditions
- [ ] plan 최종 목표에 도달했다.
