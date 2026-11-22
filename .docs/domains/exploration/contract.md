# 검색·Graph·Canvas·공통 탐색 계약

목적: REQ-03/09~11의 현재 authority와 presentation 불변식을 소유한다. 신규 기능은 추가하지 않는다. [시스템](../../architecture/system.md), [TD-002/003](../../decisions/technical-decisions.md), [품질 목표](../../architecture/quality-targets.md)를 적용한다.

## 조회와 authority

| 계약 ID | 입력·결과 | 규칙·실패 |
| --- | --- | --- |
| EXP-SEARCH | explicit query·page/cursor·local access context → current 결과·안전 제목·version/continuation | FTS5 indexed 조회. 빈 성공/중복/잘못된 cursor 금지. 손상은 typed 오류, 전체 본문/권한 후처리 스캔으로 숨기지 않음 |
| EXP-RELATED | current 문서 → outgoing/incoming 링크·백링크 | current relation과 current catalog 결합. 삭제 문서 재노출 금지 |
| EXP-GRAPH | Global 또는 선택 current 문서 중심 Local·명시 filter | 문서 node=current catalog, edge=current relation projection. fixture·남은 pointer·recent로 topology 추정 금지 |
| EXP-CANVAS | canvas identity/revision·node/edge/geometry/viewport command | durable revision store와 readback. 저장 conflict/손상은 명시, 빈 Canvas로 덮어쓰지 않음 |
| EXP-HOME | root recent와 current Graph 요약 | 지식 지도 최대6개를 결정적으로 요약, 전체 화면으로 Global 이동. 설정/카메라/자동배치 제어 중복 없음 |

고아는 살아 있는 edge가 없는 current 문서다. 기본 포함하며 설정으로만 숨긴다. existing-only는 없는 current/unresolved node와 해당 edge를 함께 제거한다. candidate/filtered count는 backend가 동일 snapshot에서 계산한다. UI가 ID/path/body/현재 page로 추정하지 않는다.

Local의 깊이1/2는 current 중심 문서에서 각각 한/두 단계의 주변 문서 관계를 읽으며 방향은 각 단계에서 적용한다. source-owned projection은 source의 current version과 일치해야 한다. 삭제된 중심은 not-found, 삭제된 endpoint와 그 edge는 제외하며 stale/missing projection은 부분 결과의 degraded 상태로 알린다. node/edge 한도는 정상 필터다. incoming 후보는 기존500개 query 한도 안에서 읽고 내부 한도 때문에 남은 후보를 확인하지 못하면 degraded로 표시한다. count는 실제 읽은 bounded 후보 집합 기준이며 workspace 전체 개수로 표시하지 않는다. 조회는 projection을 수정하지 않는다.

백링크 목록은 current source 존재·정상 Graph projection과 exact current version·source-owned 문서 링크의 target을 함께 확인한다. 최신 Graph에 해당 관계가 없으면 오래된 index 후보는 제외한다. source authority가 missing/stale/unhealthy이면 빈 현재 목록으로 성공하지 않고 기존 retryable projection 오류를 반환한다. 삭제 source는 제외하고 삭제 target은 not-found다. 필터된 page가 비어도 raw continuation을 보존하며 조회가 index를 복구·재작성하지 않는다.

## Graph metadata와 표시

- 태그 authority는 current canonical Markdown을 parser port로 해석한 bounded metadata다. inline #태그와 #상위/하위를 소문자·문서 순서 중복 제거, 최대64개·태그당96자로 제한한다. heading marker/숫자 전용/inline·fenced code/Markdown link 안 값은 제외한다.
- visual filter와 group은 같은 pure safe-query parser/matcher를 사용한다. 표시 문자열 및 tag:<태그>만 검색하며 tag는 exact와 하위만 일치한다. malformed는 fail-closed. identity/path/body 검색 금지.
- enabled group은 priority 순 첫 일치 색상을 적용한다. center/selection/muted 강조를 덮지 않으며 layout을 재시작하지 않는다.
- 태그 노드는 Global/Local mode별 기본 비활성이다. 활성 시 presentation에서 중복 제거된 비탐색 #태그 노드/관계로 확장한다. canonical projection·document/candidate count는 불변이다.
- 시간순 보기의 표시 단계에서도 활성 태그는 표시된 문서의 관계로 함께 보여 준다. 태그 때문에 문서의 시간순 단계 수를 늘리거나, 숨겨진 문서만의 태그를 먼저 노출하지 않는다.
- 라벨 흐림0~200%는 zoom-aware 화면 node-size threshold다. center/selection/이웃 강조/pin label을 숨기지 않는다. appearance/camera 변경은 topology·position·layout generation을 바꾸지 않는다.
- force의 중앙 정렬/반발력/연결 강도/거리는 하나의 pure bounded mapper로 gravity/scaling/attraction·convergence/seed scale에 대응한다. 같은 강도에서 거리 증가가 attraction을 낮춘다. invalid 묶음은 전체 기본값으로 fail-closed.
- 시간순 보기는 알려진 생성 시각+stable identity 순서다. unknown legacy/non-document는 baseline, edge는 양 끝 가시성에 따른다. pause/resume은 위치 유지, 완료/reset은 전체 복원. camera·node key·position·원본·preference 변경 금지. reduced motion은 반복 animation 없이 완료 상태다.

## Canvas·공통 shell interaction

Canvas는 생성/이름/보관·node/edge/geometry/viewport를 durable하게 저장한다. single click·Enter/Space는 선택이며 명시적 열기만 문서/첨부로 이동한다. hover/focus는 이웃/edge 강조다. 우클릭/Shift+F10 메뉴는 현재 target의 가능한 선택·열기만 제공하며 그 자체로 geometry/revision을 변경하지 않는다. 보관된 current Canvas도 첨부 참조 authority에 포함된다.

보관된 Canvas만 남은 세션에서도 목록에서 선택해 읽기 전용으로 열 수 있다. 아직 열지 않은 항목을 이미 선택한 것처럼 표시하거나, 보관된 목록이 있는데 Canvas가 없다고 안내하지 않는다. 열기만으로 active selection을 영속 변경하거나 보관을 해제하지 않는다.

renderer/layout은 별도 adapter이며 worker 결과는 generation이 맞을 때만 적용한다. WebGL/worker 실패에도 의미 있는 keyboard/assistive DOM 목록을 남긴다. dispose는 timer/listener/observer/worker/renderer를 해제한다. vendor graph를 canonical 데이터로 삼지 않는다.

전체 route는 root-owned 최근 문서를 공유한다. Document는 마지막 작업 문서를 재개하고 Search는 explicit action이다. 일반 UI에 내부 ID/path를 label로 사용하지 않는다.

미해결 링크의 Native label이 사용자가 입력한 대상 이름과 같으면 presentation에서 `미해결 링크: 대상 이름`으로 구분해 표시한다. 대상 문자열이 곧 미해결 node identity인 경우에도 renderer의 내부 식별자 fallback 방지 검사 때문에 문서 전체 화면이 실패하지 않아야 한다. canonical 링크/identity·edge·비탐색 상태는 유지하며 문서/첨부의 내부 ID label guard를 완화하지 않는다.

[CASE-MAC-003/004/006/007](../../plans/macos-personal-readiness.md)에서 같은 synthetic 문서를 route 전환·삭제·복원·재시작해 authority·열기/선택·제목/목록을 확인한다. 규모·성능은 QUAL-04~08/13과 실제 WebView 계약으로 측정하며 사람의 인수를 대신하지 않는다.
