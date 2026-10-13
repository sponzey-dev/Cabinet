# 작업 024: current-only 검색 projection과 복구
Status: Completed

## 목표와 범위
- [x] Current 문서·asset의 생성/수정/삭제/복원 이후 검색 projection이 canonical current 상태만 노출하는지 확인한다.
- [x] stale/retryable projection work와 workspace 재시작에서 삭제·이전 버전이 검색 결과로 부활하지 않는지 확인한다.
- [x] 선택된 FTS5 index와 generation이 손상·재구축 중 fail-closed를 지키고, 검증된 recovery 후에만 검색 runtime을 노출하는지 확인한다.
- 제외: REST/API 동작, 신규 endpoint, UI 변경, package/RC·다른 컴퓨터 검증.

## 방법 선택
- 현재 순간: Phase 6 종료 후 Phase 7 REQ-11/21에 진입. 기존 인덱스는 current-only FTS5, version-guarded projection worker, durable repair/recovery와 bounded cursor를 제공한다.
- 대상 언어·실행 단위: Rust usecase/adapter/platform와 Tauri 통합 테스트; 격리 synthetic profile만 사용.
- 지배적 위험: 비동기 projection의 순서 역전 또는 재시작/rebuild가 stale current 문서·asset을 검색 결과에 되살릴 수 있다.
- 선택한 방법론·패턴: source index와 실제 구현을 확인하고 실패 테스트를 먼저 실행한다. 공백이 없으면 production 코드를 바꾸지 않고 증거로 닫는다.
- 검증 근거·종료 기준: focused usecase, durable adapter/index, Tauri restart/recovery 테스트 통과; `git diff --check` 통과; 사용자 데이터·Keychain 미사용.

## 검증
- [x] BASELINE: exact source/test 범위와 현재 dirty worktree ownership을 확인한다.
- [x] RED: 기존 계약 테스트에서 공백이 확인되지 않아 새 실패 테스트가 필요하지 않았다.
- [x] GREEN: focused test suites 통과; 제품 소스 변경 없음.
- [x] REFACTOR: 동작 변경이나 정리가 필요하지 않았다.
- [x] DOCS: 기존 source indexes가 현재 implementation 경계와 일치함을 확인; source 수정 없음.
- [x] REVIEW: focused regression 통과; 합성 fixture만 사용하고 `git diff --check` 수행.

## 결과
- 변경: 제품 source 변경 없음; source-level 계약에서 결함을 찾지 못했다.
- 테스트: Tauri search/projection/recovery 12 passed (v2 release-only latency test 1 ignored); FTS5 23; usecase freshness/generation/recovery/reconcile/writer 16; restore/asset worker/recovery 6; durable asset queue/recovery 3; native repair runtime 3. 총 63 passed, 0 failed, 1 ignored.
- 문서: task024 결과만 기록. source index는 이미 정확하며 Phase 7 종료 시 주요 문서를 통일한다.
- 위험/다음: 이 task의 결과는 검색 projection의 기능·복구 증거이며 성능 인증이 아니다. REST auth/audit/rate 경계와 UI/REST parity 및 local-10k release-mode 성능은 후속 Phase 7 task로 분리한다.
