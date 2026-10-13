# 작업 027: 위키링크 저장·재오픈·Projection Durable Gate
Status: Completed

## 목표
- [x] Crepe가 생성한 canonical wikilink가 save command, durable reopen, link/backlink와 Graph projection까지 동일한 대상 관계로 유지됨을 증명한다.

## 현재 근거
- [x] 실제 Crepe commit은 canonical `[[제목]]`과 단일 change notification을 만든다.
- [x] authoring controller는 저장 후 current readback으로 body/version을 검증한다.
- [x] 기존 native projection runtime은 Markdown wikilink를 durable link index와 Graph로 투영한다.

## 범위
- [x] authoring controller가 canonical wikilink body를 변경 없이 save payload와 readback에 유지하는 테스트를 추가한다.
- [x] native restart 통합 테스트에서 source→target link identity와 link index/Graph edge를 명시적으로 검증한다.
- [x] projection worker 후 수동 rebuild 없이 freshness가 ready가 되는 기존 동기화 배선을 회귀 검증한다.
- 제외: mutation 중 열린 popup refresh, macOS 수동 IME/resize 검사

## TDD 및 구현 순서
- [x] RED: canonical save payload와 exact source/target projection assertion을 추가한다.
- [x] GREEN: 기존 save/projection 경계가 강화된 assertion을 변경 없이 통과함을 확인한다.
- [x] REFACTOR: durable link index assertion을 helper로 한정한다.
- [x] REVIEW: Markdown 외 별도 editor 저장 모델이나 직접 projection write가 추가되지 않았는지 확인한다.

## 완료 기준
- [x] save command body와 current readback body가 `[[Target Document]]`를 정확히 보존한다.
- [x] 재시작 후 current body와 current version이 보존된다.
- [x] link index가 source에서 target document ID로 향하는 resolved record를 가진다.
- [x] local Graph가 source→target document link edge를 가진다.
- [x] save 완료 후 existing projection synchronizer 호출 배선이 유지된다.
- [x] 관련 집중 Node/Rust tests와 desktop asset build가 통과한다.

## 결과
- 변경: canonical body save/readback 테스트와 native source→target link index/Graph identity assertion을 추가했다.
- 테스트: Node canonical save 1개, Rust cross-surface restart 1개 및 desktop asset build가 통과했다.
- 검증: restart body/version, resolved link record, exact Graph edge와 diff check를 확인했다. 넓은 entry 계약의 기존 전역 `localStorage` 금지 테스트 1개는 선행 실패로 남아 있다.
- 위험: 열린 popup의 mutation freshness와 수동 macOS 입력 품질은 후속 태스크다.
- 다음: create/title save가 이미 열린 popup 후보를 즉시 refresh하도록 invalidation 경계를 추가한다.
