# 작업 062: MCP Personal-Local Composition Boundary
Status: Completed

## 목표와 범위
- [x] desktop-local app data root에서 search/read/related/recent port set을 조립할 최소 platform composition boundary를 확정한다; trusted MCP context는 caller injection으로 유지한다.
- [x] composition은 raw path/config/token을 MCP payload·stdout·usecase에 노출하지 않고, storage initialization/lock failure를 safe outcome으로 분리한다.
- 제외: stdio process replacement, resource methods, REST listener, package placement, audit/rate side effect execution.

## 방법 선택
- 현재 순간: operation-capable session is I/O-free but no server-side personal-local port composition exists.
- 대상 언어·실행 단위: desktop/platform composition boundary and server MCP session construction.
- 지배적 위험: server adapter importing concrete desktop storage internals or bypassing current catalog/FTS5/relations/change authority.
- 선택한 방법론·패턴: inspect existing desktop knowledge runtime seams, then RED a composition contract with explicit path/config/context injection.
- 검증 근거·종료 기준: a focused composition test proves all four port calls originate from the same initialized personal-local workspace and no storage locator reaches MCP JSON.

## 검증
- [x] RED: platform test could not import the absent `personal_local_knowledge_ports` module.
- [x] GREEN: one selected-projection port set opens and exercises search/read/related/recent on the same empty app-data root (1).
- [x] REFACTOR: server only consumes port traits; platform owns FTS5/filesystem construction and lock mapping.
- [x] DOCS: platform source index records the composition boundary.
- [x] REVIEW: server integration test confirms app-data root, projection filename and current-store directory do not reach MCP JSON.

## 결과
- 변경: `PersonalLocalKnowledgePorts` with four mutex-protected current-knowledge port implementations.
- 테스트: platform ports PASS (1); server MCP composition non-disclosure PASS (1).
- 문서: `crates/cabinet-platform/src/source.md` updated.
- 위험/다음: runtime must accept an injected operation-capable session before the process can use these ports.
