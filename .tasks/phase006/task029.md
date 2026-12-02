# 작업 029: 실제 편집기 상호작용과 팝업 배치 안정화
Status: Completed

## 목표
- [x] 실제 Crepe runtime에서 한글 IME 조합, 포인터 후보 선택, 창 크기 및 스크롤 변화가 canonical `[[문서 제목]]` 저장 계약과 편집기 반응성을 깨지 않게 한다.

## 현재 근거
- [x] Task 025에서 실제 Crepe runtime의 키보드 선택과 Enter commit을 검증했다.
- [x] Task 028에서 문서 카탈로그 변경 시 활성 후보를 새 generation으로 갱신한다.
- [x] popup 단위 테스트는 pointer commit을 검증하지만 실제 ProseMirror transaction까지 연결된 포인터 테스트는 없다.
- [x] popup anchor는 editor update 시 계산되며 viewport resize와 ancestor scroll에는 별도 재배치 신호가 없다.

## 범위
- [x] 한글 IME 조합 중 Enter가 후보를 확정하지 않고 composition 종료 후 한 번만 조회하는 실제 runtime 테스트를 추가한다.
- [x] 실제 popup 후보의 pointer down이 선택 제목을 canonical wikilink로 한 번만 교체하는 runtime 테스트를 추가한다.
- [x] viewport resize와 capture scroll을 animation frame 단위로 병합해 열린 popup의 anchor만 다시 계산하고 query/remount는 발생시키지 않는다.
- 제외: suggestion 시각 디자인 변경, 모바일 viewport, 원문 편집기, 문서 저장 유스케이스 변경

## TDD 및 구현 순서
- [x] RED: 실제 Crepe runtime IME와 pointer commit 테스트를 먼저 작성한다.
- [x] RED: resize/scroll listener 등록, frame 병합, destroy cleanup 테스트를 먼저 작성한다.
- [x] GREEN: 기존 controller와 popup을 재사용하는 최소 viewport observer를 plugin view에 추가한다.
- [x] REFACTOR: listener와 pending animation frame 정리를 plugin view의 단일 destroy 경계에 모은다.
- [x] REVIEW: resize/scroll이 provider query, editor transaction, remount 또는 동기 layout loop를 만들지 않는지 확인한다.

## 완료 기준
- [x] composition 중 Enter/Tab은 commit되지 않고 조합 종료 뒤 완성된 NFC query로 한 번 조회한다.
- [x] 포인터 선택은 현재 range가 일치할 때 정확히 한 번 canonical wikilink를 삽입한다.
- [x] resize/scroll burst는 frame당 최대 한 번 anchor를 다시 계산한다.
- [x] viewport 재배치는 popup 상태만 다시 렌더하고 provider를 재조회하지 않는다.
- [x] destroy 후 listener와 pending frame이 남지 않는다.
- [x] 관련 runtime/unit 테스트, desktop asset build와 diff 검사가 통과한다.

## 결과
- 변경: plugin view가 resize와 capture scroll을 animation frame으로 병합해 열린 popup anchor만 재계산하고, destroy 시 listener와 pending frame을 정리하도록 했다. 실제 Crepe IME 및 pointer commit 회귀를 추가했다.
- 테스트: 실제 Crepe runtime 8개, 관련 suggestion/workbench/activation 회귀 22개 통과. desktop asset build와 `git diff --check` 통과.
- 검증: composition 종료 전 조회/commit 없음, 종료 뒤 한 번 조회, pointer 단일 canonical commit, viewport burst당 한 번의 좌표 계산, query count 불변과 destroy 후 무동작을 확인했다.
- 위험: happy-dom의 layout 좌표는 실제 WebView와 다르므로 자동 테스트 뒤 macOS 수동 확인 항목을 별도로 남긴다.
- 다음: 현재 전체 desktop/Rust 회귀 결과를 재측정하고 패키지 환경의 wikilink popup smoke 격차를 닫는다.
