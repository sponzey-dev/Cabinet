# 작업 010: Tauri authoritative Global Graph runtime
Status: Completed

## 목표와 범위
- [x] desktop global graph command가 새 snapshot adapter/usecase와 opaque continuation codec을 사용한다.
- [x] response DTO에 `complete`와 `sourceRevision`을 명시하고 snapshot/capacity 오류를 stable error code로 매핑한다.
- 제외: TypeScript transport/controller merge, refresh signal, React UI

## 선행 결과
- Task 004~009에서 authoritative query의 모든 내부 계약과 local adapter/token을 완료했다.
- 기존 Tauri runtime fixture와 command 이름은 유지해 호출 표면을 불필요하게 늘리지 않는다.

## 검증
- [x] RED: 독립 cursor page, isolated document, complete/source revision, invalid/expired token error DTO 테스트의 예상 실패 확인
- [x] GREEN: composition root 생성자 주입과 response mapper 최소 변경
- [x] REFACTOR: Tauri DTO/serde가 usecase/domain으로 유입되지 않는지 확인
- [x] DOCS: Not required - desktop client가 아직 새 필드를 소비하지 않음
- [x] REVIEW: cursor/revision/internal identity가 Product Log나 사용자 message에 포함되지 않는지 확인

## 결과
- 변경: native runtime을 snapshot adapter/usecase/codec으로 전환하고 DTO/error mapping을 확장했다.
- 테스트: missing DTO field RED 확인 후 native global graph runtime 6개 통과
- 문서: Not required
- 위험/다음: TypeScript transport/controller가 새 complete/revision을 아직 검증하지 않는다. 다음 태스크에서 전환한다.
