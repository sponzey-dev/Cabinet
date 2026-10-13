# 작업 003: restore startup recovery의 common mutation authority
Status: In Progress

## 목표와 범위
- [ ] restore startup의 claimed/pending/committed 복구가 actual Root→Doc lease 안에서 후보와 old/new 참조 scope를 재검증한다.
- [ ] busy/reserved/unknown은 pointer/association/projection/journal을 보존해 유예하고 해제 후 같은 operation에서 복구한다.
- 제외: 일반 current/restore command, Canvas/Search/backup, 삭제 runtime/Assets/package.

## 방법 선택
- 현재 순간: recovery는 후보 scan 뒤 Doc lock만 잡고 version publish, association/projection/pointer를 변경한다.
- 대상 언어·실행 단위: Rust local recovery adapter 및 actual synthetic restore-crash fixture.
- 지배적 위험: 삭제 reservation 중 과거 첨부 재연결 또는 publish와 복구 경합.
- 선택한 방법론·패턴: actual OS claim/reservation TDD, bounded discovery와 authoritative reload 분리, Root→Doc 순서/explicit scope.
- 검증 근거·종료 기준: busy/reserved no-write 및 deferred app-start, old/new/legacy preimage 완전 검증, release 후 retry와 기존 restore/restart 회귀.

## 검증
- [x] RED: partial restore fixture의 actual claim 충돌에서도 previous association/current 복구가 진행됨; targeted exit101 재현.
- [ ] GREEN: authoritative reload와 scoped common guard, exact current/revision 불변식 유지.
- [ ] REFACTOR: 필요한 작은 분리와 영향 회귀.
- [ ] DOCS: recovery output/공개 계약/source indexes 및 주요 문서.
- [ ] REVIEW: lease lifetime·newer-current no rollback·unknown no false-empty·handoff 경계.

## 결과
- 변경: Pending
- 테스트: `cargo test -p cabinet-adapters --test local_restore_projection_recovery_runtime_tests restart_repairs_partial_attachment_projection --locked --offline` FAIL(exit101, 예상 RED); cabinet-restore-startup-claim-red.gWE5vCG7ir.
- 문서: Pending
- 위험/다음: Native derived handoff까지 같은 authority를 유지한다. committed replay의 missing current catalog→hidden path fallback(lib adapter:197)도 삭제 문서 재노출 위험이며 별도 재현으로 검증한다. 일반 restore/current writer와 전체 삭제는 미완료.
