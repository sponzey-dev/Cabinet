# Task 015. Home Summary Client 전달과 사용자 표시

## 1. Task Purpose
- [x] Task 014의 native workspace summary를 transport, UI model과 Home 화면에 손실 없이 전달한다.
- [x] `.tasks/plan.md`의 `HOME-004`에서 UI가 bounded 목록을 직접 세지 않는 요구를 충족한다.
- [x] 사용자가 Home에서 문서·첨부·Canvas 수와 백업 상태를 일관된 한국어 label로 확인하게 한다.

## 2. Current Context
- [x] native command/Tauri DTO는 `documentCount`, `assetCount`, `canvasCount`를 반환한다.
- [x] TypeScript `WorkspaceHomeResult`와 validator/model은 필드를 알지 못한다.
- [x] Home strip은 favorites/tags/recentChanges 배열 길이를 표시해 workspace 총계로 오해할 수 있다.
- [x] 실제 current store 집계 생산은 후속 태스크다.

## 3. Scope
### Included
- [x] client result 계약과 Tauri response validator에 비음수 정수 총계를 추가한다.
- [x] Personal Home model에 불변 summary를 보존한다.
- [x] React Home 상태 strip에 문서·첨부·Canvas 총계와 backup 상태를 표시한다.
### Excluded
- [x] Rust store별 집계 생산은 제외한다.
- [x] graph node/edge 요약과 backup timestamp는 제외한다.
- [x] server/SaaS summary는 제외한다.

## 4. Functional Units
### Functional Unit 1
- [x] 세 count가 모두 비음수 정수일 때만 native success response를 수락한다.
- [x] 누락, 음수, 소수 또는 문자열 count는 안전한 bridge failure로 변환한다.

### Functional Unit 2
- [x] Home result mapper가 세 count를 `workspaceSummary`에 보존한다.
- [x] loading/failed 초기 model은 명시적 zero summary를 사용한다.

### Functional Unit 3
- [x] Home strip은 `문서`, `첨부`, `Canvas`, `백업 상태` 순서로 표시한다.
- [x] favorite/tag/recent bounded 배열 길이를 workspace 총계처럼 표시하지 않는다.

## 5. Architecture Notes
- [x] native DTO -> client contract -> UI mapper -> React presenter 방향을 유지한다.
- [x] React는 repository/store를 조회하거나 count를 계산하지 않는다.
- [x] 외부 I/O는 Tauri transport에만 존재한다.

## 6. Configuration Rules
- [x] 설정과 환경 변수를 추가하지 않는다.
- [x] summary는 함수 입력과 반환 model로 명시적으로 전달한다.

## 7. Logging Requirements
- [x] Product/Field Debug/Development Log를 추가하지 않는다.
- [x] count와 workspace 식별자를 로그로 남기지 않는다.

## 8. State Machine Requirements
- [x] 기존 Home load machine을 유지하고 별도 상태머신은 추가하지 않는다.
- [x] malformed response는 기존 bridge failure 경로로 결정적으로 종료한다.

## 9. TDD Plan
- [x] valid/missing/invalid count transport 테스트를 먼저 작성한다.
- [x] result-to-model mapping과 React label/value 테스트를 먼저 작성한다.
- [x] 최소 contract/validator/model/render 구현 후 focused와 전체 desktop 테스트를 실행한다.

## 10. Implementation Checklist
- [x] RED를 확인한다.
- [x] client/UI 타입과 mapper를 변경한다.
- [x] Tauri validator를 강화한다.
- [x] Home strip을 summary 기반으로 변경한다.
- [x] asset build와 전체 desktop tests를 실행한다.

## 11. Validation Checklist
- [x] recent 1건이어도 documentCount 10,000이 표시된다.
- [x] count가 없는 native success response를 수락하지 않는다.
- [x] 사용자 UI에 internal ID/path가 추가되지 않는다.
- [x] React가 배열 길이로 총계를 재계산하지 않는다.
- [x] 설정·로그·상태 정책을 위반하지 않는다.

## 12. Completion Report
- [x] client contract, transport validator, UI model과 Home renderer를 변경했다. focused 12/12, desktop 전체 472/472와 asset build가 통과했다. 실제 native summary producer가 아직 zero default인 점은 후속 위험이다.

## 13. Next Task Decision Hook
- [x] 실제 current stores에서 summary를 생산하는 infrastructure 합성 경계를 다음 대상으로 선택했다.
- [x] 다음 task를 하나만 만들고 즉시 실행한다.

## 14. Stop Conditions
- [ ] `.tasks/plan.md` 최종 목표에 도달했다.
- [ ] 실제 store count port가 없어 아키텍처 선택이 필요하다.
