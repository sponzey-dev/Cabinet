# 문서·이력 계약

목적: REQ-02/03/05~08의 현재 사용자 동작과 command/query 경계를 소유한다. 주체는 개인 사용자이며 UI/native adapter는 usecase DTO를 전달한다. 보존·삭제 정책은 [DATA-01~10](../../policies/data-lifecycle.md), 기술 선택은 [TD-004](../../decisions/technical-decisions.md#td-004-current-editor)를 따른다.

## 입력·결과·부작용

| 계약 ID / 행동 | 입력·전제 | 결과·부작용 | 실패·경계 |
| --- | --- | --- | --- |
| DOC-CREATE/SAVE | canonical Markdown, 기존 문서는 정확한 current version·operation. 저장 중/충돌 상태 구분 | version/current·첫 줄 제목·링크/검색/Graph·association을 동일 version에 연결, durable readback 뒤 성공 | stale/실패를 성공 표시하지 않음. unsaved 내용과 재시도 경로 보존 |
| DOC-CURRENT | current identity·조회 context | current catalog authority에서 exact current 내용·metadata | history/pointer만 남은 문서는 not-found. history 전체 스캔 금지 |
| DOC-HISTORY/VERSION | 문서·page/cursor 또는 명시 version | immutable history page 또는 정확한 snapshot | corrupt/missing은 typed 오류. current와 별도 path |
| DOC-DIFF | current↔명시 version 또는 명시 version↔version의 구분된 입력 | line sequence diff와 첨부 association 차이. 줄 삽입 후 동일 suffix 유지 | 잘못된 version/범위 거부. 입력 순서 결정적. 원문 로그 금지 |
| DOC-RESTORE-PREVIEW | 문서·target version | read-only preview, expected current·변경/첨부 차이·가능 여부 | missing originals는 차단 사유. preview 자체 write 없음 |
| DOC-RESTORE-APPLY | preview의 expected current·target·idempotent operation | guard 통과 후 새 version append·current 전환·projection·durable readback | stale는 Conflict no-write, missing은 BlockedMissingAssets no-write, 부분 실패는 RecoveryRequired |
| DOC-DELETE-CURRENT | 저장 완료·exact expected version·제목 기반 사용자 확인 | current projection 제거→DocumentDeleted fan-out→current pointer 정리, 이후 빈 Document route·root 목록/Graph refresh | guard conflict no-write. fan-out/pointer 실패 시 RecoveryRequired·같은 expected 요청 재개. history/공유 원본 보존 |

문서 제목은 **첫 번째 물리적 줄**에서 heading marker를 제거해 파생하며 유효 문자가 없으면 “제목 없는 문서”다. 별도 title field를 편집하거나 첫 비어 있지 않은 줄을 찾는 규칙으로 바꾸지 않는다. 생성·저장·복원이 같은 규칙을 쓰고 Home·검색·Graph·Canvas·연결 문서가 같은 current title을 본다.

문서 최초 생성 시각은 검증된 revision1 metadata가 authority다. current projection에서 불변 메타데이터로 보존하며 legacy 누락은 unknown이다. 파일 시각/현재 시각/UI 관찰로 추정하거나 Graph 순서를 위해 history를 매번 스캔하지 않는다.

## 편집·탐색 presentation

빠른 입력은 ⌘Enter 또는 “Inbox에 저장”으로 durable 저장이 성공한 뒤 해당 입력 창을 숨긴다. 다음 명시 단축키/메뉴 요청은 같은 창을 재사용하며 빈 입력칸에 초점을 둔다. 저장 실패에는 창과 입력을 유지한다. 저장 성공 뒤 창 숨김만 실패했다면 이미 저장됐음을 알리고 창 숨김만 재시도하며, 문서를 다시 저장하지 않는다. 자동으로 새 빠른 입력 창이나 문서를 열지 않는다.

기본 surface는 Milkdown/Crepe WYSIWYG/Live Preview이며 Markdown의 presentation adapter다. ProseMirror 내부 상태를 canonical 저장소로 삼지 않는다. CodeMirror 원문 modal은 분리 draft에서 편집하며 “적용”만 기존 canonical 경로로 전달한다. “취소”/Escape는 current 문서를 바꾸지 않는다.

원문 적용 클릭은 최신 입력을 반영한 초안을 고정하고 즉시 `적용 중…`·상태 안내/aria-busy를 표시한다. 진행 중에는 재적용·편집·취소/Escape와 뒤쪽 본문 저장 단축키를 막으며 같은 초안을 한 번만 전달한다. 피드백을 화면에 반영한 뒤 기존 canonical 적용 콜백을 실행하고, 성공하면 닫고 원문 버튼으로 초점을 복귀한다. 실패에는 초안을 보존하고 안전한 안내와 재시도를 제공한다. unmount 또는 적용 전 canonical 문맥 변경은 예약된 stale 적용을 막는다. 인위적인 최소 로딩 시간/가짜 진행률이나 자동 durable 저장을 추가하지 않는다.

첨부 등록·연결·해제가 같은 본문으로 current version을 append하면 열린 편집기는 해당 current readback을 다음 저장의 expected version으로 반영한다. 이미 저장된 본문과 readback 본문이 같은 경우에만 미저장 draft·편집 revision을 그대로 보존해 기준 version을 전환한다. 진행 중인 저장, 다른 문서/늦은 응답, 본문까지 바뀐 current를 자동으로 덮어쓰거나 draft를 저장 완료로 표시하지 않는다. 이미지 reference 추가는 이 동기화 뒤 기존 문서 저장 경로로 수행한다.

빠른 입력에서 저장한 일반 줄바꿈(LF)은 문서를 다시 열어도 화면의 줄바꿈으로 표시한다. Milkdown의 inline break 표시를 위해 canonical source에 공백·빈 줄·HTML을 추가하거나 저장 계층의 내용을 변경하지 않는다.

다른 문단의 편집으로 변경하지 않은 paragraph의 줄 첫머리 `#태그`를 `\#태그`로 바꾸지 않는다. 기존 canonical source와 대조해 exporter의 hash escape만 달라진 paragraph를 복원하며, 명시적으로 escape한 일반 문구·코드 블록은 태그로 변환하지 않는다. 원문 편집의 명시적 변경은 기존 적용 경로를 따른다.

지원하지 않는 block/link/asset/code/blockquote/callout/raw HTML은 손실 없이 보존하고 안전한 표시와 “원문에서 편집”으로 연결한다. round-trip에서 지원하지 않는 원문을 조용히 삭제·재작성하면 불합격이다.

본문 asset reference의 preview가 없으면 첨부 파일에서 연결을 확인하도록 안내한다. 연결 해제 후 남은 Markdown reference를 삭제하거나 실제 요청이 없는 상태를 계속 로딩 중으로 표시하지 않는다. 이 안내 역시 presentation이며 registry round-trip은 원래 stable asset reference를 보존한다.

미완성 `[[` 추천은 workspace의 bounded indexed title query를 사용한다. 최대8개, 첫 줄 제목·안전한 group breadcrumb만 표시한다. 중복 제목은 임의 연결하지 않고 선택 불가 이유와 제목 구분 방법을 목록 상단에 안내한다. 한글 조합 중에도 추천과 입력 중 안내를 표시하되 조합이 끝날 때까지 추천 선택을 막고, 오래된 응답은 무시한다. 조합 완료 후 keyboard/pointer/listbox 선택이 활성 범위를 한 번만 바꾸게 한다.

Tree 제목 조회는 정상 문서 수명주기가 갱신하는 current link-title catalog와 bounded current metadata/pointer를 사용하며 조회 중 body/history를 스캔하거나 index를 복구하지 않는다. NFC/NFD 후보는 같은 문서 identity를 중복 제거한 뒤 제목의 중복 여부를 함께 판정한다. 64개 조회 창 밖에 결과가 남아 제목의 유일성을 확인하지 못하면 선택을 막고 제목을 더 입력하도록 안내한다. 원문에 있는 문서가 없다는 안내로 손상·누락된 current index를 숨기지 않는다.

Home/Search/Document/Graph/Canvas/Assets/Backup의 최근 문서는 root-owned 목록이다. route selection·검색 page·현재 asset으로 바꾸지 않는다. Document 메뉴는 마지막 작업 문서를 재개하며 명시 Search action만 검색으로 이동한다. 삭제 성공 전 열린 문서·route selection·Local Graph center를 지우지 않는다. 실패는 현재 상태를 보존하고 retryability를 안내한다.

## 복원 상태

| 현재 상태 / 이벤트 | Guard | 다음 상태·요청 | 실패 |
| --- | --- | --- | --- |
| Previewing / preview 준비 | target 존재·read 권한 | PreviewReady, 예상 current와 변경 반환 | Failed/Cancelled, write 없음 |
| PreviewReady / 적용 | expected current 일치·필수 asset 존재 | Applying, operation claim·append 요청 | Conflict/BlockedMissingAssets, write 없음 |
| Applying / append·current 전환 | 같은 operation·workspace guard | Verifying, projection/association 및 readback 요청 | RecoveryRequired. current 전환 실패면 이전 current 유지 |
| Verifying / 일치 확인 | 내용·제목·version·association·projection 일치 | Completed | RecoveryRequired/Failed, 성공 위장 금지 |
| RecoveryRequired / 동일 요청 재시도 | 기존 operation/guard 검증 | 남은 단계 재개, 중복 append 없음 | typed 오류와 재시도 가능 여부 |

Cancelled는 부작용 전 허용 취소다. durable write가 시작된 후에는 취소 표시만으로 완료/복구 필요 상태를 지우지 않는다. 상태 전이 결정은 pure domain/usecase, I/O는 port 요청 뒤 수행한다. Product Log에는 상태·안정 error code·correlation만 남긴다.

## 검증 연결

- [CASE-MAC-002/004](../../plans/macos-personal-readiness.md): 한글 조합·추천·원문 적용/취소·fallback·route 재개.
- CASE-MAC-005: 동일/빈/중간 줄 삽입·삭제/첫 줄/긴 줄/한글 Unicode diff, preview no-write·stale conflict·append-only 복원.
- CASE-MAC-006~008: current 삭제·missing-asset 차단·부분 실패 재시도·재시작 일관성.
- 성능은 [QUAL-01~06](../../architecture/quality-targets.md)의 경계별 fixture로 측정한다.

현재 파일 기반 이력은 DOC-09에 따라 유지한다. 투명한 이력을 제공한다는 목표를 Git 기술 도입 여부와 동일시하지 않는다.
