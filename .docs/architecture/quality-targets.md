# 품질 목표와 측정 조건

목적: 기존 승인 수치와 적용 조건의 기준을 소유한다. 새 budget·기간·부하·SLA를 추가하지 않는다. [검증 기록](../release/evidence.md)은 과거 결과, [실사용 인수](../plans/macos-personal-readiness.md)는 다음 검증 절차를 소유한다.

## 성능

모든 결과는 정확한 nonempty 응답·내용/개수·cursor·version/참조 검증과 함께 판정한다. exit 0·요청 접수 시간만으로 PASS하지 않는다. release optimized/serial·host·source/app identity·fixture·warm-up/표본·nearest-rank p95와 실제 terminal을 남긴다. 아래 서로 다른 경계의 결과를 대체 증거로 사용하지 않는다.

QUAL-09의 capture 시간 검사는 release 필수 검사다. debug 기본 회귀에서는 해당 시간 검사 한 개만 `release-only`로 명시하고 기능 검사를 유지한다. ignored 분류 감사와 별도 release 실행을 함께 확인하며, warm-up20·측정200회·p95≤300ms는 유지한다.

| ID | 적용 경계·기존 조건 | 목표 | 출처 |
| --- | --- | --- | --- |
| QUAL-01 | 정상 인덱스 사용자 검색·조회. current/history·링크/백링크·첨부 metadata·diff/preview 포함 | p95 ≤300ms | 기존 AGENTS/제품 요구 |
| QUAL-02 | Native current/history: 1문서·1,024줄·32versions·history page20; 각20 warm-up/200samples | 각 p95 ≤300ms | [task057](../../.tasks/phase030/task057.md) |
| QUAL-03 | Native current↔version/version↔version diff·restore preview: 1문서·1,024줄·2durable versions; 각20/200 | 각 p95 ≤300ms, preview no-write | [task058](../../.tasks/phase030/task058.md) |
| QUAL-04 | selected FTS5 desktop: 10,000 indexed docs+5,000 asset metadata;20/200·page20 | 검색 p95 ≤150ms | [task059](../../.tasks/phase030/task059.md) |
| QUAL-05 | durable authoring→projection→exact latest-token 검색;20/200 | 반영 p95 ≤1,000ms | task059. 검색 단독 budget을 대체하지 않음 |
| QUAL-06 | Native outgoing/incoming: current21docs·각10relations;20/200 | p95 ≤300ms | [task060](../../.tasks/phase030/task060.md) |
| QUAL-07 | Native asset list/detail: 문서2·원본20·공유참조2;20/200 | 각 p95 ≤300ms | [task061](../../.tasks/phase030/task061.md) |
| QUAL-08 | Graph120nodes/119edges·5/100; Canvas2000nodes/4000edges·5/30·viewport≤250nodes/500edges | 각각 p95 <300ms | [task062](../../.tasks/phase030/task062.md) |
| QUAL-09 | Native capture durable commit/handoff/readback;20/200 | p95 ≤300ms | [task063](../../.tasks/phase030/task063.md) |
| QUAL-10 | 기존 opt-in REST actual loopback search/read,10kdocs;20/200 | 각 p95 ≤300ms | [task064](../../.tasks/phase030/task064.md) |
| QUAL-11 | platform query50current docs·0/20; standard diff1024lines·5/20 | 각 p95 ≤300ms | [task065](../../.tasks/phase030/task065.md). legacy/fake 경계이며 Native 대체 불가 |
| QUAL-12 | P1 FTS5 local10k12scenarios·10kdocs/5kassets/2.5kpermission distribution;20/200·100mutations | search≤150ms·commit-to-search≤1000ms | [task066](../../.tasks/phase030/task066.md). integer ms0은 무지연 뜻 아님 |
| QUAL-13 | Global Graph1000docs/10pages/50samples; Canvas2000/4000 React-tree preparation20/200 | p95 <300ms | [task067](../../.tasks/phase030/task067.md). DOM 전체 frame 시간이 아님 |

### 실제 WebView topology

기존 [budget 구현](../../apps/desktop/src/topology_scale_budget.ts)과 [task077](../../.tasks/phase030/task077.md)의 동일 계약:

- profiles: 1k/5k/10k nodes, 각 edge=node×2. 측정≥30, route cycle≥20, resize≥20, memory sample≥20.
- mapping/query p95 ≤300ms, browser ready/initial layout ≤3,000ms, editor input delay ≤100ms.
- hover/pan/settings p95·resize max task ≤50ms.
- peak delta ≤128MiB, dispose 후 retained delta ≤32MiB. 실제 probe의 residentBytes delta는 process 관찰 proxy이며 JavaScript heap 전체 측정으로 확대하지 않는다.
- blank/error/unhandled rejection·resize 후 position/camera drift·dispose 후 timer/layout/renderer 잔여는 0.
- query probe가 presentation fixture를 측정하는 범위와 durable Native query 경계를 구분한다.

## 안전성·개인정보·사용성

QUAL-14: [데이터 정책](../policies/data-lifecycle.md)의 no-write conflict·현재 참조 guard·동일 요청 재시도·원본 보존을 저장 readback으로 확인한다. 현재 조회가 history 전체 스캔, 정상 검색이 본문 전체 스캔/권한 후처리 전체 스캔에 의존하면 불합격이다.

QUAL-15: Product/Field Debug/Development 로그 정책은 [AGENTS](../../AGENTS.md)를 따른다. 원문 문서·첨부 bytes·secret·원본 파일명·절대 경로·전체 객체를 로그/배포 증거로 남기지 않는다. Field Debug는 명시 승인·범위·만료가 있을 때만 활성화하며 기본 비활성이다.

QUAL-16: 사람의 한글 composition·단축키·focus·원문 적용/취소·fallback·오류 안내를 실제 앱에서 확인한다. fake DOM·자동 WebView 조작 성공을 사람의 인수로 바꾸지 않는다. 허용된 미리보기 형식/크기만 제공하며 지원 외 항목은 안전한 안내를 제공한다.

기존 Home/Inbox cache의 파일당64MiB, 적용되는 recovery/work control1MiB, current pointer/identity4096bytes의 제한은 해당 reader 경계에만 적용한다. 사용자 문서·asset 원본·Graph snapshot 전체의 일괄 크기 제한으로 확대하지 않는다.

가용성 SLA·장애 없는 관찰 기간·RPO/RTO·전역 용량 상한·새 OS 호환성 수치는 미합의다. 기존 probe의 timeout/output 상한을 임의로 늘려 통과시키지 않으며, host session 중단은 원인 미확정 상태로 기록한다. 기존 수치의 변경이 필요하면 결과와 영향을 제시하고 별도 결정한다.
