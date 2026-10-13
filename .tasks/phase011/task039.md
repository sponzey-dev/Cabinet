# 작업 039: Bundled Stdio MCP Contract Inventory
Status: Completed

## 목표와 범위
- [x] existing MCP mapper/tool/schema/binary seams를 Phase 4 acceptance criteria와 대조한다.
- [x] listener endpoint decision과 독립적인 smallest MCP task를 고정한다.
- 제외: stdio executable, JSON-RPC framing, resource read implementation, REST listener.

## 방법 선택
- 현재 순간: Phase 3 endpoint policy is user-gated, but Phase 4 preflight contract audit is independent and read-only.
- 대상 언어·실행 단위: server/adapters MCP source, package manifests and tests.
- 지배적 위험: existing mapper/tool test를 bundled executable, stdio framing or actual resource read evidence로 과장하는 것.
- 선택한 방법론·패턴: evidence-first inventory; do not change code or choose endpoint policy.
- 검증 근거·종료 기준: each Phase 4 capability is classified as existing contract seam, absent process boundary or next isolated TDD task.

## 검증
- [x] REVIEW: only in-process `McpKnowledgeSearchTool`, safe argument/output mappers and schema contracts exist; no stdio binary, JSON-RPC parser/framing, initialize/capability, resource read or four-tool registry exists.
- [x] PLAN: after endpoint policy, task040 creates the protocol-neutral MCP registry/capability contract before any stdio process or desktop storage composition.

## 결과
- 변경: 없음 — evidence audit only.
- 확인: legacy server TCP code is neither desktop-local P3 evidence nor an MCP process. Existing mapper tests cannot prove stdout framing, EOF/cancellation, resource read or package execution.
- 문서: no responsibility changed.
- 위험/다음: endpoint decision remains necessary for Phase 3; task040 is pre-stdio registry contract only and can start after policy confirmation.
