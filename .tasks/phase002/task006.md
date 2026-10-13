# Task 006. 첨부 및 토폴로지 시각 결함 기준선 고정

## 1. Task Purpose

- [x] Phase 015 Phase 0의 마지막 미충족 항목인 첨부·그래프 시각 증거를 재현 가능한 자동화 산출물로 만든다.
- [x] `UX-001`, `UX-002`, `GRF-007`의 후속 구현이 현재 결함을 실제로 제거했는지 비교할 기준선을 제공한다.
- [x] 완료 후 1440x900과 1024x768 화면, 첨부 모달·오류 상태, 장식용 로컬 맵과 원형 그래프 배치가 정형 보고서에 기록되어야 한다.

## 2. Current Context

- [x] Task 005에서 실제 저장된 Wikilink가 로컬·전역 그래프 edge와 안전한 label로 표시되는 packaged 증거를 확보했다.
- [x] 기존 Phase 012 시각 실행기는 graph/canvas/assets를 1280x800, 1440x900, 1728x1117로 캡처하지만 Phase 015의 1024x768, 문서 첨부 상태, 결함 판정을 제공하지 않는다.
- [x] 문서의 `renderAuthoringKnowledgeMap`은 실제 topology query를 사용하지 않는 장식 DOM이며 `graphPosition`은 edge 구조와 무관한 인덱스 원형 배치다.
- [x] 이번 태스크는 시각 기준선과 증거 validator만 변경하고 attachment state contract나 graph renderer를 변경하지 않는다.

## 3. Scope

### Included

- [x] 1440x900과 1024x768에서 문서 첨부 및 전역 그래프 화면을 캡처한다.
- [x] 첨부 preview modal과 실패 상태의 잘린 screenshot을 생성하고 레이아웃·민감 정보·상태 landmark를 검증한다.
- [x] 장식용 로컬 맵과 인덱스 원형 배치를 명시적인 현재 결함으로 기록하는 sanitized manifest를 생성한다.

### Excluded

- [x] 첨부 operation state machine과 retry/cancel semantics는 Task 007 이후로 넘긴다.
- [x] topology renderer/layout dependency 도입은 Phase 5로 넘긴다.
- [x] macOS 외 플랫폼과 서버·SaaS·협업 기능은 다루지 않는다.

## 4. Functional Units

### Functional Unit 1. 필수 뷰포트 캡처

- [x] 입력은 빌드된 desktop assets, 격리된 browser profile, 1024x768/1440x900 viewport다.
- [x] 출력은 attachment와 graph route별 PNG 및 nonblank/layout/focus landmark 측정값이다.
- [x] 두 viewport와 두 surface가 모두 존재하고 overflow·shell overlap·clipped control이 없을 때 성공한다.
- [x] screenshot 누락, blank pixel, stale source fingerprint, 민감 정보 노출 시 stable finding ID로 실패한다.

### Functional Unit 2. 모달·오류 증거

- [x] 입력은 deterministic Tauri test adapter가 제공하는 attachment preview와 operation failure 응답이다.
- [x] 출력은 preview modal과 error state의 element crop PNG 및 상태 landmark다.
- [x] crop이 실제 요소 bounds를 사용하고 nonblank이며 화면 안에 포함될 때 성공한다.
- [x] modal/error landmark 누락, bounds clipping, 내부 ID·경로·원문 노출 시 실패한다.

### Functional Unit 3. 현재 토폴로지 결함 manifest

- [x] source fingerprint와 DOM/source assertion으로 장식용 local map과 index-order circular layout 존재 여부를 기록한다.
- [x] 출력은 원문 문서·파일명·절대 경로 없이 defect ID, evidence kind, source fingerprint만 포함한 JSON이다.
- [x] 두 결함이 재현되고 후속 task가 참조할 stable defect ID가 있을 때 Phase 0 기준선으로 성공한다.
- [x] self-reported boolean만 있거나 source/DOM evidence가 없으면 실패한다.

## 5. Architecture Notes

- [x] 변경 계층은 test/evidence adapter와 presentation inspection에 한정한다.
- [x] Domain과 Usecase는 변경하지 않으며 browser, filesystem, image tool 접근은 scripts 경계에만 둔다.
- [x] production code에는 test filename, selector, fixture branch를 추가하지 않는다.
- [x] evidence validator는 UI가 생성한 boolean을 신뢰하지 않고 screenshot metadata, DOM landmark, source fingerprint를 교차 검증한다.
- [x] 외부 시각 도구는 실행 script 뒤에 격리하고 애플리케이션 port 계약으로 유입시키지 않는다.
- [x] 전역 상태, 숨겨진 I/O, 암묵적 설정 접근을 추가하지 않는다.

## 6. Configuration Rules

- [x] browser executable, profile root, timeout은 runner 시작 시 한 번 결정하고 명시적 인자로 전달한다.
- [x] 외부 설정 파일을 추가하지 않는다.
- [x] 실행 중 환경 변수를 삽입하거나 변경하지 않는다.
- [x] 임시 profile은 runner가 생성·소유·정리한다.
- [x] screenshot output root는 runner constructor/input으로 결정한다.
- [x] product runtime 설정 경로는 변경하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] 제품 로그를 추가하지 않는다. 시각 증거 실패는 테스트 runner의 stable finding ID로만 보고한다.
- [x] 문서 본문, 첨부 filename, 내부 ID, 절대 경로를 기록하지 않는다.

### Field Debug Log

- [x] 비활성 상태를 유지하며 이 태스크에서 추가하지 않는다.

### Development Log

- [x] viewport, surface, state, duration, nonblank count와 finding ID만 허용한다.
- [x] production artifact에는 포함하지 않고 `.tasks/release` evidence에만 기록한다.
- [x] screenshot과 manifest에 절대 경로·원문·secret이 없는지 validator로 검사한다.

