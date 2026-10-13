# Task 008. 검증된 문서 diff query target 추출

## 1. Task Purpose

- [x] background operation port가 usecase 문자열 DTO에 역의존하지 않도록 검증된 문서 diff query target을 안쪽 계약으로 추출한다.
- [x] `.tasks/plan.md` Phase 1의 background query 선행 경계를 만들고 AGENTS의 Tidy First 및 의존성 역전 원칙을 지킨다.
- [x] 완료 후 기존 동기 compare 동작은 그대로 유지하면서 후속 operation registry가 domain target을 저장할 수 있어야 한다.

## 2. Current Context

- [x] task007에서 process-local diff operation의 순수 ID와 상태 전이 계약을 구현했다.
- [x] 기존 `CompareDocumentVersionsInput`은 raw 문자열을 가진 usecase DTO이며 유효한 workspace/document/version ID로의 변환이 execute 내부에 중복돼 있다.
- [x] 이 DTO를 ports/adapters에 전달하면 바깥 구현이 usecase 타입에 의존하거나 raw 문자열 검증을 복제하게 된다.
- [x] start/status/cancel 기능 전에 검증된 target을 추출해야 기능 변경과 구조 정리를 분리할 수 있다.

## 3. Scope

### Included

- [x] current-version과 version-version을 표현하는 `DocumentDiffQueryTarget` domain 값 객체를 정의한다.
- [x] raw 문자열 생성 시 기존 workspace/document/version ID 불변식으로 한 번 검증하고 typed accessor를 제공한다.
- [x] 기존 synchronous compare가 target 변환과 typed accessor를 사용하도록 동작 변경 없이 정리한다.

### Excluded

- [x] background registry, ID generator, start/status/cancel usecase를 추가하지 않는다.
- [x] diff 계산, limit, hunk, title delta 결과를 변경하지 않는다.
- [x] adapter, infrastructure, desktop command와 UI를 변경하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2개 단위로만 구성한다.

### Functional Unit 1

- [x] `DocumentDiffQueryTarget::current_to_version`과 `versions`가 raw 입력을 domain ID로 검증한다.
- [x] 입력은 workspace/document/version 문자열이고 출력은 typed target 또는 `InvalidTarget` 오류다.
- [x] target이 workspace/document와 current/version 또는 left/right version accessor를 제공하면 성공이다.
- [x] 빈 ID를 허용하거나 raw 문자열을 public field로 노출하거나 기존 ID 불변식을 임의로 강화하면 실패다.

### Functional Unit 2

- [x] `CompareDocumentVersionsInput`이 domain target 변환을 한 곳에 위임하고 execute는 typed target만 match한다.
- [x] 입력과 출력은 기존 compare API와 동일하며 repository/version store 호출 순서와 diff 결과가 유지된다.
- [x] 기존 current-version/version-version/invalid input 테스트가 그대로 통과하면 성공이다.
- [x] background 기능, 새 I/O, 로그, 설정 또는 결과 변경이 섞이면 실패다.

## 5. Architecture Notes

- [x] domain은 query 대상 식별과 ID 불변식만 책임진다.
- [x] usecase는 raw adapter DTO를 target으로 변환한 뒤 repository port를 호출한다.
- [x] ports/adapters/infrastructure는 이번 태스크에서 변경하지 않는다.
- [x] 후속 operation port는 usecase DTO가 아닌 domain target을 소비한다.
- [x] diff service와 repository 구현에 대한 의존 방향은 바뀌지 않는다.
- [x] 전역 상태, 숨겨진 I/O, 암묵적 설정 접근을 추가하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정 파일과 환경 변수를 추가하지 않는다.
- [x] ID 불변식은 기존 `WorkspaceId`, `DocumentId`, `VersionId` 생성 규칙을 재사용한다.
- [x] runtime 중간에 ID 검증 정책을 변경하지 않는다.
- [x] config singleton이나 hidden lookup을 추가하지 않는다.
- [x] 후속 operation TTL/worker policy를 이번 태스크에 포함하지 않는다.
- [x] 로컬 기본 실행 요구사항을 변경하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] 정상 target 변환 로그를 추가하지 않는다.
- [x] raw workspace/document/version ID를 기록하지 않는다.
- [x] 기존 compare 로그 정책을 변경하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.
- [x] raw target과 snapshot 내용을 기록하지 않는다.
- [x] 활성화 scope/expiry 정책을 변경하지 않는다.
- [x] 변환 실패를 debug log로 보완하지 않고 typed error로 반환한다.

### Development Log

- [x] domain/usecase assertion으로 target 변환을 검증한다.
- [x] runtime print와 DTO dump를 추가하지 않는다.
- [x] production 기본 경로에 development logger를 추가하지 않는다.

## 8. State Machine Requirements

- [x] query target은 immutable value이므로 상태머신이 필요하지 않다.
- [x] task007 operation 상태머신은 변경하지 않는다.
- [x] current/version variant를 enum으로 표현하고 boolean flag 조합을 사용하지 않는다.
- [x] invalid target은 별도 상태가 아니라 생성 오류로 반환한다.
- [x] 같은 입력은 같은 typed target을 만든다.
- [x] repository 조회 상태를 target에 넣지 않는다.
- [x] 외부 side effect를 target 생성에 포함하지 않는다.

## 9. TDD Plan

