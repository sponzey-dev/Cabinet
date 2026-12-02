# 개발 루프 컨텍스트
Plan-SHA256: c1f438302f0277db23e82f3c981cdfc2fd120465354217eaa9552047bcaf641d
Agents-SHA256: 7a54a829bf9e96f2e548f2d047787fad4e0f376667e2ef2a85d363b5c24d0041
목표: P1 embedded incremental search core를 evidence 기반으로 선택·구현·검증한다.
현재 단계: P1 complete
다음 우선순위: 없음. 새 제품 범위는 별도 development-plan-setup phase를 수립한 뒤에만 시작한다.
인수 기준:
- FTS5/Tantivy가 같은 10k/100k realistic corpus와 fingerprint로 비교된다.
- evidence는 sample, warm-up, environment, consumer latency boundary를 보존한다.
- relevance, permission, mutation, corruption, first/deep page와 concurrent read/write가 빠지면 evidence를 거부한다.
- full scan, offset 비례 비용, descriptor-only 또는 simulated evidence는 선택 근거가 아니다.
- local UI p95 150ms, shared offline mapper p95 300ms, commit-to-search p95 1초가 측정된다.
- FTS5 is selected from same-fingerprint actual runner/probe evidence; Tantivy remains benchmark-only deferred.
- current package evidence is retained: 932 TypeScript tests, Rust workspace exit 0, unsigned macOS package/binary smoke, initial UI 200 samples p95 37ms, 124 actions, 58 durable readbacks, 30 visual receipts and restart readback exit 0.
- macOS personal-local release 범위와 shared offline evidence를 혼동하지 않는다.
적용 규칙:
- TDD로 실패 테스트부터 작성하고 최소 구현 뒤 집중 회귀를 실행한다.
- core/usecase는 engine·filesystem·transport 타입을 모른다.
- 외부 I/O와 runner는 platform/adapter 경계에 둔다.
- query/title/body/path/token을 Product Log에 기록하지 않는다.
- current/history를 분리하고 query-time canonical/history/catalog full scan을 금지한다.
- source.md와 public contract 문서를 변경 범위에서 동기화한다.
문서 계약:
- crates/cabinet-core/src/source.md
- crates/cabinet-platform/src/source.md
미확정:
- 1자 partial query가 SLO를 만족하지 못할 때의 bounded prefix 정책은 실제 요구 또는 새 phase에서만 결정한다.
- shared server/listener/identity, signing/notarization, 사람의 실제 GUI 승인 및 deferred platform은 P1 완료 범위가 아니다.