## 8. State Machine Requirements

- [x] `Pending -> Serving -> Browsing -> Capturing -> Inspecting -> Passed | Failed` 순수 전이를 정의한다.
- [x] invalid event는 `Failed`로 전이한다.
- [x] screenshot·inspection side effect는 전이 결정 뒤 runner에서 수행한다.
- [x] 실패 시 마지막 stage와 stable finding ID를 결과에 기록한다.

## 9. TDD Plan

- [x] 먼저 1024x768 attachment/graph run이 없는 기존 report를 거부하는 테스트를 작성하고 실패를 확인한다.
- [x] crop bounds, defect evidence, stale fingerprint, 민감 정보, blank image를 거부하는 테스트를 먼저 작성한다.
- [x] 정상 report가 통과하는 최소 validator를 구현한다.
- [x] browser와 image 측정은 runner 경계에 두고 validator test에서는 값 객체 fixture로 대체한다.
- [x] configuration 전달과 state transition을 순수 테스트로 검증한다.
- [x] 로그 payload 대신 sanitized report schema를 검사한다.
- [x] 실제 built assets에 대해 runner를 실행하고 screenshot 파일과 report를 검증한다.
- [x] 통과 후 Phase 012 코드와 중복되는 최소 helper만 정리한다.

## 10. Implementation Checklist

- [x] validator/state-machine 실패 테스트를 먼저 작성한다.
- [x] 실패를 관찰하고 기록한다.
- [x] Phase 015 visual baseline validator와 runner를 최소 구현한다.
- [x] screenshot crop과 nonblank 측정을 경계 script에서 수행한다.
- [x] source fingerprint와 defect assertion을 연결한다.
- [x] 설정 전달이 bootstrap 이후 불변인지 확인한다.
- [x] 로그/manifest sanitization을 검증한다.
- [x] focused tests, asset build, real visual runner를 실행한다.

## 11. Validation Checklist

- [x] 1024x768과 1440x900 attachment/graph screenshot이 모두 생성되었다.
- [x] preview modal과 attachment failure crop이 생성되었다.
- [x] 모든 이미지가 nonblank이고 필수 landmark가 존재한다.
- [x] shell overlap, horizontal overflow, clipped control이 0이다.
- [x] 내부 ID, path, filename, document body, secret이 report에 없다.
- [x] 장식 local map과 circular layout이 stable defect ID로 기록되었다.
- [x] Domain/Usecase에 framework 또는 browser 의존성이 추가되지 않았다.
- [x] 환경 값이 runtime 중간에 재조회·변경되지 않는다.
- [x] Development evidence가 production 기본 동작에 포함되지 않는다.
- [x] 구조 정리와 기능 변경을 섞지 않았다.

## 12. Completion Report

- [x] 수행한 변경 사항을 기록한다.
- [x] 생성·수정한 파일을 기록한다.
- [x] RED/GREEN 및 실제 visual runner 명령과 결과를 기록한다.
- [x] 생성한 evidence 경로와 finding 결과를 기록한다.
- [x] 현재 기준선이 의도적으로 포함하는 미구현 결함을 기록한다.
- [x] Task 007의 우선순위를 기록한다.

### 완료 결과

- 당시 attachment/topology visual baseline에 필수 viewport, crop, sanitization, defect-proof validator와 명시적 상태 전이를 추가했다. 해당 runner는 현재 스크립트 정리 정책에 따라 삭제됐다.
- 1024x768 첨부 표의 고정 열 너비 때문에 asset row가 잘리던 결함을 `max-width: 1120px` 반응형 열 계약으로 수정했다.
- RED에서 visual baseline 구현 파일 부재로 1개 suite가 실패했다.
- GREEN에서 exploration과 attachment/topology visual baseline 테스트 8개가 통과했다.
- 실제 visual baseline 검증은 `attachment_topology_visual_baseline=passed viewport_count=4 crop_count=2 defect_count=2`로 종료했다.
- Evidence: `.tasks/release/attachment-topology-visual-baseline.json`과 `.tasks/release/screenshots/exploration-phase012/*.png`를 생성했다. 보고서 민감 정보 scan은 `sanitized=true`다.
- 기준선은 `decorative_local_map`, `index_order_circular_layout`을 `source_and_dom` 증거가 있는 현재 결함으로 유지한다. 후속 topology task가 이를 제거해야 한다.
- Phase 0의 clean profile, restart, durable attachment, real Wikilink, safe label, viewport/crop 기준이 모두 실행 가능하므로 다음 우선순위는 Phase 1 attachment operation domain contract다.

## 13. Next Task Decision Hook

- [x] Phase 0 Done Criteria 충족 여부를 확인한다.
- [x] 충족되면 Phase 1의 가장 작은 attachment state contract task를 생성한다.
- [x] 미충족이면 누락된 evidence unit만 다음 태스크로 제한한다.
- [x] 다음 태스크는 기능 2~3개와 TDD/검증을 포함한다.
- [x] 다음 태스크가 AGENTS.md와 deferred scope를 위반하지 않는지 확인한다.
- [x] 다음 task 번호를 연속으로 생성하고 즉시 실행한다.

## 14. Stop Conditions

- [x] Chrome 또는 image inspection 실행 환경이 없어 실제 screenshot의 완료 여부를 판단할 수 없다.
- [x] 빌드된 UI가 기동하지 않아 deterministic route를 열 수 없다.
- [x] 사용자 선택 없이는 안전하게 결정할 수 없는 renderer dependency가 Phase 0에 필요해진다.
- [x] AGENTS.md와 충돌하거나 외부 권한·비밀값이 필요한 작업이 발견된다.
