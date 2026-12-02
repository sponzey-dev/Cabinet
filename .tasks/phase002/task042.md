# Task 042. 로컬 그래프 필터와 선택 상세 동작

## 1. Task Purpose

- [x] 문서 로컬 지도를 실제 탐색 도구로 만들기 위해 query control과 node action을 연결한다.
- [x] `.tasks/plan.md` Phase 6의 depth/direction/kind filter, selected detail, recenter, attachment open 목표를 다룬다.
- [x] 완료 후 사용자는 현재 문서 주변 관계 범위를 바꾸고 선택한 문서 또는 첨부 파일로 이동할 수 있어야 한다.

## 2. Current Context

- [x] Task 041에서 실제 local graph renderer, semantic list, retry/repair가 문서 화면에 연결되었다.
- [x] 현재 local graph는 controller 기본 query만 사용하며 선택 상세와 attachment activation이 없다.
- [x] Graph controller와 route adapter는 명시적 query patch 및 asset route를 이미 지원한다.

## 3. Scope

### Included

- [x] depth, direction, unresolved, attachment query control을 local map header에 추가한다.
- [x] 선택 node의 종류, 이름, in/out relation count를 표시하고 document/attachment action을 제공한다.
- [x] 선택한 document를 새 local center로 조회하는 recenter action을 연결한다.

### Excluded

- [x] query preference와 camera를 영속 저장하지 않는다.
- [x] external URL open 정책과 canvas relation action은 후속 태스크로 넘긴다.
- [x] renderer vendor 또는 graph domain 모델을 변경하지 않는다.

## 4. Functional Units

### Functional Unit 1. Query controls

- [x] 모든 control은 현재 query 값을 표현하고 explicit patch callback만 호출한다.
- [x] depth는 1/2, direction은 both/incoming/outgoing만 허용한다.
- [x] unresolved와 attachment는 독립 boolean query field를 전환한다.

### Functional Unit 2. Selected detail

- [x] selected identity는 사용자에게 노출하지 않고 resolved label/kind/count만 표시한다.
- [x] document는 문서 열기, attachment는 첨부 상세 열기를 제공한다.
- [x] unavailable node에는 실행 action을 제공하지 않는다.

### Functional Unit 3. Recenter

- [x] navigable document만 local center 후보가 된다.
- [x] recenter는 `scope=local`, selected document id, 기존 filter를 유지한 query를 실행한다.
- [x] loading과 stale generation 처리는 기존 graph controller가 담당한다.

## 5. Architecture Notes

- [x] presentation은 `Partial<DesktopGraphQueryState>` callback과 route action만 발생시킨다.
- [x] query 검증/상태는 controller, transport I/O는 composition root에 유지한다.
- [x] node kind별 navigation은 desktop adapter에서만 결정하며 domain 규칙을 복제하지 않는다.

## 6. Configuration Rules

- [x] 환경 변수, 외부 설정 파일, runtime config mutation을 추가하지 않는다.
- [x] 이번 태스크의 filter는 session presentation/query state로만 유지한다.

## 7. Logging Requirements

- [x] 선택과 필터 변경 Product Log를 추가하지 않는다.
- [x] node identity, 문서 제목, 파일명을 console에 기록하지 않는다.
- [x] Development Log 대신 deterministic UI/controller 테스트를 사용한다.

## 8. State Machine Requirements

- [x] `Browsing -> Selecting -> Recentering -> Browsing|Failed`는 기존 selected id와 graph load state로 명시한다.
- [x] 새 boolean loading flag를 만들지 않는다.

## 9. TDD Plan

- [x] filter 현재값과 callback patch를 검증하는 React interaction test를 먼저 작성한다.
- [x] document/attachment detail action과 recenter callback test를 먼저 작성한다.
- [x] composition root의 asset route 및 query wiring contract를 검증한다.

## 10. Implementation Checklist

- [x] 실패 UI test를 작성하고 확인한다.
- [x] callback/options type과 local map controls/detail을 구현한다.
- [x] composition root에서 graph query, document route, asset route를 연결한다.
- [x] action manifest coverage를 갱신한다.
- [x] focused/full tests, asset build, visual baseline, diff check를 실행한다.

## 11. Validation Checklist

- [x] 모든 control은 visible label 또는 icon tooltip과 accessible name을 가진다.
- [x] 내부 ID와 저장 filename은 detail 본문에 표시되지 않는다.
- [x] document와 attachment action이 정확한 route callback을 한 번 호출한다.
- [x] query patch는 transport를 presentation에서 직접 호출하지 않는다.
- [x] 1024x768에서 local graph controls가 겹치지 않는다.

## 12. Completion Report

- [x] authoring workbench/entry/action manifest/CSS와 UI·composition tests를 변경했다. 전체 desktop 377/377, asset build, Phase 015 validator 및 `git diff --check`가 통과했다.
- [x] 1024x768 실제 local graph screenshot, canvas count, nonblank pixels, overflow=false, clipped controls=0을 release evidence에 추가했다. 다음 작업은 roving focus와 screen-reader summary다.

## 13. Next Task Decision Hook

- [x] query/detail/action이 통과해 keyboard roving focus와 screen-reader summary를 Task 043으로 정의한다.
- [x] compact map을 상단 graph/하단 semantic list 구조로 수정해 1024px overflow와 clipping이 없음을 확인했다.

## 14. Stop Conditions

- [ ] attachment node가 public asset route로 안전하게 전달될 수 없다.
- [ ] query control이 controller invariant를 우회해야만 구현 가능하다.
