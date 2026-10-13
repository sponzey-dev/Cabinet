# Task 031. Orphan과 Existing-only 설정 영속 연결

## Goal
- [x] `고아 문서 표시`와 `현재 문서만`을 Global/Local mode preference에 독립 저장한다.
- [x] 공통 Graph settings panel이 두 값을 조작하고 Global query에 즉시 반영한다.
- [x] migration, 저장 실패, pagination reset 의미를 검증한다.

## Context
- [x] Task 030에서 native query와 authoritative count 계약이 완료됐다.
- [x] controller 기본값은 showOrphans/existingDocumentsOnly 모두 true다.
- [x] schema v4로 올리고 v1-v3 migration을 추가했다.

## Scope
- [x] schema v4와 v1-v3 migration을 제공한다.
- [x] native DTO/validation/atomic persistence를 같은 schema로 갱신한다.
- [x] Global settings panel과 graph query projection에 두 필터를 연결한다.
- [x] Local에는 unsupported control을 숨기고 tag/group은 후속 task로 넘겼다.

## TDD
- [x] RED: schema/filter field 부재로 TS 5개와 Rust compile 실패를 확인했다.
- [x] GREEN: TS/native v4, panel, entry/controller 연결을 구현했다.
- [x] REFACTOR: graphQueryPatchFromPreference가 6개 query field를 일괄 투영한다.

## Architecture And Policy
- [x] preference는 environment가 아닌 명시적 user application data다.
- [x] Global만 backend query를 사용하고 Local에는 거짓 control을 노출하지 않는다.
- [x] 저장 실패 시 검증된 session preference를 유지하는 기존 계약을 보존했다.

## Validation
- [x] TS preference/panel/controller/transport/entry 회귀 102/102가 통과했다.
- [x] Rust preference migration/runtime 5/5가 통과했다.
- [x] desktop asset build와 touched diff check가 통과했다.

## Completion
- [x] schema v4와 v3 structured migration 결과를 기록했다.
- [x] 다음 task는 canonical Markdown의 authoritative tag metadata 계약이다.
