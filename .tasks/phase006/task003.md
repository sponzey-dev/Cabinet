# Task 003. Milkdown Markdown Round-Trip Fixture Gate

## 1. Task Purpose

- [x] 이 태스크의 목적은 Milkdown을 제품 surface로 연결하기 전에 Cabinet 핵심 Markdown fixture가 import/export에서 손실되지 않는지 검증하는 round-trip gate를 만드는 것이다.
- [x] 이 태스크는 `.tasks/plan.md`의 `Phase 3. Markdown Round-Trip Fixture Gate`에 기여한다.
- [x] 완료 후 프로젝트는 Milkdown runtime을 제품 UI에 연결하지 않은 상태에서 Markdown source preservation 기준과 unsupported syntax policy를 테스트로 갖는다.

## 2. Current Context

- [x] Task 001에서 desktop editor surface boundary를 추가했다.
- [x] Task 002에서 Milkdown dependency와 skeleton adapter, `DocumentMarkdownSession` revision guard를 추가했다.
- [x] 아직 실제 Milkdown editor import/export 검증은 없었고, 이 태스크에서 test gate로 보강했다.
- [x] 현재 확인된 제약 사항은 test support에서만 DOM runtime을 사용하고, 제품 기본 WYSIWYG path를 변경하지 않는 것이다.

## 3. Scope

### Included

- [x] Milkdown import/export round-trip test support를 `apps/desktop/tests/support`에 추가한다.
- [x] 핵심 Markdown fixture의 semantic equality와 source preservation 기준을 테스트한다.
- [x] raw source exact marker visibility와 unsupported syntax classification을 테스트한다.

### Excluded

- [x] 제품 기본 UI를 Milkdown으로 교체하지 않는다.
- [x] Cabinet Wikilink/asset Milkdown plugin을 구현하지 않는다.
- [x] diff/restore/usecase/storage 계약을 변경하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: Milkdown round-trip test support.
- [x] 입력: Markdown fixture string.
- [x] 출력: exported Markdown string, normalized Markdown string, unsupported flag.
- [x] 성공 조건: CommonMark/GFM core fixture가 semantic equality를 만족한다.
- [x] 실패 조건: title line, checklist marker, table alignment, code fence가 손실된다.

### Functional Unit 2

- [x] 구현할 기능: fixture catalog와 source preservation assertion.
- [x] 입력: Korean title, checklist, table, code, blockquote, raw source markers.
- [x] 출력: pass/fail assertion.
- [x] 성공 조건: Markdown source marker가 source surface policy에서 숨겨지지 않는다.
- [x] 실패 조건: WYSIWYG chip rendering이 raw source fixture를 대체한다.

### Functional Unit 3

- [x] 구현할 기능: unsupported syntax policy.
- [x] 입력: wikilink, asset reference, raw HTML, malformed Markdown.
- [x] 출력: `Supported`, `RequiresCabinetPlugin`, `RequiresSourceFallback`.
- [x] 성공 조건: plugin 전에는 wikilink/asset reference를 성공 round-trip으로 오인하지 않는다.
- [x] 실패 조건: 손실 가능 syntax를 저장 가능으로 표시한다.

## 5. Architecture Notes

- [x] 변경 계층은 desktop tests와 desktop test support다.
- [x] `apps/desktop/src` 제품 코드에는 DOM test runtime을 import하지 않는다.
- [x] Milkdown runtime import는 `apps/desktop/tests/*milkdown*` 또는 test support에만 둔다.
- [x] `packages/editor`에는 fixture data와 runtime-independent assertion helper만 둘 수 있다.
- [x] 외부 시스템 접근은 npm dev dependency install에만 한정한다.
- [x] 도메인/usecase/Rust/Tauri 저장 경로는 변경하지 않는다.

## 6. Configuration Rules

- [x] 외부 설정 파일을 추가하지 않는다.
- [x] 환경 값을 새로 읽지 않는다.
- [x] fixture path를 env var로 받지 않는다.
- [x] DOM test runtime은 test module에서 명시적으로 생성하고 test process 안에서만 사용한다.
- [x] 프로세스 중간 editor provider switch를 만들지 않는다.
- [x] runtime 중간 설정 변경 API를 만들지 않는다.

## 7. Logging Requirements

### Product Log

- [x] Product Log를 추가하지 않는다.

### Field Debug Log

- [x] Field Debug Log를 추가하지 않는다.

### Development Log

- [x] Development Log를 추가하지 않는다. 실패 분석은 test assertion message로 처리한다.

## 8. State Machine Requirements

- [x] 새 제품 상태머신은 필요하지 않다.
- [x] round-trip helper는 input/output pure result를 반환한다.
- [x] unsupported syntax classification은 명시적 enum으로 표현한다.
- [x] 실패 상태는 test result와 `RequiresCabinetPlugin`, `RequiresSourceFallback` classification으로 표현한다.
- [x] 종료 상태는 helper가 editor destroy를 완료한 뒤 반환하는 것이다.
- [x] editor destroy 누락은 테스트 실패로 처리한다.

