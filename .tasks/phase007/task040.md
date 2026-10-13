# Task 040. Graph 계약 테스트와 action inventory 정합화

Status: Completed

## 1. Task Purpose

- [x] 전체 desktop suite의 기존 Graph 관련 실패 4개를 실제 구현 계약에 맞게 제거한다.
- [x] `.tasks/plan.md`의 공통 viewer action 및 검증 가능한 release gate 목표에 기여한다.
- [x] 새 기능을 추가하지 않고 stale test와 누락된 action metadata만 정리한다.

## 2. Current Context

- [x] Task 039 focused 72개와 bundle build는 통과했다.
- [x] 전체 871개 중 4개가 stale refresh assertion, action inventory, fixture optional preference 문제로 실패한다.
- [x] 현재 제품 동작을 되돌리거나 route별 임시 분기를 추가하지 않는다.

## 3. Scope

### Included

- [x] authoring wiring test를 typed Graph refresh coordinator 계약으로 갱신
- [x] Graph reset 및 context select/open action 계약과 dynamic family 등록
- [x] seven-route fixture의 선택적 Graph preference 주입 수정

### Excluded

- [x] Graph 사용자 동작 또는 preference schema 변경
- [x] layout, renderer, query와 native adapter 변경

## 4. Architecture and TDD

- [x] production action은 기존 presentation boundary와 callback을 그대로 사용한다.
- [x] action catalog는 실제 source action만 선언하고 stale action을 남기지 않는다.
- [x] test fixture는 optional 값과 callback을 구분한다.
- [x] 실패 4개를 각각 재현한 뒤 최소 metadata/test 수정으로 통과시킨다.
- [x] 전체 desktop test와 bundle build, diff check를 다시 실행한다.

## 5. Validation

- [x] refresh wiring test가 제거된 legacy 함수명이 아니라 coordinator executor를 검사한다.
- [x] `reset-graph-settings`, `graph-context-select`, `graph-context-open`이 정확한 view/route boundary를 가진다.
- [x] dynamic family가 `select|open`의 bounded 집합만 허용한다.
- [x] seven-route exposure fixture가 실제 optional preference 조건을 재현한다.
- [x] 전체 desktop suite 871개 이상이 모두 통과한다.

## 6. Completion Report

- [x] action manifest/family와 contract fixture를 갱신했고 desktop 871/871, bundle, diff check를 통과했다.
- [x] 다음 gap은 Phase 8 Home custom renderer의 shared Summary viewer 전환이다.

## 7. Next Task Decision Hook

- [x] 최종 목표는 미달이며 Task 041 하나만 생성한다.
