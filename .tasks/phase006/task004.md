# Task 004. Cabinet Syntax Chip Contract for Milkdown

## 1. Task Purpose

- [x] 이 태스크의 목적은 Milkdown UI 연결 전에 Cabinet 전용 wikilink, asset reference, source fallback을 안전한 presentation contract로 정의하는 것이다.
- [x] 이 태스크는 `.tasks/plan.md`의 `Phase 4. Cabinet Syntax Plugins for Milkdown` 중 chip 표시, 원문 보존, source edit fallback 기준에 기여한다.
- [x] 완료 후 프로젝트는 Milkdown runtime을 제품 UI에 연결하지 않아도 Cabinet syntax의 parse/display/serialize 정책을 테스트로 검증한다.

## 2. Current Context

- [x] 현재 코드베이스는 기존 editor package parser와 desktop Milkdown skeleton adapter를 가진다.
- [x] Task 003에서 Milkdown CommonMark/GFM round-trip gate를 통과했고 wikilink/asset/callout/raw HTML은 plugin 또는 source fallback 필요 syntax로 분류했다.
- [x] 이번 태스크는 손실 가능한 Cabinet syntax를 실제 Milkdown mount 전에 별도 계약으로 고정하기 위해 시작했다.
- [x] 현재 제약 사항은 제품 기본 UI 교체, Tauri 호출, 파일시스템/DB/network/env 접근을 하지 않는 것이다.

## 3. Scope

### Included

- [x] Milkdown에서 사용할 Cabinet wikilink chip presentation 계약을 정의한다.
- [x] Milkdown에서 사용할 Cabinet asset reference chip presentation 계약을 정의한다.
- [x] callout/raw HTML/source uncertainty를 원문 편집 fallback으로 분류하는 계약을 정의한다.

### Excluded

- [x] 실제 ProseMirror node/mark plugin을 mount하지 않는다.
- [x] 제품 기본 WYSIWYG surface를 Milkdown으로 교체하지 않는다.
- [x] Tauri command, filesystem, DB, network, 환경 변수 접근을 추가하지 않는다.

## 4. Functional Units

이번 태스크는 기능 2~3개 단위로만 구성한다.

### Functional Unit 1

- [x] 구현할 기능: Markdown source에서 Cabinet wikilink와 asset reference를 Milkdown chip token으로 추출한다.
- [x] 입력: Markdown source, optional document/asset display resolver.
- [x] 출력: chip type, safe label, original source syntax, source range, missing/resolved state.
- [x] 성공 조건: `[[Target]]`, `[[Target|Alias]]`, `![[asset:asset-id|Label]]`이 source range와 함께 추출된다.
- [x] 실패 조건: 일반 UI label에 내부 asset ID, document ID, file path가 노출된다.

### Functional Unit 2

- [x] 구현할 기능: Cabinet syntax chip을 Markdown source로 재직렬화한다.
- [x] 입력: chip token.
- [x] 출력: 원본 Markdown syntax.
- [x] 성공 조건: wikilink, alias, asset reference가 원본 Markdown으로 round-trip된다.
- [x] 실패 조건: label만 저장하거나 ID를 잃어 Graph/attachment projection이 깨진다.

### Functional Unit 3

- [x] 구현할 기능: source edit fallback 정책을 명시한다.
- [x] 입력: callout, raw HTML, malformed reference, uncertain source range.
- [x] 출력: source fallback token과 user-facing safe label.
- [x] 성공 조건: 안전하게 serialize할 수 없는 syntax는 저장 가능 chip으로 오인하지 않는다.
- [x] 실패 조건: 손실 가능한 syntax를 Milkdown save path에 그대로 태운다.

## 5. Architecture Notes

- [x] 변경 계층은 desktop presentation adapter contract와 desktop tests다.
- [x] 도메인/유스케이스/인프라는 변경하지 않았고, 기존 editor parser를 desktop adapter contract에서만 소비했다.
- [x] 의존성 방향은 desktop adapter -> editor package parser로 유지했다.
- [x] 외부 시스템 접근을 추가하지 않았다.
- [x] 필요한 contract는 `MilkdownCabinetSyntaxPresentationInput`, `MilkdownCabinetSyntaxToken`, `MilkdownCabinetSyntaxFallback`으로 정의했다.
- [x] 전역 상태, 숨겨진 I/O, 암묵적 설정 접근을 피했다.

## 6. Configuration Rules

- [x] 외부 설정 파일 의존을 추가하지 않았다.
- [x] 환경 값을 읽지 않았다.
- [x] 외부 환경 값을 전역 상수처럼 사용하지 않았다.
- [x] resolver는 명시적 함수 인자로 전달했다.
- [x] 프로세스 중간에 환경 설정 값을 삽입하거나 변경하지 않았다.
- [x] 런타임 중간 재설정, 동적 환경 변경, 숨겨진 설정 조회를 금지했다.

## 7. Logging Requirements

### Product Log

- [x] Product Log를 추가하지 않았다.
- [x] 사용자 영향, 핵심 상태 변화, 장애 원인 추적에 필요한 새 운영 이벤트가 없음을 확인했다.
- [x] 민감 정보와 과도한 내부 상태를 기록하지 않았다.

### Field Debug Log