## 9. TDD Plan

- [x] 실패하는 테스트를 먼저 작성한다.
- [x] 테스트 대상은 Milkdown import/export fixture gate다.
- [x] 정상 케이스 테스트: heading, Korean paragraph, checklist, GFM table, fenced code, blockquote.
- [x] 실패 케이스 테스트: wikilink/asset reference는 plugin 전 `RequiresCabinetPlugin`이다.
- [x] 경계값 테스트: callout/raw HTML은 source fallback으로 분류한다.
- [x] 외부 의존성은 test-only DOM runtime으로 대체한다.
- [x] 설정 값 전달 방식 테스트: helper가 env var를 읽지 않는지 source scan한다.
- [x] 로그 정책 검증 테스트: helper가 console/logging을 사용하지 않는지 source scan한다.
- [x] 상태 전이가 필요한 제품 흐름은 없다.
- [x] 테스트를 통과하는 최소 구현만 작성한다.
- [x] 테스트 통과 후 구조를 정리한다.

## 10. Implementation Checklist

- [x] 테스트 파일을 먼저 작성한다.
- [x] 실패하는 테스트를 확인한다.
- [x] test-only DOM dependency metadata를 확인한다.
- [x] test support dependency와 lockfile을 갱신한다.
- [x] Milkdown round-trip helper를 작성한다.
- [x] unsupported syntax classifier를 작성한다.
- [x] import boundary를 확인한다.
- [x] 설정 값 전달 방식이 명시적인지 확인한다.
- [x] 로그를 추가하지 않는다.
- [x] 모든 관련 테스트를 실행한다.

## 11. Validation Checklist

- [x] 기능 요구사항이 충족되었다.
- [x] 테스트가 모두 통과한다.
- [x] 실패 테스트가 먼저 작성되었다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.
- [x] 유스케이스가 명시적 입력과 출력을 가진다.
- [x] 외부 환경 값이 런타임 중간에 재조회되지 않는다.
- [x] 외부 환경 값이 전역 상수처럼 사용되지 않는다.
- [x] 로그 정책과 충돌하지 않는다.
- [x] 개발용 로그가 프로덕션 기본 동작에 포함되지 않는다.
- [x] 복잡한 흐름이 플래그 조합이 아니라 명시적 classification으로 표현되었다.
- [x] 리팩터링과 기능 변경이 가능한 한 분리되었다.

## 12. Completion Report

- [x] 수행한 변경 사항: Milkdown CommonMark/GFM round-trip test support를 추가하고, wikilink/asset/callout/raw HTML을 전용 plugin 또는 source fallback 필요 syntax로 분류했다.
- [x] 생성하거나 수정한 파일: `apps/desktop/tests/milkdown_markdown_roundtrip_tests.ts`, `apps/desktop/tests/support/milkdown_roundtrip_support.ts`, `package.json`, `package-lock.json`, `README.md`.
- [x] 실행한 테스트 명령과 결과: `node --experimental-strip-types --test apps/desktop/tests/milkdown_markdown_roundtrip_tests.ts` 통과, 관련 6개 테스트 파일 묶음 76개 통과.
- [x] 검증한 항목: Milkdown import/export semantic equality, first-line title preservation, unsupported syntax classification, env/log source scan.
- [x] 남은 위험 요소: wikilink, asset reference, callout은 아직 Milkdown custom plugin이 없어서 제품 UI 연결 전 전용 plugin 또는 source fallback 구현이 필요하다.
- [x] 후속 태스크에서 이어받아야 할 내용: Cabinet syntax plugin 또는 fallback bridge를 구현해야 한다.

## 13. Next Task Decision Hook

- [x] `plan.md`의 최종 목표에 도달했는지 확인한다.
- [x] 도달했다면 추가 태스크를 생성하지 않는다.
- [x] 도달하지 못했다면 남은 목표를 정리한다.
- [x] 남은 목표 중 가장 우선순위가 높은 작업을 선택한다.
- [x] 다음 태스크가 기능 2~3개 단위를 넘지 않도록 범위를 제한한다.
- [x] 다음 태스크가 테스트와 검증을 포함하도록 정의한다.
- [x] 다음 태스크가 `AGENTS.md` 원칙과 충돌하지 않는지 확인한다.
- [x] 다음 태스크 파일명을 결정한다.
- [ ] 다음 태스크를 `taskXXX.md`로 생성한다.
- [ ] 다음 태스크 생성을 완료한 뒤 즉시 실행을 시작한다.

## 14. Stop Conditions

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] Milkdown import/export가 test DOM runtime에서 안정적으로 동작하지 않아 제품 전환 전에 별도 spike가 필요하다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
