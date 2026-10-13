# 작업 023: Crepe 위키링크 Popup Plugin과 Commit Transaction
Status: Completed

## 목표
- [x] `.tasks/plan.md` Phase 15의 Crepe/ProseMirror caret 감지, 접근 가능한 popup, 키보드·pointer commit을 desktop presentation adapter 안에 구현한다.

## 현재 근거
- [x] 작업 021의 순수 detector와 안전한 candidate 계약이 있다.
- [x] 작업 022의 fakeable provider와 generation-safe controller가 있다.
- [x] 현재 기본 editor는 `createCrepeDocumentSurfaceAdapter` 한 곳에서 생성되며 canonical Markdown 변경은 기존 listener를 통해 전달된다.

## 범위
- [x] 현재 text block selection을 활성 wikilink context로 변환하는 ProseMirror plugin을 추가한다.
- [x] editor focus를 유지하는 combobox/listbox popup과 caret anchor를 추가한다.
- [x] IME, keyboard, pointer, dismiss, destroy와 active range 재검증 후 단일 `insertText` transaction을 구현한다.
- [x] Crepe adapter가 선택적 provider를 명시적으로 주입받아 plugin을 mount/destroy하게 한다.
- 제외: desktop composition root의 실제 navigator provider 연결, document mutation freshness, save/reopen/Graph 통합

## TDD 및 구현 순서
- [x] RED: popup lifecycle, selection/range, IME, keyboard, pointer, stale commit, destroy DOM 테스트가 구현 전 `ERR_MODULE_NOT_FOUND`로 실패했다.
- [x] GREEN: controller subscription, desktop-only ProseMirror plugin과 최소 DOM renderer를 구현했다.
- [x] REFACTOR: query extraction, popup rendering, transaction commit 책임을 분리했다.
- [x] REVIEW: editor remount, 직접 저장, Tauri/DB/filesystem 접근, ID/path 노출, query/body logging이 없음을 확인했다.

## 완료 기준
- [x] `[[` 입력 시 최대 8개 option의 popup 상태가 editor host 안에서 갱신된다.
- [x] Arrow/Home/End, Enter/Tab, Escape와 pointer 선택이 editor focus를 유지하며 동작한다.
- [x] Korean IME composition 중 조회·선택·commit이 발생하지 않는다.
- [x] commit 직전에 document/range/query/generation을 다시 확인하고 active unfinished range만 교체한다.
- [x] dismiss/empty/failure/destroy는 Markdown revision을 변경하지 않고 popup DOM과 listener를 정리한다.

## 결과
- 변경: Crepe 전용 ProseMirror plugin, selection mapper, 접근 가능한 popup renderer, commit transaction과 adapter 주입 옵션을 추가했다.
- 테스트: plugin/controller/editor 관련 회귀 53개 통과, desktop asset build 통과, `git diff --check` 통과
- 검증: 실제 Crepe runtime에 plugin을 mount/destroy했으며 일반 본문에서 provider를 호출하지 않고 popup DOM을 완전히 정리함을 확인했다.
- 위험: 실제 desktop provider 주입과 저장 후 링크 활성화는 후속 태스크에서 검증해야 한다.
- 다음: desktop composition root에서 indexed provider를 주입하고 실제 workbench 후보 조회·표시를 연결한다.
