# 작업 008: 공유 첨부 연결 해제와 참조 보존
Status: Completed

## 목표와 범위
- [x] 한 asset을 둘 이상의 문서가 참조할 때 한 문서의 association을 해제해도 다른 문서의 연결·metadata·원본 bytes가 보존된다.
- [x] Canvas가 같은 asset을 참조하는 상태에서 문서 association을 해제해도 Canvas reference와 원본이 보존된다.
- [x] 같은 link/unlink operation 재시도와 runtime 재시작 뒤 결과가 중복되거나 소유 경계를 침범하지 않는다.
- 제외: import 취소와 staging failure/recovery matrix(task009), UI 시각 변경, asset 원본 일괄 삭제, 사용자 자료·Keychain.

## 방법 선택
- 현재 순간: task007에서 import identity/result replay를 보장한다. 다음 위험은 공유 asset에서 document association과 Canvas reference의 소유권 혼동이다.
- 대상 언어·실행 단위: asset association usecase/catalog, Canvas reference adapter, desktop mutation runtime 및 synthetic restart tests.
- 지배적 위험: 한 문서 unlink가 공유 원본이나 다른 문서/Canvas 참조를 잘못 제거하는 것.
- 선택한 방법론·패턴: TDD. 두 문서와 Canvas가 하나의 동일 synthetic asset identity를 공유하는 fixture를 만들고 first-document unlink 뒤 durable readback을 먼저 검증한다.
- 검증 근거·종료 기준: 해제된 association만 사라지고 다른 문서 association, Canvas asset reference, metadata와 exact original bytes가 restart 뒤 남는다. 같은 operation replay는 no-op이며 asset identity가 바뀌지 않는다.

## 검증
- [x] BASELINE: asset link/unlink, Canvas reference, association catalog 및 shared attachment E2E current-source tests를 실행했다.
- [x] RED/contract: 기존 restart fixture는 두 문서/Canvas 참조와 exact object bytes 보존을 입증했다. 동일 unlink command 재전송 assertion을 추가해 fresh/replayed 결과, current revision 고정, history exactly-once를 검증했다.
- [x] GREEN: 기존 document-operation journal/replay 경계가 contract를 만족했다. production 변경은 필요하지 않았다.
- [x] REFACTOR: Not required.
- [x] DOCS: desktop runtime test source index와 이 task 기록을 갱신했다.
- [x] REVIEW: first association만 사라지고 surviving document, Canvas node, metadata와 exact object bytes는 runtime reopen 뒤 남는다. `git diff --check`.

## 결과
- 변경: synthetic restart test에 같은 `shared-unlink-doc-1` operation ID 재전송 검증을 추가했다. 두 번째 실행은 `replayed`이고 current version/history를 늘리지 않는다. 기능 수정은 필요하지 않았다.
- 테스트: desktop document attachment mutation 7/7, document assets 10/10, Canvas runtime 7/7, shared attachment/restore/backup E2E 1/1, usecase asset lifecycle 6/6, attachment mutation 9/9, Canvas mutation 7/7, adapter association catalog 1/1, mutation runtime 2/2, Canvas repository 8/8, Canvas graph projection 9/9 PASS.
- 문서: `apps/desktop/src-tauri/source.md` tests index와 이 작업 기록을 갱신했다.
- 위험/다음: 취소·staging/publishing failure 및 RecoveryRequired startup retry는 task009에서 따로 확인한다.
