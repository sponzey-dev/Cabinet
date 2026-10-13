# Task 017. Home Summary 부분 저하 계약

## 1. Task Purpose
- [x] summary source 하나의 실패가 Home 전체를 가리는 문제를 해결한다.
- [x] Phase 2의 workspace summary partial degradation contract를 구현한다.
- [x] 정상 총계와 최근 문서는 유지하고 실패한 종류만 `확인 필요`로 표시한다.

## 2. Current Context
- [x] Task 016에서 실제 세 current store 총계를 합성했다.
- [x] 현재 adapter는 어느 catalog든 실패하면 `WorkspaceHomeProjectionError`로 전체 Home을 실패시킨다.
- [x] 0과 조회 실패를 구분할 DTO/UI 계약이 없다.

## 3. Scope
### Included
- [x] Documents/Assets/Canvases unavailable kind를 summary 값 객체에 추가한다.
- [x] local query adapter가 source별 실패를 격리하고 Home을 Degraded로 반환한다.
- [x] command/Tauri/client/UI가 unavailable kind를 전달하고 해당 값만 `확인 필요`로 표시한다.
### Excluded
- [x] base Home projection 자체 손상은 전체 실패를 유지한다.
- [x] 자동 repair command는 제외한다.
- [x] raw catalog 오류와 경로는 UI/로그에 노출하지 않는다.

## 4. Functional Units
### Functional Unit 1
- [x] summary availability는 암묵적 sentinel count가 아니라 명시적 kind 집합이다.
- [x] complete summary와 partial summary를 결정적으로 구분한다.
### Functional Unit 2
- [x] source별 실패는 해당 count를 unavailable로 만들고 다른 source 조회를 계속한다.
- [x] partial summary는 Home `Degraded`, base projection 손상은 `Failed`가 된다.
### Functional Unit 3
- [x] UI는 available zero를 `0`, unavailable을 `확인 필요`로 표시한다.
- [x] bridge는 알 수 없는/중복 unavailable kind를 거부한다.

## 5. Architecture Notes
- [x] availability 규칙은 port 값 객체, 합성은 adapter, 상태 판정은 usecase output에 둔다.
- [x] React는 error 원인이나 store를 조회하지 않는다.

## 6. Configuration Rules
- [x] 설정/환경 변경은 없다.

## 7. Logging Requirements
- [x] 새 로그를 추가하지 않고 source kind만 향후 안정적 Field Debug 후보로 남긴다.
- [x] raw 오류, identity와 path를 전달하지 않는다.

## 8. State Machine Requirements
- [x] 기존 Home load state에서 partial source를 `Degraded` event로 매핑한다.
- [x] boolean 조합 대신 명시적 unavailable kind 집합을 사용한다.

## 9. TDD Plan
- [x] asset catalog 손상 + 정상 document/Canvas fixture RED를 먼저 작성한다.
- [x] DTO validator unknown/duplicate kind RED를 작성한다.
- [x] React available zero/unavailable 표시 RED를 작성한다.
- [x] 최소 구현 후 focused/전체 회귀를 실행한다.

## 10. Implementation Checklist
- [x] RED를 확인한다.
- [x] summary availability 값 객체와 state 판정을 구현한다.
- [x] adapter source 격리를 구현한다.
- [x] native/client/UI mapping을 구현한다.
- [x] 전체 관련 테스트를 실행한다.

## 11. Validation Checklist
- [x] asset 손상 시 document/Canvas 값은 유지되고 asset만 `확인 필요`다.
- [x] Home state는 Degraded이며 retryable 전체 failure가 아니다.
- [x] available zero와 unavailable이 구분된다.
- [x] raw 오류/path/internal ID 노출이 없다.

## 12. Completion Report
- [x] port availability, local source 격리, command/Tauri DTO, transport/model/React를 변경했다. desktop 472/472, runtime 4/4, usecase/command 10/10, asset build와 diff check가 통과했다. repair action은 아직 없다.

## 13. Next Task Decision Hook
- [x] Phase 2 title/current convergence의 남은 acceptance를 다음 평가 대상으로 선택한다.
- [x] 다음 task는 실제 save -> Home readback acceptance로 제한한다.

## 14. Stop Conditions
- [ ] `.tasks/plan.md` 최종 목표에 도달했다.
- [ ] 부분 저하 후 repair UX에 사용자 결정이 필요하다.
