# Task 050. Phase 6 종료 감사와 macOS 릴리스 증거 재검증

## 1. Task Purpose
- [x] 새 기능 없이 Phase 6 종료 조건과 Phase 7의 현재 macOS 로컬 범위 릴리스 증거를 재실행한다.
- [x] plan 완료 여부를 self-reported flag가 아닌 독립 산출물로 판단한다.
- [x] 완료 후 미충족 gate가 없으면 현재 plan을 완료로 판정한다. 전체 Rust gate에서 캔버스 시작 복구 결함을 발견했으므로 이 태스크에서는 완료 판정을 보류했다.

## 2. Current Context
- [x] attachment와 topology 기능 태스크 001~049가 누적 구현되었다.
- [x] 최신 desktop 회귀는 399/399, visual baseline과 native preference round-trip은 통과했다.
- [x] 타 OS, server, SaaS, collaboration은 deferred_future이며 gate에서 제외한다.

## 3. Scope
### Included
- [x] topology 1k/5k/10k scale budget과 query/render p95를 재측정한다.
- [x] security log scan, packaged macOS UI/restart evidence를 재검증한다.
- [x] plan Phase 6/7 done criteria와 evidence artifact를 대조한다.
### Excluded
- [x] 기능 코드 변경을 포함하지 않는다.
- [x] 수동 macOS 파일 dialog 승인 자체를 자동 통과 처리하지 않는다.

## 4. Functional Units
### Functional Unit 1
- [x] 성능과 renderer resource budget을 fail-closed validator로 검증한다.
- [x] p95 조건과 fixture 규모를 결과에 남긴다.
### Functional Unit 2
- [x] production log/UI 민감 정보와 Development Log 기본 포함 여부를 검사한다.
- [x] clean-profile packaged restart readback을 검증한다.
### Functional Unit 3
- [x] 모든 결과를 plan done criteria에 매핑하고 남은 수동 확인을 분리한다.

## 5. Architecture Notes
- [x] release scripts는 제품 규칙을 복제하지 않고 public boundary와 evidence를 조합한다.

## 6. Configuration Rules
- [x] built-in defaults와 explicit fixture만 사용한다.

## 7. Logging Requirements
- [x] Product/Field Debug/Development 3단계 정책 감사 결과를 확인한다.

## 8. State Machine Requirements
- [x] 독립 gate 하나라도 실패하면 plan complete로 판정하지 않는다.

## 9. TDD Plan
- [x] existing validator tests를 먼저 실행한다.
- [x] 실제 evidence producer를 실행하고 같은 validator로 재검증한다.

## 10. Implementation Checklist
- [x] scale/performance/security/package/restart 명령을 실행한다.
- [x] diff check와 artifact freshness를 확인한다.
- [x] plan 달성 여부를 기록한다.

## 11. Validation Checklist
- [x] p95 300ms와 topology scale budget이 통과한다.
- [x] renderer route dispose resource가 0이다.
- [x] 민감 정보가 evidence와 production UI에 없다.
- [x] clean-profile package가 restart readback을 통과한다.

## 12. Completion Report
- [x] topology scale은 1k/2k, 5k/10k, 10k/20k node/edge fixture에서 통과했고 mapping p95 최대 5.826ms, browser ready 최대 172.4ms, input 최대 26.9ms였다.
- [x] native query p95 최대 63.807ms, query+render p95 최대 66.257ms로 모든 사용자 조회가 300ms 이내였다.
- [x] desktop 회귀 400/400, Phase 015 visual baseline 4 viewport/2 crop/50 transition, current security scan 5/5를 통과했다.
- [x] packaged macOS smoke는 200 sample, p95 32ms, error 0, action 112, durable readback 40으로 import/current/document/restart readback을 통과했다.
- [x] 패키지 검증 중 authoritative current pointer를 재색인 상태 조회가 읽지 못하던 결함을 수정하고 첨부 완료 상태를 durable readback으로 확인했다.
- [x] `cargo test --workspace --all-targets`에서 `canvas_performance_tests`의 `CANVAS_GRAPH_STARTUP_RECOVERY_FAILED`를 발견해 전체 gate는 실패로 기록했다. 원인은 text-only edge까지 topology relation limit에 포함한 것이며 Task 051로 넘겼다.
- [x] 자동화로 대체하지 않은 실제 macOS 파일 dialog 수동 확인은 release candidate 수동 gate로 남겼다.

## 13. Next Task Decision Hook
- [x] 자동 gate 실패 원인 하나만 Task 051로 분리했다.
- [x] Task 051/052 전체 회귀 통과 후 사용자 수행 수동 file-dialog 확인만 남았음을 명시했다.

## 14. Stop Conditions
- [x] 실제 macOS file dialog를 사람이 확인해야 하는 수동 gate에 도달했다.