- [x] current-version target 정상/빈 ID 실패 테스트를 먼저 작성한다.
- [x] version-version target 정상/빈 left/right ID 실패 테스트를 먼저 작성한다.
- [x] variant별 typed accessor와 결정성 테스트를 작성한다.
- [x] 기존 compare current-version/version-version 회귀 테스트를 유지한다.
- [x] invalid input이 동일 error code를 반환하는 테스트를 실행한다.
- [x] fake repository/version store 호출 계약이 변하지 않았는지 확인한다.
- [x] 외부 설정과 로그가 없음을 source scan으로 확인한다.
- [x] 상태머신이 불필요함을 enum 구조로 검증한다.
- [x] 실패 테스트 확인 후 최소 domain target과 변환을 구현한다.
- [x] 통과 후 execute 내부 raw ID parsing 중복을 제거한다.

## 10. Implementation Checklist

- [x] domain target 테스트를 먼저 작성한다.
- [x] 타입 부재로 실패하는지 확인한다.
- [x] target enum, 생성자, accessor, 오류를 최소 구현한다.
- [x] `CompareDocumentVersionsInput`에 target 변환을 연결한다.
- [x] execute가 typed target만 사용하도록 정리한다.
- [x] repository/version store 호출과 결과를 변경하지 않는다.
- [x] adapter/infrastructure/환경 설정을 변경하지 않는다.
- [x] raw ID나 snapshot 로그를 추가하지 않는다.
- [x] targeted rustfmt와 boundary scan을 실행한다.
- [x] focused domain/compare 테스트와 관련 회귀를 실행한다.

## 11. Validation Checklist

- [x] target 생성 시 모든 ID가 한 번 검증된다.
- [x] current-version과 version-version variant가 boolean 없이 구분된다.
- [x] typed accessor가 raw public field 없이 필요한 ID를 제공한다.
- [x] 기존 compare 결과와 error code가 유지된다.
- [x] repository/version store 호출 계약이 유지된다.
- [x] background 실행 기능이나 새로운 side effect가 섞이지 않았다.
- [x] domain이 외부 framework/I/O에 의존하지 않는다.
- [x] 환경/global mutable 설정과 raw ID 로그가 없다.
- [x] Tidy First 변경이 독립적으로 리뷰 가능하다.
- [x] 관련 테스트와 `git diff --check`가 통과한다.

## 12. Completion Report

- [x] `DocumentDiffQueryTarget`과 `DocumentDiffQueryKind`을 추가해 current-version/version-version 식별자를 기존 domain ID 규칙으로 한 번 검증하게 했다.
- [x] target은 typed workspace/document/version accessor만 제공하고 raw public 문자열 필드를 노출하지 않는다.
- [x] `CompareDocumentVersionsInput::into_target`이 adapter DTO를 target으로 변환하고 execute는 typed target만 사용하도록 정리했다.
- [x] 생성 파일은 `crates/cabinet-domain/src/document_diff_query.rs`, domain target 테스트이며 `src/lib.rs`, usecase document 모듈, compare 테스트를 수정했다.
- [x] target 타입 부재 컴파일 실패를 먼저 확인한 뒤 domain target 3개와 compare 7개 테스트를 통과시켰다.
- [x] restore preview 3개 테스트, domain/usecase 전체 compile check, targeted rustfmt, boundary scan, `git diff --check`를 통과시켰다.
- [x] invalid target이 기존 `document.invalid_input`을 반환하고 repository/version store를 호출하지 않는 회귀를 추가했다.
- [x] 전체 compile check 중 macOS 파일 I/O가 일시적으로 극단적으로 느려졌으나 완료됐고 이후 focused test 실행은 정상화됐다.
- [x] 다음 태스크는 검증된 target을 저장하는 process-local registry port와 start usecase만 구현하고 status/cancel은 후속으로 분리한다.

## 13. Next Task Decision Hook

- [x] `plan.md` 최종 목표는 아직 미달성임을 확인했다.
- [x] Phase 1 background operation 실행/query와 이후 Phase 2~8 목표가 남아 있으므로 루프를 계속한다.
- [x] 검증된 target을 사용할 process-local registry port와 start usecase를 다음 우선 작업으로 선택했다.
- [x] 다음 태스크를 registry 계약과 start operation의 기능 2개로 제한한다.
- [x] fake registry/ID generator를 사용한 실패 테스트와 경계 검증을 포함한다.
- [x] `AGENTS.md` 계층/설정/로그/상태 원칙과 충돌하지 않음을 확인했다.
- [x] 다음 파일명을 `task009.md`로 결정했다.
- [x] task008 완료 후 task009를 생성한다.
- [x] task009 생성 후 즉시 실행한다.

## 14. Stop Conditions

- [ ] `plan.md` 최종 목표에 도달하면 중지한다.
- [ ] target 추출이 기존 compare public 동작을 변경해야 하면 중지한다.
- [ ] domain/usecase 집중 테스트를 실행할 수 없으면 중지한다.
- [ ] target이 외부 repository/runtime 타입에 의존해야 하면 중지하고 재설계한다.
- [ ] AGENTS의 계층/설정/로그 원칙과 충돌하면 중지한다.
- [ ] 사용자 기존 변경을 보존할 수 없으면 중지한다.
- [ ] 외부 권한, 비밀값 또는 현재 범위 밖 플랫폼 결정이 필요하면 중지한다.

