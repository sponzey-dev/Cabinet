# Task 045. 검증된 workspace 그래프 환경설정 포트와 필터 복원

## 1. Task Purpose

- [x] workspace별 그래프 필터를 설치 후 자동 동작하는 로컬 환경설정 포트로 저장하고 다시 시작할 때 안전하게 복원한다.
- [x] `plan.md` Phase 6의 camera/filter preference와 Configuration Policy의 schema validation, built-in default 목표에 기여한다.
- [x] 완료 후 손상되거나 구버전인 저장값이 앱 시작을 막지 않고 기본 그래프 필터로 대체되어야 한다.

## 2. Current Context

- [x] `task044`에서 local/global visual search와 local full-screen mode를 session state로 공유했다.
- [x] graph query filter는 `DesktopGraphSurfaceSnapshot.query`에 있으나 앱 재시작 시 기본값으로 초기화된다.
- [x] 현재 코드베이스에는 graph preference 전용 schema, port, native adapter가 없다.
- [x] node 위치는 authoritative data로 저장하지 않으며 camera event 연결은 후속 태스크로 제한한다.

## 3. Scope

### Included

- [x] versioned `DesktopGraphPreference` schema, built-in defaults, strict parser/normalizer를 정의한다.
- [x] workspace key로 load/save하는 port와 Tauri command adapter를 정의한다.
- [x] composition root가 시작 시 preference를 한 번 load하고 query filter 변경 시 검증된 snapshot을 저장한다.

### Excluded

- [x] visual search 원문을 저장하지 않는다.
- [x] node pin position, selection, internal node identity를 저장하지 않는다.
- [x] camera zoom/center event를 renderer에서 수집하지 않는다; 후속 태스크에서 기존 port를 확장한다.

## 4. Functional Units

### Functional Unit 1. Schema and defaults

- [x] schema는 version, depth, direction, unresolved/attachment filter와 bounded zoom/center 필드를 명시한다.
- [x] 알 수 없는 version, 잘못된 enum, non-finite/out-of-range number는 전체 기본값으로 fail closed한다.
- [x] built-in default는 현재 local graph 정책과 일치하며 immutable value를 반환한다.

### Functional Unit 2. Explicit settings port

- [x] `load(workspaceId)`와 `save(workspaceId, preference)`의 명시적 입출력 계약을 정의한다.
- [x] Tauri adapter는 typed command만 호출하고 malformed/native failure를 안정적인 오류로 변환한다.
- [x] path, raw document, search query, internal graph identity가 payload와 로그에 포함되지 않는다.

### Functional Unit 3. Bootstrap and filter persistence

- [x] composition root는 workspace 준비 시 load를 한 번 수행하고 검증된 query filter를 graph controller에 전달한다.
- [x] 사용자의 depth/direction/kind filter 변경은 UI state를 먼저 갱신하고 bounded preference save를 요청한다.
- [x] load/save 실패는 그래프 사용을 막지 않으며 built-in default와 현재 session state를 유지한다.

## 5. Architecture Notes

- [x] preference schema/port는 presentation 경계에 두고 domain/usecase graph 규칙을 변경하지 않는다.
- [x] native filesystem 접근은 Tauri infrastructure command에만 둔다.
- [x] composition root는 port 구현을 주입하고 React component는 저장소를 직접 호출하지 않는다.
- [x] 설정 singleton, `localStorage`, 환경 변수 조회, module mutable setting을 사용하지 않는다.

## 6. Configuration Rules

- [x] preference는 app-data 내부 자동 생성 저장소를 사용하고 사용자 파일 편집을 요구하지 않는다.
- [x] 외부 환경 값이나 설정 파일을 runtime 중간에 읽거나 변경하지 않는다.
- [x] schema validation 이후 immutable object를 명시적으로 전달한다.

## 7. Logging Requirements

### Product Log

- [x] preference 실패는 사용자 작업을 막지 않으므로 기본 Product Log를 추가하지 않는다.

### Field Debug Log

- [x] 이 태스크에서는 활성화하지 않는다; 필요 시 workspace/query 원문 없이 error category만 허용한다.

### Development Log

- [x] console 출력으로 load/save를 검증하지 않고 fake port 호출 assertion으로 대체한다.

## 8. State Machine Requirements

- [x] preference lifecycle은 `Idle -> Loading -> Ready | Defaulted`, save는 `Ready -> Saving -> Ready | SaveFailed`로 정의한다.
- [x] stale load/save completion이 최신 workspace/filter state를 덮어쓰지 않도록 generation을 검증한다.
- [x] 실패 상태에서도 graph query/renderer state를 오염시키지 않는다.

## 9. TDD Plan

- [x] schema 정상/손상/version/range/default 테스트를 먼저 작성한다.
- [x] fake invoke 기반 load/save adapter 정상·malformed·failure 테스트를 먼저 작성한다.
- [x] controller/composition contract의 load-once, stale completion, save failure fallback 테스트를 먼저 작성한다.
- [x] native repository의 clean install, round-trip, corrupted file fallback 테스트를 먼저 작성한다.

## 10. Implementation Checklist

- [x] 실패 테스트를 작성하고 실패를 확인한다.
- [x] schema, lifecycle controller, port와 Tauri adapter의 최소 구현을 작성한다.
- [x] native app-data repository와 command를 경계 계층에 구현한다.
- [x] composition root에 load/save를 명시적으로 연결한다.
- [x] focused tests, 전체 회귀, build, browser visual gate, diff check를 실행한다.

## 11. Validation Checklist

- [x] graph preference는 built-in default만으로 동작한다.
- [x] 프로세스 중간 환경 조회, `localStorage`, singleton setting이 없다.
- [x] 손상 데이터와 알 수 없는 schema가 startup을 막지 않는다.
- [x] workspace가 바뀌거나 stale completion이 도착해도 다른 preference가 적용되지 않는다.
- [x] 필터 변경 후 route 전환과 native restart readback에서 같은 유효 filter가 적용된다.
- [x] 검색어, 내부 ID, 파일 경로가 저장되거나 노출되지 않는다.

## 12. Completion Report

- [x] 변경 파일: graph preference schema/controller/Tauri transport, desktop composition, native runtime/commands 및 관련 TS/Rust tests를 추가했다.
- [x] 테스트 결과: focused TS 8/8, native 3/3, desktop 전체 392/392, build, Phase 015 visual baseline, validator 4/4, diff check를 통과했다.
- [x] native clean-profile은 파일 부재 기본값, save/load round-trip, corrupt JSON 기본값 복구를 실제 임시 app-data root에서 검증했다.
- [x] 후속 범위: renderer camera snapshot event, bounded save coalescing, preference camera restore를 `task046`에서 연결한다.

## 13. Next Task Decision Hook

- [x] preference port와 query filter persistence가 통과했으므로 camera snapshot event와 renderer restore를 `task046`으로 정의한다.
- [x] native 저장이 Tauri infrastructure와 app-data 경계 안에 유지됨을 확인했다.

## 14. Stop Conditions

- [ ] 저장을 위해 사용자가 경로나 설정 파일을 직접 지정해야 한다.
- [ ] preference 저장이 graph query 성공의 필수 조건이 된다.
- [ ] camera/filter 저장을 위해 domain graph model 또는 authoritative topology를 변경해야 한다.
