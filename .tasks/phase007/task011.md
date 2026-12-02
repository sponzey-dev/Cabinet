# 작업 011: Desktop Global Graph authoritative page merge
Status: Completed

## 목표와 범위
- [x] Tauri transport가 `complete`, `sourceRevision`, opaque continuation의 invariant를 검증한다.
- [x] desktop controller가 같은 source revision page만 stable identity로 merge하고 complete/incomplete를 명시한다.
- [x] snapshot changed/capacity error가 빈 graph나 Ready complete로 바뀌지 않게 한다.
- 제외: mutation refresh signal, React 문구, Home/Local 동기화

## 선행 결과
- Task 010 native DTO는 authoritative page와 stable error code를 반환한다.
- 기존 controller는 `nextCursor` 존재만으로 pagination을 추론하고 source revision을 모른다.

## 검증
- [x] RED: malformed invariant, revision mismatch, isolated document merge, complete transition, snapshot/capacity failure 보존 테스트의 예상 실패 확인
- [x] GREEN: transport guard와 controller state/merge 최소 변경
- [x] REFACTOR: UI component가 cursor/revision을 직접 해석하지 않도록 경계 확인
- [x] DOCS: Not required - visible UI 문구는 후속 refresh 작업에서 변경
- [x] REVIEW: cursor/source revision/internal node identity가 사용자 message에 삽입되지 않는지 확인

## 결과
- 변경: native complete/revision DTO 검증, same-revision merge, last verified graph 보존
- 테스트: Graph/topology TypeScript 회귀 79/79 PASS
- 문서: Not required
- 위험/다음: pure GraphLoadState와 mutation refresh coalescing이 아직 필요하다.
