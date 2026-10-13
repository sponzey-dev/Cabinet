# 작업 001: 현재 source 기준선과 요구 상태 재정합
Status: Completed

## 목표와 범위
- [x] REQ-02~14 및 기존 REQ-21의 현재 production source, 테스트 owner, 변경 파일과 기록된 검증 근거를 구분한다.
- [x] PROJECT와 주요 문서가 현재 활성 계획·scope·다음 단계와 일치하도록 확인하고, 필요한 사실 오류만 수정한다.
- 포함: 코드 변경 없이 evidence inventory, source/test ownership, 후속 phase의 focused verification map 및 문서 검증.
- 제외: 기능 동작 변경, MCP/전체 workspace aggregate, 새 app/DMG receipt, 실제 사용자 데이터/Keychain, 다른 컴퓨터/사람 GUI 검증.

## 방법 선택
- 현재 순간: 새 계획은 Phase 1~10이며 root task가 아직 없다. 바로 전 계획 작업은 plan과 주요 문서를 만들었지만 제품 테스트나 앱은 실행하지 않았다. archive plan 상태 사이에 완료/진행 표기 불일치가 있다.
- 대상 언어·실행 단위: Markdown 계획·기준 문서, Rust/TypeScript source/test ownership indexes; read-only evidence audit.
- 지배적 위험: archived test count나 package receipt를 수정된 현재 source의 완료로 잘못 승격하거나, 복수 문서의 stale phase pointer를 남기는 것.
- 선택한 방법론·패턴: source.md로 탐색 후 current source/test와 git changed-path summary를 직접 대조한다. 계획이 직접 참조한 archive의 관련 heading만 읽고 모든 결론을 요구 상태/다음 검증으로 연결한다.
- 검증 근거·종료 기준: 요구별 구현·검증·범위 표가 정확하고, 후속 Phase 2~10에 focused suites·성능 gate·restart/package dependency가 정리되며, 주요 문서 링크와 plan size 검사가 통과한다.

## 검증
- [x] BASELINE: 75 changed paths를 확인했다(40 `apps/desktop`, 16 `crates`, 2 `scripts`, 나머지 plan/docs/config). source/test indexes에서 문서, asset, Graph/Canvas, search/REST, Capture, migration/backup test owners를 확인했다. `.tasks/phase018`의 Phase 1~7 historical completion, Phase 8~10 미완료와 `.tasks/phase019`의 Phase 1~3 완료/Phase 4 package pending을 대조했다. root `task004` In Progress 및 이전 state/context의 Task 003 표기는 불일치로 분류했다.
- [x] GREEN: production behavior 변경 없이 `PROJECT.md` 하단의 이전 REQ-12/13/14-only active-plan 문장을 REQ-02~14/기존 REQ-21 current-source scope로 정정했다. 과거 suite·receipt는 source-bound historical로 유지했다.
- [x] REFACTOR: Not required — 비동작 evidence/doc 수정만 수행했다.
- [x] DOCS: PROJECT, README, ROADMAP, SCHEDULE는 새 plan의 10개 phase·scope를 가리키며 MVP_RELEASE는 새 artifact 생성 전 receipt를 추가하지 않는다고 확인했다. desktop/native/adapter/usecase source indexes에는 현재 관련 test owners가 정리돼 있다.
- [x] REVIEW: `plan_workspace.py validate` 통과(8,664자/121줄, target 이내); 해당 주요 문서의 `git diff --check` 및 archive/plan 경로 존재 확인 통과. stale active-plan 문구 검색에서 일치가 없었다.

## 결과
- 변경: `.tasks/plan.md` 및 주요 문서의 현 활성 scope 확인; `PROJECT.md` 하단의 이전 범위 문구를 수정했다. production source는 변경하지 않았다.
- 테스트: 기능 test 미실행(이 task는 evidence audit). `plan_workspace.py validate` PASS; 주요 문서 `git diff --check` PASS.
- 문서: README/PROJECT/ROADMAP/SCHEDULE/MVP_RELEASE active scope·owner와 current-source baseline 주장을 대조했다. 새 receipt는 추가하지 않았다.
- 위험/다음: 과거 테스트 수는 현재 dirty source의 통과를 단독 증명하지 않으므로 Phase 2부터 변경 영향 focused suites를 실행한다.
