# Task 077. Full restore diff review and explicit confirmation UI

## 1. Task Purpose
- [x] 복원 전에 제목, 본문 hunk, 첨부 변화를 실제 데이터로 확인하게 한다.
- [x] `.tasks/plan.md` Phase 5의 full restore preview와 explicit confirmation 요구를 구현한다.
- [x] 완료 후 preview button과 final confirm button이 분리되고 Confirming 상태에서만 apply command를 보낸다.

## 2. Current Context
- [x] authoritative restore preview는 rich `DocumentDiffView`를 반환한다.
- [x] desktop state는 diff를 버리고 changed line count만 보존한다.
- [x] 현재 `이 버전으로 복원` 버튼은 별도 확인 없이 apply를 실행한다.
- [x] missing/conflict/recovery presentation state는 typed union으로 분리되어 있다.

## 3. Scope
### Included
- [x] restore presentation state에 rich diff와 Confirming transition을 추가한다.
- [x] preview summary에서 검토 action을 누르면 중앙/확장 review UI에 title/body/attachment diff를 렌더링한다.
- [x] final confirm/cancel action을 연결하고 Confirming에서만 신규 apply를 허용한다.
### Excluded
- [x] diff virtualization과 매우 큰 diff background operation은 후속 태스크다.
- [x] missing asset 재연결 picker는 포함하지 않는다.
- [x] version-version restore는 포함하지 않는다.

## 4. Functional Units
### Functional Unit 1
- [x] PreviewReady -> Confirming -> Applying 또는 PreviewReady 전이를 정의한다.
- [x] PreviewReady에서 직접 apply를 요청하면 command를 보내지 않는다.
- [x] RecoveryRequired -> Applying은 confirmation 없이 같은 operation을 재개한다.
### Functional Unit 2
- [x] title delta, added/removed/context line과 line number를 표시한다.
- [x] attachment added/removed/relabeled/legacy/missing availability를 구분한다.
- [x] 내부 version/asset token과 path를 visible/aria/tooltip에 표시하지 않는다.
### Functional Unit 3
- [x] 확인 화면은 대상 `버전 N` label과 변경 요약만 표시한다.
- [x] 취소는 preview 결과를 유지하고 데이터 write를 발생시키지 않는다.
- [x] confirm은 기존 guarded restore command를 한 번만 보낸다.

## 5. Architecture Notes
- [x] diff 계산은 UI에서 재구현하지 않고 usecase 결과를 presentation state에 보존한다.
- [x] state transition은 pure module, rendering은 React adapter, command dispatch는 entry 경계에 둔다.
- [x] internal token은 callback state 안에서 opaque하게 유지한다.

## 6. Configuration Rules
- [x] 새 설정과 환경 변수를 추가하지 않는다.
- [x] 기본 context/hunk 정책은 authoritative diff 결과를 그대로 따른다.
- [x] runtime 중 diff policy를 바꾸지 않는다.

## 7. Logging Requirements
### Product Log
- [x] preview/confirm click 로그를 추가하지 않는다.
- [x] 기존 restore lifecycle 결과만 기록한다.
### Field Debug Log
- [x] 추가하지 않는다.
### Development Log
- [x] render/transition test assertion으로 대체한다.

## 8. State Machine Requirements
- [x] PreviewReady -> ConfirmationRequested -> Confirming을 추가한다.
- [x] Confirming -> Confirmed -> Applying, Confirming -> Cancelled -> PreviewReady를 추가한다.
- [x] Applying 중 중복 confirm을 거부한다.

## 9. TDD Plan
- [x] confirmation transition과 direct apply 거부 RED 테스트를 먼저 작성한다.
- [x] title/body/attachment full diff render RED 테스트를 작성한다.
- [x] cancel/no-write와 confirm/single-dispatch source 계약 테스트를 작성한다.
- [x] missing/conflict/recovery UI 회귀를 실행한다.

## 10. Implementation Checklist
- [x] presentation state와 tests를 확장한다.
- [x] entry preview/confirm/cancel/apply callback을 연결한다.
- [x] workbench full restore diff review를 구현한다.
- [x] Node tests, asset build, `git diff --check`를 실행한다.

## 11. Validation Checklist
- [x] 실제 hunk와 첨부 변화가 확인 전에 보인다.
- [x] Confirming 외 상태에서 신규 restore command가 생성되지 않는다.
- [x] cancel은 상태만 PreviewReady로 돌리고 write가 없다.
- [x] 내부 ID/path가 DOM text/aria/title에 없다.
- [x] existing recovery action은 동일 operation을 유지한다.

## 12. Completion Report
- [x] 변경 파일과 confirmation 계약을 기록한다.
- [x] RED/GREEN 테스트 결과를 기록한다.
- [x] full diff 및 ID 비노출 결과를 기록한다.
- [x] 남은 Phase 5 pagination/large diff 범위를 기록한다.

완료 결과:

- `DocumentDiffView`를 복원 presentation state에 보존하고 `PreviewReady -> Confirming -> Applying` 전이를 추가했다. `PreviewReady`에서 apply를 직접 호출하면 상태가 바뀌지 않는다.
- 복원 확인 화면을 우측 inspector가 아닌 중앙 compare workspace에 렌더링하고 제목 변화, 본문 hunk, 첨부 추가/제거/이름 변경/누락 상태를 표시한다.
- 취소는 diff preview를 유지한 채 `PreviewReady`로 돌아가며 write를 발생시키지 않는다. recovery 재개는 기존 operation ID를 유지한다.
- 내부 workspace/document/version/operation token은 확인 화면의 visible text, aria label, tooltip, data attribute에 출력하지 않는다.
- RED 단계에서 confirmation export, entry callback, full diff render 부재로 3개 테스트가 실패함을 확인했다.
- GREEN 검증: 관련 Node 테스트 31개 통과, `node scripts/build_desktop_assets.mjs` 통과, `git diff --check` 통과.
- 남은 위험: `TooLarge` diff는 전체 내용을 표시하지 못하므로 복원 승인을 차단하거나 bounded async diff를 제공해야 한다. 1,000 hunk UI virtualization과 packaged keyboard UX smoke도 남아 있다.

## 13. Next Task Decision Hook
- [x] Phase 5 남은 gap을 평가한다.
- [x] large diff operation/virtualization 또는 packaged UX smoke 중 우선순위를 결정한다.
- [x] 다음 태스크를 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [x] rich diff가 client boundary에서 손실된다.
- [x] confirmation 상태를 command dispatch와 분리할 수 없다.
- [x] internal token 비노출을 유지할 수 없다.
- [x] AGENTS와 충돌한다.
