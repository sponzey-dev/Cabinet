# Task 018. 첨부 버전 복원과 그래프 수렴 검증

## 1. Task Purpose

- [x] 문서 첨부 변경과 버전 복원이 동일한 authoritative revision을 기준으로 첨부 projection과 graph projection을 수렴시키는지 검증한다.
- [x] `.tasks/plan.md` Phase 3의 attachment revision/diff/restore/projection consistency 목표에 기여한다.
- [x] 태스크 완료 후 이전 버전 복원 시 첨부 엣지만 사라지고 asset object는 보존되며, 첨부 버전 재복원 시 연관 관계와 엣지가 모두 복구되어야 한다.

## 2. Current Context

- [x] 첨부 snapshot, attachment-only diff, known/legacy-unknown restore 규칙은 domain/usecase 테스트가 존재한다.
- [x] 직접 link/unlink 후 graph reindex와 재시작 검증은 존재한다.
- [x] restore runtime의 attachment association 복원과 idempotent replay 검증은 존재한다.
- [x] 위 검증들이 하나의 native 사용자 흐름에서 결합되어 있지 않아 projection 수렴 회귀를 잡지 못한다.

## 3. Scope

### Included

- [x] 버전형 첨부 연결 후 attachment graph edge 생성을 검증한다.
- [x] 첨부 이전 버전 복원 후 association/edge 제거와 asset object 보존을 검증한다.
- [x] 첨부 버전 재복원 후 association/edge 복구 및 runtime 재시작 후 readback을 검증한다.

### Excluded

- [x] 첨부 바이너리 import/file picker UI는 다루지 않는다.
- [x] diff presenter의 시각 디자인은 다루지 않는다.
- [x] graph renderer와 layout engine은 Phase 5 이후로 넘긴다.

## 4. Functional Units

### Functional Unit 1

- [x] 입력은 current revision token과 기존 asset identity이며, 출력은 새 attachment revision과 graph reindex 요청이다.
- [x] 연결 성공 후 document asset query에는 한 항목, local graph에는 attachment edge 한 개가 존재해야 한다.
- [x] stale revision이나 누락 asset은 revision과 projection을 변경하지 않아야 한다.

### Functional Unit 2

- [x] 입력은 첨부 전 target version과 현재 expected version이며, 출력은 새 restore revision이다.
- [x] 복원 성공 후 association과 attachment edge는 없어야 하지만 content-addressed asset object는 남아야 한다.
- [x] projection이 실패하면 성공으로 숨기지 않고 recovery-required 결과를 유지해야 한다.

### Functional Unit 3

- [x] 입력은 첨부가 포함된 target version과 최신 expected version이며, 출력은 새 restore revision이다.
- [x] 복원 성공 후 association과 attachment edge가 다시 나타나야 한다.
- [x] projection/runtime 재시작 후에도 같은 결과가 조회되어야 한다.

## 5. Architecture Notes

- [x] version store를 authoritative source로 유지하고 association catalog와 graph store를 projection으로 취급한다.
- [x] restore 결정은 usecase/domain에 유지하고 파일시스템 및 durable graph 접근은 adapter/runtime 테스트에서만 수행한다.
- [x] UI 상태나 boolean flag로 복원 상태를 재구현하지 않는다.
- [x] graph reindex는 primary commit 이후 명시적 projection work로 요청한다.

## 6. Configuration Rules

- [x] 새 환경 변수나 외부 설정 파일을 추가하지 않는다.
- [x] 테스트는 명시적 임시 app-data root와 body-size policy를 생성자에 전달한다.
- [x] 실행 중 설정 재조회나 변경을 추가하지 않는다.

## 7. Logging Requirements

### Product Log

- [x] restore primary commit/completed/recovery-required 이벤트가 기존 안정적 이벤트 명칭으로 기록되는지 검증한다.
- [x] 문서 본문, 파일명, 절대 경로, asset bytes를 기록하지 않는다.

### Field Debug Log

