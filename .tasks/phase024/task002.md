# 작업 002: 직접 Assets 연결의 canonical 참조 일관성
Status: Completed

## 목표와 범위
- [x] direct Assets link/unlink가 canonical revision/Ready marker/association을 같은 version에 맞춘다.
- [x] 재시작 후 complete current reference count가 link 1/unlink 0으로 일치하며 원본/history를 보존한다.
- 제외: 나머지 writer 전체 조립, original-delete UI/package.

## 방법 선택
- 현재 순간: direct current coherence와 legacy NoChange의 Known-empty 승격을 검증했다. Native fixtures는 기존 bootstrap migration 순서에 맞춘다. 개별 Assets history adoption은 전체 migration authority와 충돌 위험이 있어 사용하지 않는다.
- 대상 언어·실행 단위: Rust native runtime/LocalMutateDocumentAttachmentsRuntime.
- 지배적 위험: 참조 불일치로 unrelated 원본 삭제까지 영구 차단하거나 current history 유실.
- 선택한 방법론·패턴: actual complete reader 재현 TDD, expected version/document lock, 기존 append-only attachment usecase 재사용.
- 검증 근거·종료 기준: direct link/unlink→restart→current reader count 및 version/history 일치, 기존 native guard 회귀.

## 검증
- [x] RED: direct link/legacy NoChange actual reader ProjectionNotReady, reserved old reference 우회 및 invalid complete-query bound false-empty 재현.
- [x] GREEN: unknown→known 상태 변경을 append하고 complete baseline/capacity preflight 및 import 결과 매핑 검증.
- [x] REFACTOR: 동일 pure transition을 사전 검증에 재사용; 영향 회귀 통과.
- [x] DOCS: 주요 5개 문서/plan, domain/usecase/adapter source index와 public 계약 동기화.
- [x] REVIEW: claim lifetime/full scope/no-write/retry identity 확인, diff whitespace 및 source path 검사 통과.

## 결과
- 변경: direct link/unlink를 canonical mutation으로 연결, 같은 authority에서 full old/new scope 재검증. 기존 bootstrap migration을 사용하고 Assets에서 별도 이력 이관을 하지 않는다.
- 테스트: normal-bootstrap native 4 suites 48/48 PASS. core guard 8/8 및 complete query bound/actual claim adapter focused 검증 PASS. `direct_unlink_of_unlinked_asset_leaves_complete_empty_current_metadata` exit 101/ProjectionNotReady; 의도된 새 RED다.
- 추가 검증: domain snapshot 5/5, usecase mutation 8/8, local attachment runtime 12/12 PASS; native Assets/import/attachment/migration 49/49 PASS 및 import mapping 변경 후 native import 16/16 PASS (`cargo test -p <package> --test <suite> --locked --offline`). legacy metadata/import 회귀 RED 확인 뒤 GREEN. Known no-op 비중복과 한도 초과 no-write 유지.
- 문서: 주요 5개 문서 및 plan/source indexes 동기화; plan 9,734자/98줄, source path 및 git diff --check PASS.
- 위험/다음: direct 수직 경로만 완료다. task003에서 revisioned entry의 metadata preflight/full scope/commit/handoff를 공통 authority에 연결한다. import outer publish와 startup recovery 등 전체 참여는 아직 남아 있다.
