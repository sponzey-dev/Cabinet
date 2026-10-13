# Task 031. Global topology current-revision freshness truth

## 1. Task Purpose

- [x] global topology page의 projection revision을 authoritative current document pointer와 비교해 stale 결과를 `clean`으로 표시하지 않게 한다.
- [x] Phase 4 authoritative consistency, `GRF-001`, `OPS-001` 요구에 기여한다.
- [x] 완료 후 page의 어느 center projection이라도 current pointer가 없거나 revision이 다르면 global status가 degraded가 되어 UI가 stale 상태를 표시한다.

## 2. Current Context

- [x] 각 `GraphProjectionRecord`는 `freshness_revision`을 가진다.
- [x] local UI는 별도 projection freshness query를 호출하지만 global query에는 center 하나가 없어 같은 경로를 사용하지 않는다.
- [x] global usecase는 graph 자체의 status만 aggregate하고 current pointer를 조회하지 않는다.
- [x] Task 030으로 한 page의 projection 수는 최대 2개여서 pointer 비교 I/O가 bounded하다.

## 3. Scope

### Included

- [x] global usecase가 page center별 current version을 명시적 port로 조회한다.
- [x] missing/mismatch pointer는 degraded status로 반환한다.
- [x] pointer storage/corruption은 stable retryable/non-retryable query failure로 매핑한다.

### Excluded

- [x] projection repair workflow를 변경하지 않는다.
- [x] revision/token을 UI 표시 필드로 노출하지 않는다.
- [x] local graph freshness controller를 변경하지 않는다.

## 4. Functional Units

### Functional Unit 1. Bounded freshness evaluation

- [x] 각 returned projection center의 current `VersionId`를 조회한다.
- [x] current version 문자열과 `freshness_revision`이 모두 일치할 때만 해당 record를 ready로 판단한다.
- [x] missing pointer와 mismatch는 page aggregate status를 degraded로 만든다.

### Functional Unit 2. Explicit failure mapping

- [x] pointer storage unavailable은 retryable projection unavailable로 매핑한다.
- [x] corrupted pointer는 non-retryable corrupted projection으로 매핑한다.
- [x] conflict는 read path에서 corrupted projection으로 방어적으로 매핑한다.

### Functional Unit 3. Desktop composition

- [x] composition root가 authoritative pointer adapter를 명시적으로 주입한다.
- [x] fallback legacy pointer root를 숨겨서 추정하지 않는다.
- [x] DTO는 aggregate status만 전달하고 version ID를 표시하지 않는다.

## 5. Architecture Notes

- [x] revision 비교는 global query usecase에 둔다.
- [x] filesystem pointer read는 adapter port 뒤에 둔다.
- [x] desktop composition root만 concrete pointer adapter를 안다.
- [x] renderer/UI는 freshness 계산을 재구현하지 않는다.

## 6. Configuration Rules

- [x] pointer root는 기존 bootstrap/composition 상수를 사용한다.
- [x] 환경/외부 설정을 추가하거나 중간에 재조회하지 않는다.
- [x] runtime 설정 변경을 추가하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] 정상 pointer 비교 로그를 추가하지 않는다. 기존 stale UI 상태를 사용한다.

### Field Debug Log

- [x] 추가하지 않는다. 필요 시 revision match boolean/count만 허용한다.

### Development Log

- [x] version ID 원문을 console에 출력하지 않는다.

## 8. State Machine Requirements

- [x] query 상태는 `Loading -> Ready | Stale | Failed`를 유지한다.
- [x] missing/mismatch를 boolean UI flag가 아닌 aggregate `GraphProjectionStatus::Degraded`로 표현한다.

## 9. TDD Plan

- [x] matching/missing/mismatch pointer usecase 테스트를 먼저 작성한다.
- [x] storage/corruption error mapping 테스트를 먼저 작성한다.
- [x] desktop native response가 mismatch에서 degraded가 되는 통합 테스트를 작성한다.

## 10. Implementation Checklist

- [x] 실패 테스트를 확인한다.
- [x] current-version port를 받는 global usecase 경로를 구현한다.
- [x] desktop composition에 authoritative pointer를 연결한다.
- [x] benchmark fixture pointer를 명시적으로 연결한다.
- [x] usecase/native/UI 회귀와 형식 검사를 실행한다.

## 11. Validation Checklist

- [x] matching page는 clean이다.
- [x] missing/mismatch page는 degraded다.
- [x] pointer I/O failure는 safe stable error다.
- [x] version ID가 visible DTO label에 추가되지 않는다.
- [x] page당 pointer 조회가 projection cap을 넘지 않는다.
- [x] 외부 I/O와 설정 경계가 유지된다.

## 12. Completion Report

- [x] 세 번째 current-version port가 없어 usecase tests가 먼저 컴파일 실패했다. matching/missing/mismatch와 storage/corruption 계약을 추가하고 authoritative pointer adapter를 desktop에 주입했다.
- [x] usecase 7개, desktop native 17개, UI 33개가 통과했다. 10,000-document benchmark 오류는 0건이고 global p95 4.72ms, local 24.11ms, search 101.89ms로 모두 300ms 이내였다. Phase 5 renderer/layout과 packaged evidence가 남았다.

## 13. Next Task Decision Hook

- [x] Phase 4 authoritative query/filter/cursor/freshness/performance 진입 기준을 충족했다고 평가했다.
- [x] `task032.md`를 생성하고 즉시 실행한다.

## 14. Stop Conditions

- [ ] authoritative pointer root를 composition에서 판별할 수 없다.
- [ ] projection revision과 `VersionId` 형식이 비교 불가능하다.
- [ ] global query에 pointer I/O를 bounded하게 유지할 수 없다.