- [x] 새 Field Debug Log는 추가하지 않는다. 실패 진단이 필요하면 masked revision과 pending projection 이름만 허용한다.

### Development Log

- [x] 테스트 진단은 assertion으로 표현하고 production 기본 경로에 개발 로그를 추가하지 않는다.

## 8. State Machine Requirements

- [x] 새 상태머신은 만들지 않고 기존 revision mutation 및 projection repair 상태를 재사용한다.
- [x] primary commit 이후 projection publish 실패가 명시적 recovery-required 상태로 남는지 확인한다.
- [x] 재실행이 association 또는 edge를 중복 생성하지 않는지 확인한다.

## 9. TDD Plan

- [x] native 통합 테스트를 먼저 작성하고 현재 구현에서 실패하는 지점을 확인한다.
- [x] 연결, 이전 버전 복원, 첨부 버전 재복원의 정상 경로를 검증한다.
- [x] asset object 보존과 재시작 readback을 경계 조건으로 검증한다.
- [x] 실패 원인이 projection event 누락이면 runtime 경계의 최소 구현만 수정한다.
- [x] 관련 기존 restore, attachment mutation, graph projection 테스트를 다시 실행한다.

## 10. Implementation Checklist

- [x] 실패하는 테스트를 먼저 추가한다.
- [x] 최소 runtime 변경으로 graph reindex를 authoritative revision과 연결한다.
- [x] association, graph, object storage 접근이 adapter/test 경계에만 있는지 확인한다.
- [x] restore product log와 recovery 상태를 보존한다.
- [x] targeted tests와 관련 회귀 테스트를 실행한다.
- [x] `git diff --check`를 실행한다.

## 11. Validation Checklist

- [x] 첨부 변경마다 새 revision이 생성된다.
- [x] 이전 버전 복원 후 association과 graph edge가 제거된다.
- [x] unlink/restore가 asset object를 삭제하지 않는다.
- [x] 첨부 버전 재복원 후 association과 graph edge가 복구된다.
- [x] 재시작 후 durable readback 결과가 동일하다.
- [x] domain/usecase는 외부 프레임워크에 의존하지 않는다.
- [x] 외부 환경 값 재조회와 전역 mutable 설정이 없다.
- [x] Product/Field Debug/Development 로그 정책을 위반하지 않는다.

## 12. Completion Report

- [x] `DesktopDocumentAttachmentMutationRuntime`이 authoritative current pointer를 사용해 idempotent graph reindex work를 요청하도록 수정했다.
- [x] `document_attachment_mutation_runtime_tests.rs`에 attachment restore convergence 통합 테스트를 추가했다. 최초 실행은 연결 후 edge가 0개여서 실패했고, 수정 후 `1 -> 0 -> 1` 및 재시작 readback이 통과했다.
- [x] `cargo test -p cabinet-desktop-shell --test document_attachment_mutation_runtime_tests` 4개, `cargo test -p cabinet-adapters --test local_restore_document_revision_runtime_tests` 4개, 기존 asset graph 회귀 1개가 통과했다.
- [x] `git diff --check`가 통과했다. 전체 `cargo fmt --all --check`는 이번 태스크 외 기존 미정렬 변경을 보고하여, 사용자 변경을 일괄 수정하지 않았다.
- [x] 남은 Phase 3 위험은 runtime projection enqueue 실패의 durable retry 증거와 전체 projection 집합의 revision convergence 검증이다.

## 13. Next Task Decision Hook

- [x] Phase 3의 attachment-only diff, legacy restore, failure injection, startup recovery 증거를 다시 대조한다.
- [x] 누락된 최고 우선순위 항목 하나만 `task019.md`로 정의한다.
- [ ] Phase 3 완료 시 Phase 4 authoritative graph query 계약으로 이동한다.

## 14. Stop Conditions

- [ ] 계획의 최종 목표에 도달했다.
- [ ] 사용자 결정이 필요한 durable schema 변경이 발견되었다.
- [ ] 테스트 환경 또는 필수 플랫폼 권한이 없어 결과를 검증할 수 없다.
