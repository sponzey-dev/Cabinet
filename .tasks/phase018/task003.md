# 작업 003: route-invariant 문서 바로가기와 Document 재개
Status: Completed

## 목표와 범위
- [x] Home·Search·Document·Graph·Canvas·Assets·Backup 등 route가 route-local selection/result가 아닌 하나의 root-owned recent document shortcut list를 공유한다.
- [x] Document 메뉴는 current authoring 문서를 우선 재개하고, 없으면 최신 current document로 fallback하며 Search는 명시적 Search action으로만 연다.
- 제외: sidebar 시각 재설계, 검색 인덱스 의미와 route별 기능 자체.

## 방법 선택
- 현재 순간: `desktop_entry.ts`는 `homeModel.recentDocuments`에서 sidebar model 하나를 만들고, 여러 route surface에 spread한다. menu target은 별도 pure resolver를 사용한다. static wiring, route-controller, shell-render 증거의 실제 coverage를 확인한다.
- 대상 언어·실행 단위: TypeScript desktop entry, route policy 및 shared React shell.
- 지배적 위험: route-local Search/Canvas/Graph selection이 persistent sidebar authority를 덮거나 Document action이 Search로 alias될 수 있다.
- 선택한 방법론·패턴: existing cross-route/policy tests의 current-source characterization; missing route contract가 있으면 exact failing regression을 추가하는 TDD.
- 검증 근거·종료 기준: root-owned source→all routed surface propagation, last-document/recent/empty fallback 및 Search와 Document의 분리된 action contract를 focused tests로 확인한다.

## 검증
- [x] RED: 새 회귀가 처음에는 4개 실패했다. 현재 authoring 문서가 recent 목록 범위 밖일 때 fallback 오동작, create/save/autosave/restore 뒤 root recent 갱신 누락을 재현했다.
- [x] GREEN: resolver가 활성 authoring 문서를 우선하고, 생성·저장·자동 저장·복원 완료 뒤 Home recent source를 다시 읽도록 최소 수정했다. 삭제 성공은 기존대로 authoring identity를 닫고 recent fallback을 사용한다.
- [x] REFACTOR: 별도 구조 변경은 불필요; 통합 묶음 재실행.
- [x] DOCS: `apps/desktop/src/source.md`, `apps/desktop/tests/source.md`의 menu/recent ownership 설명을 갱신했다.
- [x] REVIEW: 7개 route/shell/current-source suites를 포함한 144/144 TypeScript 테스트 통과; 모든 route는 동일 root list를 쓰고 Search와 Document action은 분리되어 있다.

## 결과
- 변경: `desktop_document_menu_target.ts`는 활성 authoring ID를 20개 recent candidate 범위에 묶지 않는다. `desktop_entry.ts`는 성공한 생성·manual/retry save·autosave·restore 후 root-owned recent list를 새로 읽는다.
- 테스트: 첫 RED 4개; 이후 Phase 1 current-source TypeScript 통합 144/144 PASS, `durable_authoring_runtime_creates_reopens_updates_and_survives_restart` Rust 1/1 PASS, `git diff --check` PASS. UI/package/clean-machine 검증은 수행하지 않았다.
- 문서: desktop source/test indexes 동기화. Phase 1 증거는 PROJECT/README/ROADMAP/SCHEDULE와 plan에 반영.
- 위험/다음: app/DMG·사람 GUI는 별도 최종/유예 게이트. 다음은 Phase 2 첨부 수명주기에서 현재 소스의 staging, metadata compensation, 재시작 재개와 공유 asset unlink를 재검증한다.
