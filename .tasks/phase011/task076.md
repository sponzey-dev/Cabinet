# 작업 076: Direct Stdio Current-Read Write-Safety Evidence
Status: Blocked

## 목표와 범위
- [x] configured direct reader가 concurrent replacement의 coherent snapshot을 보장하지 못하는 architecture evidence를 확정한다.
- [ ] user-approved IPC broker 뒤에서 a complete desktop-owned current snapshot read를 구현·검증한다.
- 제외: desktop-owned stdio delivery, IPC broker, write MCP tool, REST listener.

## 방법 선택
- 현재 순간: `LocalDocumentRepository::put_current` writes metadata then body as separate atomic files; `Fts5KnowledgeReadAdapter` calls `get_current_by_id`, which reads the two files sequentially with no version guard/retry/shared lock.
- 대상 언어·실행 단위: Rust `cabinet-server` actual child-process integration test plus existing local document repository.
- 지배적 위험: probabilistic write-race test가 pass해도 the missing coherent-snapshot contract를 증명하지 못하는 것.
- 선택한 방법론·패턴: canonical writer/reader ordering을 직접 검토하는 characterization; transport coordination은 user-approved IPC boundary로만 추가한다.
- 검증 근거·종료 기준: IPC approval 후 snapshot/version contract와 actual package-client regression을 RED로 고정한다.

## 검증
- [x] RED: source characterization shows a metadata/body mixed generation can be observed between sequential atomic writes/reads; a stress-only process test could not prove absence of this race.
- [ ] GREEN: IPC-backed focused concurrent read/write process test awaits user approval.
- [x] REFACTOR: no unsafe production coordination or probabilistic test was retained.
- [x] DOCS: plan decision gate now records the direct-read failure; production source documentation is unchanged.
- [x] REVIEW: code evidence is limited to canonical writer/read adapter; no IPC/broker/write scope was inferred or implemented.

## 결과
- 변경: no production source; `.tasks/plan.md` records the confirmed direct-read limitation.
- 테스트: deterministic architecture characterization: `local_document_repository.rs:108-119` writes metadata/body separately; `fts5_knowledge_read.rs:40-50` reads them sequentially without generation guard. No stress test is accepted as proof of safety.
- 문서: `.tasks/plan.md` updated; source index unchanged because implementation responsibility did not change.
- 위험/다음: user must approve the explicitly scoped app-local IPC broker before package MCP delivery/readback can continue.
