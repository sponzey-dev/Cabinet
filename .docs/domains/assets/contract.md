# 첨부·Assets 계약

목적: REQ-04의 네 유스케이스와 UI·저장 경계를 소유한다. actor는 개인 사용자다. [D1/데이터 정책](../../policies/data-lifecycle.md), [문서 계약](../documents/contract.md), [현재 구현 증거](../../release/evidence.md)를 따른다.

| 계약 ID / 행동 | 입력·전제 | 출력·부작용 | 실패·복구 |
| --- | --- | --- | --- |
| ASSET-REGISTER | platform picker가 선택한 원본을 boundary에서 검증, 대상 문서/expected version·operation | staging→object/metadata 저장→document association. stable asset identity 반환 | 검증 실패/취소는 문서 association·고아 metadata 없음. 부분 저장은 보상 또는 RecoveryRequired |
| ASSET-LINK | 기존 asset identity·현재 문서·expected version·operation | 원본 bytes 중복 저장 없이 association, durable current readback | missing/blocked/conflict는 typed 결과. 같은 operation 중복 association 없음 |
| ASSET-UNLINK | 문서·association·expected version | 해당 current 연결만 제거 | 다른 current Document/Canvas·공유 원본 보존 |
| ASSET-PREVIEW/OPEN | asset identity·허용 capability/정책 | bounded safe preview 또는 명시 native open | 지원 외·누락·손상·열기 실패 안내. 빈 화면을 성공으로 보고하지 않음 |
| ASSET-DELETE-PREVIEW | asset identity·current reference query | 삭제 가능 여부·참조 요약 반환, no-write | current authority 조회 실패면 fail-closed |
| ASSET-DELETE-APPLY | preview와 operation·사용자 확인 | workspace guard 안에서 참조 재확인, journal·원본/metadata/FTS 정리, readback 뒤 완료 | 참조 생김/실패 시 차단·RecoveryRequired. 같은 operation으로 재개 |

기존 Assets 선택으로 다른 문서에 연결하는 경로와 새 파일 등록은 분리한다. 제목·파일 종류·크기·사용 상태·연결 문서를 표시하되 내부 asset/document/version ID, snapshot path, 사용자 원본 절대 경로를 기본 노출하지 않는다. 허용된 사용자용 표시 이름과 로그에 기록 금지된 원본 파일명은 구분한다.

원본 삭제 허용 조건은 D1의 두 current reference count 모두0이다. UI의 연결 목록·부분 page·과거 version·검색 projection만으로 삭제 가능성을 추정하지 않는다. 보관된 current Canvas도 참조다. 전체 writer가 공유 guard에 참여하는 기존 보호를 우회하는 새 경로를 만들지 않는다.

## 등록 상태 전이

| 현재 상태 / 이벤트 | Guard·요청 | 다음 상태 | 실패/취소 |
| --- | --- | --- | --- |
| Selected / 등록 요청 | 파일 capability·형식·크기 검증 | Validating | Failed/Cancelled, association 없음 |
| Validating / 검증 통과 | owned staging 요청 | Staging | Failed/Cancelled, 임시 소유 자원만 정리 |
| Staging / 준비 완료 | hash·원본/metadata 저장 port 요청 | Storing | Failed 또는 RecoveryRequired |
| Storing / 저장 완료 | expected version·operation으로 연결 요청 | Associating | 보상 또는 RecoveryRequired, 고아 참조 방지 |
| Associating / durable 검증 | current association·object/metadata 일치 | Completed | RecoveryRequired, 성공 표시 금지 |

원본 삭제는 기존 claim/journal 단계와 restart recovery를 유지한다. 이미 durable 삭제 단계에 진입한 요청을 UI 취소만으로 사라지게 만들지 않는다. 오류는 안정적인 code·가능한 재시도/복구 행동으로 전달한다. source bytes를 Product/Field Debug Log에 남기지 않는다.

## UI·검증

첨부 inspector는 이미지의 원래 크기가 panel 레이아웃을 넘기지 않게 한다. 미리보기·metadata·연결/삭제 action이 좁은 창에서도 읽히고 클릭/keyboard로 도달해야 한다. 확대/미지원 파일도 원본 데이터와 다른 영역을 손상시키지 않는다. 실제 크기와 overflow 조건은 기존 browser 회귀 및 같은 artifact 사람 확인으로 판정한다.

[CASE-MAC-003](../../plans/macos-personal-readiness.md)은 새 등록→공유 연결→preview/open→한 연결 해제를 확인한다. CASE-MAC-006은 참조 차단·참조0 삭제·history/기존 backup 보존·missing restore no-write를, CASE-MAC-008은 synthetic 실패→같은 요청 재시도→재시작 뒤 object/metadata/FTS/journal exact 결과를 확인한다. “실패 안내가 보임”만으로 저장 일관성을 통과시키지 않는다.

메타데이터 조회의 budget과 fixture는 [QUAL-07](../../architecture/quality-targets.md)을 참조한다. 첨부 형식/크기 확대·OCR·원격 WebDAV 등은 이 계약을 통해 자동 승인되지 않는다.
