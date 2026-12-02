# Task 019. 첨부 mutation 재시작 projection recovery

## 1. Task Purpose

- [x] primary revision commit 이후 attachment 또는 graph projection이 완료되지 못한 mutation을 재시작 시 자동 복구한다.
- [x] `.tasks/plan.md` Phase 3의 durable recovery checkpoint, idempotent startup replay, projection convergence 목표를 닫는다.
- [x] 완료 후 사용자가 동일 버튼을 다시 누르지 않아도 현재 authoritative attachment revision의 association/current-document/graph projection이 복구되어야 한다.

## 2. Current Context

- [x] document operation journal은 attachment mutation의 committed result를 이미 영속화한다.
- [x] restore mutation에는 committed journal startup scanner가 있으나 attachment mutation에는 없다.
- [x] attachment runtime replay는 association projection을 복구할 수 있지만 명시적 동일 요청이 필요하다.
- [x] Task 018에서 graph enqueue 누락을 수정했으나 enqueue 저장소 실패 후 재시작 자동 복구 증거는 없다.

## 3. Scope

### Included

- [x] committed attachment mutation journal 후보를 제한된 개수로 조회한다.
- [x] authoritative current revision과 일치하는 후보만 attachment/current-document projection에 재적용한다.
- [x] 복구된 후보의 graph projection work를 idempotent하게 ensure하고 재시작 반복을 검증한다.

### Excluded

- [x] journal durable schema 변경은 하지 않는다.
- [x] restore mutation recovery 동작은 변경하지 않는다.
- [x] projection worker의 retry 정책과 UI renderer는 변경하지 않는다.

## 4. Functional Units

### Functional Unit 1

- [x] journal scanner 입력은 immutable limit이고 출력은 workspace/document/version/change kind 후보다.
- [x] attachment link/relabel은 `AssetAttached`, unlink는 `AssetDetached`로 복구 의도를 표현한다.
- [x] 잘못된 limit, 손상 journal, storage failure는 안정적 오류로 반환한다.

### Functional Unit 2

- [x] startup recovery는 candidate version이 current pointer와 같을 때만 version record를 읽고 projection을 재적용한다.
- [x] stale candidate는 건너뛰며 과거 첨부 상태로 되돌리지 않는다.
- [x] 같은 recovery를 반복해도 history, association, graph work가 중복되지 않는다.

### Functional Unit 3

- [x] desktop attachment mutation runtime bootstrap은 recovery output을 받아 graph work를 ensure한다.
- [x] 복구 또는 enqueue 실패는 runtime construction 실패로 명시하고 정상 시작으로 숨기지 않는다.
- [x] 새 환경 값이나 런타임 동적 설정 없이 기존 app-data root와 body policy를 사용한다.

## 5. Architecture Notes

- [x] candidate 판별과 current guard는 adapter recovery runtime에 두고 domain mutation 규칙을 복제하지 않는다.
- [x] journal/version/pointer/filesystem 접근은 adapter에 한정한다.
- [x] graph enqueue는 기존 usecase/port를 통해 수행한다.
- [x] UI와 Tauri command는 recovery 세부 정보를 알지 않는다.

## 6. Configuration Rules

- [x] recovery batch limit은 bootstrap에서 생성한 immutable 값으로 전달한다.
- [x] 환경 변수와 외부 설정 파일을 추가하지 않는다.
- [x] 시작 이후 설정을 재조회하거나 변경하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] 사용자 영향이 있는 startup recovery 실패만 안정적 error code로 노출하고 원문/경로를 포함하지 않는다.

### Field Debug Log

- [x] 새 field log는 추가하지 않는다. 향후 필요 시 masked candidate count와 skipped count만 허용한다.

### Development Log

- [x] failure injection과 candidate count는 테스트 assertion으로 검증한다.

## 8. State Machine Requirements

- [x] journal의 `Committed` 상태와 projection work의 기존 상태머신을 재사용한다.
- [x] stale/current guard와 idempotent graph ensure를 테스트한다.
- [x] boolean recovery flag를 추가하지 않는다.

## 9. TDD Plan

- [x] graph work 저장을 차단한 뒤 attachment mutation primary commit이 남는 실패 테스트를 먼저 작성한다.
- [x] blocker 제거 후 runtime 재생성만으로 association/current projection과 graph work가 복구되는지 검증한다.
- [x] projection worker 실행 후 edge가 나타나는지 검증한다.
- [x] stale candidate 및 반복 bootstrap이 과거 상태/중복 history를 만들지 않는지 검증한다.
- [x] restore recovery와 attachment mutation 기존 테스트를 회귀 실행한다.

## 10. Implementation Checklist

- [x] journal candidate scanner와 오류 mapping을 추가한다.
- [x] attachment projection recovery runtime을 최소 구현한다.
- [x] desktop bootstrap에서 recovery와 graph ensure를 조립한다.
- [x] targeted 및 회귀 테스트를 실행한다.
- [x] `git diff --check`를 실행한다.

## 11. Validation Checklist

- [x] primary commit 후 projection 실패가 history를 중복 생성하지 않는다.
- [x] startup recovery가 current candidate만 적용한다.
- [x] association/current-document/graph projection이 같은 version으로 수렴한다.
- [x] 반복 startup이 idempotent하다.
- [x] 외부 I/O는 adapter 경계에만 있다.
- [x] 설정, 로그, 상태 정책을 위반하지 않는다.

## 12. Completion Report

- [x] `local_document_operation_journal.rs`에 기존 schema를 읽는 committed attachment candidate scanner를 추가했고, `local_mutate_document_attachments_runtime.rs`에 current-guarded projection recovery를 추가했다.
- [x] `DesktopDocumentAttachmentMutationRuntime::new`가 최대 1000개 후보를 복구하고 authoritative graph work를 ensure하도록 composition root를 보강했다.
- [x] 최초 desktop 실패 테스트는 재시작 후 edge가 0개여서 실패했다. 수정 후 desktop mutation 5개, adapter mutation 7개, restore startup recovery 2개가 통과했다.
- [x] attachment diff/legacy/availability/restore usecase 26개가 통과했고, 변경한 네 Rust 파일의 rustfmt 검사 및 `git diff --check`가 통과했다.
- [x] Phase 3의 attachment revision, diff, restore, current guard, startup recovery, graph convergence Done Criteria를 충족했다. 다음은 Phase 4 safe graph display projection 계약이다.

## 13. Next Task Decision Hook

- [x] Phase 3의 모든 Done Criteria를 근거 테스트와 대조한다.
- [x] 완료 시 Phase 4의 safe graph display projection 첫 누락을 `task020.md`로 만든다.
- [ ] 미완료면 가장 작은 Phase 3 누락 하나만 다음 태스크로 만든다.

## 14. Stop Conditions

- [ ] durable schema 변경이 필요해 사용자 결정이 요구된다.
- [ ] current revision을 안전하게 판별할 수 없다.
- [ ] 필수 테스트 환경이 없다.