- [x] Field Debug Log가 필요 없다고 판단했다.
- [x] 활성화 조건을 추가하지 않았다.
- [x] 민감 정보 마스킹이 필요한 로그를 추가하지 않았다.
- [x] 보존 범위와 사용 범위가 필요한 로그를 추가하지 않았다.

### Development Log

- [x] Development Log를 추가하지 않았다.
- [x] 프로덕션 기본 동작에 포함될 로그가 없다.
- [x] 테스트 완료 후 제거할 임시 로그가 없다.

## 8. State Machine Requirements

- [x] 제품 상태머신은 필요하지 않다고 판단했다.
- [x] 복잡한 내부 흐름을 암묵적 플래그 조합으로 관리하지 않았다.
- [x] reference 상태는 `Resolved`, `Missing`, `Failed` enum으로 정의했다.
- [x] 이벤트 목록이 필요한 흐름은 추가하지 않았다.
- [x] 전이 조건이 필요한 흐름은 추가하지 않았다.
- [x] fallback 실패/종료 상태는 token classification으로 표현했다.
- [x] 상태 표현을 테스트 가능하게 만들었다.

## 9. TDD Plan

- [x] 실패하는 테스트를 먼저 작성했다.
- [x] 테스트 대상은 desktop Milkdown Cabinet syntax presentation contract다.
- [x] 정상 케이스 테스트를 작성했다.
- [x] 실패 케이스 테스트를 작성했다.
- [x] 경계값 테스트를 작성했다.
- [x] 외부 의존성은 명시적 resolver 함수 테스트 더블로 대체했다.
- [x] 설정 값 전달 방식 테스트를 작성했다.
- [x] 로그 정책 검증 테스트를 작성했다.
- [x] 상태 전이가 필요한 제품 흐름은 없고, reference state enum을 검증했다.
- [x] 테스트를 통과하는 최소 구현만 작성했다.
- [x] 테스트 통과 후 구조를 정리했다.

## 10. Implementation Checklist

- [x] 테스트 파일을 먼저 작성한다.
- [x] 실패하는 테스트를 확인한다.
- [x] 최소 구현을 작성한다.
- [x] 계층 간 의존성을 확인한다.
- [x] 외부 의존성이 경계 계층에만 있는지 확인한다.
- [x] 설정 값 전달 방식이 명시적인지 확인한다.
- [x] 필요한 로그를 정책에 맞게 추가한다.
- [x] 상태 관리가 필요한 경우 명시적 상태 전이로 구현한다.
- [x] 중복과 구조 문제를 정리한다.
- [x] 모든 테스트를 실행한다.

## 11. Validation Checklist

- [x] 기능 요구사항이 충족되었다.
- [x] 테스트가 모두 통과한다.
- [x] 실패 테스트가 먼저 작성되었다.
- [x] 도메인 계층이 외부 프레임워크에 의존하지 않는다.
- [x] 유스케이스가 명시적 입력과 출력을 가진다.
- [x] 외부 환경 값이 런타임 중간에 재조회되지 않는다.
- [x] 외부 환경 값이 전역 상수처럼 사용되지 않는다.
- [x] 로그가 Product Log, Field Debug Log, Development Log 기준에 맞게 분리되었다.
- [x] 개발용 로그가 프로덕션 기본 동작에 포함되지 않는다.
- [x] 복잡한 흐름이 플래그 조합이 아니라 명시적 상태로 표현되었다.
- [x] 리팩터링과 기능 변경이 가능한 한 분리되었다.

## 12. Completion Report

태스크 완료 후 다음 내용을 기록한다.

- [x] 수행한 변경 사항: Milkdown Cabinet syntax presentation contract를 추가해 wikilink/asset chip, 원문 보존, fallback 정책을 고정했다.
- [x] 생성하거나 수정한 파일: `apps/desktop/src/milkdown_cabinet_syntax_contract.ts`, `apps/desktop/tests/desktop_milkdown_cabinet_syntax_contract_tests.ts`, `.tasks/task004.md`.
- [x] 실행한 테스트 명령과 결과: 단위 테스트 4개 통과, 관련 회귀 묶음 80개 통과.
- [x] 검증한 항목: 내부 ID/파일 경로 UI 노출 금지, 원본 Markdown syntax serialize, env/log/external I/O source scan.
- [x] 남은 위험 요소: 아직 실제 ProseMirror/Milkdown plugin mount와 click action bridge는 구현하지 않았다.
- [x] 후속 태스크에서 이어받아야 할 내용: wikilink/asset/fallback plugin 파일 skeleton과 action bridge를 구현한다.

## 13. Next Task Decision Hook

이 태스크 완료 후 반드시 다음 판단을 수행한다.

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

다음 조건 중 하나라도 발생하면 루프를 멈추고 사용자에게 보고한다.

- [ ] `plan.md`의 최종 목표에 도달했다.
- [ ] 필수 요구사항이 불명확하여 더 이상 안전하게 진행할 수 없다.
- [ ] 외부 정보, 권한, 비밀값, 접근 권한이 없어 진행할 수 없다.
- [ ] `AGENTS.md` 원칙과 충돌하는 요구사항이 발견되었다.
- [ ] 테스트 또는 검증 환경이 없어 완료 여부를 판단할 수 없다.
- [ ] 코드베이스 구조가 계획과 크게 달라 태스크 재설계가 필요하다.
- [ ] 사용자 결정이 필요한 아키텍처 선택지가 발생했다.
