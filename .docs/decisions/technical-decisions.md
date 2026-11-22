# 기술 결정

목적: 현재 채택한 기술과 교체 경계의 기준을 소유한다. 기존 결정을 재사용하며 새 dependency·외부 조사·기술 교체를 수행하지 않았다. [제품 방향/DOC-09](product-direction.md), [시스템 구조](../architecture/system.md), [원문 결정 보관본](../archive/2026-11-02/TECHNICAL_DECISIONS.md)을 함께 읽는다. 아래 버전은 당시 선택/저장소 기준이며 최신 upstream 추천이 아니다.

## TD-001 CommonMark link parser

상태: 기존 Accepted 유지. 원 결정일: 2026-07-18.

cabinet-adapters의 LocalMarkdownParser가 pulldown-cmark 0.13.4를 사용해 standard external link·source range를 추출한다. port는 parser-neutral value object만 반환한다. 현재 필요한 event/offset보다 넓은 AST/renderer 결합을 피하기 위해 comrak 대신 선택한 결정을 유지한다.

external relation은 http/https/mailto로 제한하며 URL/credential/query/fragment 원문을 Product/Field Debug Log에 남기지 않는다. domain/usecase/port에 parser vendor 타입을 노출하거나 외부 process/service/manual config를 요구하지 않는다. 이 선택이 UI의 HTML rendering이나 custom Wikilink/asset syntax를 교체하는 것은 아니다.

교체는 동일 parser port를 구현하는 adapter로 한정한다. full GFM AST/renderer가 필요해지면 별도 재평가한다. 보관본의 후보 비교·라이선스/최소 Rust 조사 내용은 당시 자료이며 이번에 재조사한 결과가 아니다.

## TD-002 Local topology renderer and layout

상태: 기존 Accepted 유지. 원 결정일: 2026-07-18.

presentation에서 Sigma3.0.3·Graphology0.26.0·ForceAtlas2 0.10.1을 사용하며 renderer/layout을 별도 owned port로 감싼다. worker generation이 현재 request와 맞을 때만 결과를 적용한다. domain·durable schema·UI DTO에 vendor graph를 노출하지 않는다.

독립 렌더링/배치 경계와 worker 경로 때문에 이 조합을 선택했다. Cytoscape3.34.0은 당시 비교·rollback 후보로 보관한다. dependency pin/lock/provenance·third-party notice는 기존 검토 경계를 유지한다.

nonblank render·latency·stale generation 거부·listener/observer/worker/renderer disposal·WebView를 확인한다. 의미 있는 DOM 목록은 WebGL/worker 실패에도 keyboard/assistive fallback으로 유지한다. 로그는 안정 오류 code·count bucket만 허용한다. 숨은 runtime vendor 선택/환경 변경을 도입하지 않는다.

교체는 owned renderer/layout adapter와 그 실제 회귀/규모 검증을 통과한 뒤 수행한다. 품질 수치는 [품질 목표](../architecture/quality-targets.md)가 소유하며 과거 통과를 최신 source 인증으로 쓰지 않는다.

## TD-003 Root-owned workspace shortcuts

상태: 기존 Accepted 유지. 원 결정일: 2026-07-21.

root composition이 current recent projection에서 계산한 documentShortcuts를 전체 route에 동일하게 주입한다. route는 표시만 하고 임시 검색 결과·선택 문서/Graph/asset으로 재생성하지 않는다. Document 메뉴는 마지막 작업 문서 재개, Search는 명시 action이다.

이 결정은 route 전환 때 같은 sidebar 영역의 의미가 바뀌는 문제를 막기 위한 것이다. user-facing title을 사용하며 내부 ID·파일명·snapshot path를 label로 쓰지 않는다. 검색 결과/route context는 main surface나 inspector에 둔다. Home/Search/Document/Graph/Canvas/Assets/Backup 전체 route 회귀가 필요하다.

되돌리려면 사용자 navigation model을 다시 정의하고 목적/명칭·전체 route 검증을 함께 바꿔야 한다. 단순 route-local 계산 복귀는 허용하지 않는다.

## TD-004 Current editor

상태: 기존 Current Decision 유지. 과거 2026-07-22 CodeMirror-first 방향은 Superseded이며 보관본에만 남는다. 이번 정리일을 새 editor 채택일로 만들지 않는다.

Crepe-backed Milkdown WYSIWYG/Live Preview 단일 기본 surface와 CodeMirror 원문 modal을 사용한다. Markdown source canonical을 공유하며 vendor state/DOM/render rule은 presentation에만 둔다. 기본 편집기를 CodeMirror source/split로 되돌리는 과거 rollback 문구는 현재 계약이 아니다.

이력/diff/restore/link/search의 원본 계약을 유지하기 위한 경계다. 원문 modal의 draft·적용/취소와 unsupported fallback·round-trip은 [문서 계약](../domains/documents/contract.md)이 소유한다. HTML/block tree를 별도 canonical로 저장하는 전환은 승인되지 않았다.

editor 교체는 별도 의도 확인·source 보존·동일 저장/복원/첨부/관계 회귀와 실제 입력 인수를 필요로 한다. 이번 계획에서는 기술 교체 없이 기존 사용성을 검증한다.
