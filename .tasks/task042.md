# 작업 042: 잔여 query/index/discovery/current projection 감사 종료 경계
Status: Completed

## 목표
- [x] Phase1/A1: task001의 production inventory 중 잔여 조회·index·discovery·current projection 경로를 호출 근거와 기존 검증에 연결하고, 미확인 계약을 구체적으로 분류한다.
- 인수 기준: 각 잔여 경로의 authority·I/O·publication/readback·소비자 증거가 완료/실패/미확인으로 판정된다. 미확인이나 실패를 완료로 바꾸지 않으며 실제 보완이 필요하면 다음 독립 task로 연결한다. 분류가 끝나고 누락된 경로가 없을 때 감사 작업만 완료한다. A1 전체 통과는 이후 최신 전체 gate가 판정한다.

## 범위
- LocalCurrentDocumentRevisionProjection identity publication과 current catalog, DurableLocalGraphProjectionStore 및 selected FTS5 cold/warm 경로, import/restore/attachment recovery discovery의 기존 inventory 대조.
- 기존 task022 이후 cursor/namespace/용량/ownership 검증을 승계하고 동일 계약을 다시 구현하지 않는다. Source·직접 호출부·관련 테스트만 읽는다.
- 제외: 실제 RED 없이 production 변경, 새 용량 정책, 전역 writer 재설계, 삭제 action 활성화, 신규 기능/API/MCP/타 컴퓨터.

## 검증
- [x] SOURCE: 아래 호출·authority·미확인 계약 대조 완료. 미확인 경계는 A1 완료로 표시하지 않는다.
- [x] EVIDENCE: 동일 adapter source의 직접5 suites 72 PASS/exit0와 기존 Native projection38 PASS를 확인했다.
- [x] REVIEW: 다음 작업은 current publication 보완이고 Graph 경계는 독립 잔여 항목으로 고정했다. 새 기능·용량 정책을 추가하지 않는다.

## 결과
- 시작 근거: task041 Native80668 exit0/215 PASS/p95 296ms와 변경 adapter/Native 지문 일치로 scoped 완료. 이전353ms 실패 보존. 전체 A1은 미완료.
- 초기 관찰: revision projection은 identity atomic write 뒤 current/identity exact readback을 수행한다. Directory publication 책임이 outer runtime 또는 다른 경계에 있는지 아직 미확인이다. Graph projection은 atomic write/cache invalidate와 read_to_string을 사용하지만 단순 호출 존재로 결함을 확정하지 않는다. Journal은 private advisory cursor와 페이지 밖 검증 코드를 이미 포함하므로 과거 prefix 발견을 현재 결함으로 재사용하지 않는다.
- 검증: handle92525 terminal exit0, `/tmp/cabinet-residual-inventory-direct.log`; import repository20/Graph5/current revision9/attachment runtime24/restore recovery14=72 PASS/5 summaries/ignored·filtered0. 기존 target/debug·locked/offline/serial. Adapter 지문 cb340f776c79d80c60f45aa1ce77efd56bae44527e651f39fb4621da0c4c544f 유지. 이 테스트는 정상 동작/기존 회귀 근거이며 미확인 publication 또는 redirect 계약을 입증하지 않는다.

| 잔여 경로 | 실제 호출·authority / 현재 검증 | 판정·종료 조건 |
| --- | --- | --- |
| Current body/metadata/path index와 revision identity | create runtime185–208, update230–241, restore475–545는 retained Root→Doc 안에서 attachment 이후 revision writer를 호출한다. Revision writer220–274는 pointer guard·4KiB identity 검증 뒤 repository put_current→identity atomic write. Restore는 current exact readback을 추가하지만 create/update의 새 publication과 equal replay에는 directory completion 없음. Repository97–121도 temp-sync/rename만 수행한다. | Publication/readback 미확인. Task043 actual completion failure/drift RED→최소 보완→reopen/retry·compensation 및 Native 소비자/성능 검증으로 닫는다. App-root나 첨부 sibling directory sync를 current directory barrier로 인정하지 않는다. |
| Current catalog | LocalCurrentDocumentProjectionCatalog45–89가 owned namespace·plain entries·전체 limit와 pointer를 확인한다. task030/034와 catalog의 redirect/LimitExceeded tests가 기존 계약을 소유한다. | 기존 namespace/bounded identity 계약 승계. 전체 A1 gate에서 현재 source를 재검증하며 catalog를 새로 구현하지 않는다. |
| Graph projection | Native projection state3096와 guarded worker3140–3208→ResolvedLinkGraphProjectionWriter117/305→durable store. Worker는 root/document lease와 canonical parsed asset scope를 유지한다. Composite store는 base에 위임한다. Durable store는 namespace 검증 없이 metadata/read/atomic rename/remove를 수행하고 cache를 invalidate한다. 직접5 tests는 정상 reopen/delete/cache replacement만 검증한다. | Graph의 소유 namespace·publication/absence readback 미확인. Task043 후 독립 Graph 경계 작업으로 실제 redirect/partial failure를 먼저 판정한다. Graph snapshot은 파생 graph data이고 복구/작업 큐 제어 기록이 아니므로 승인된1MiB 정책을 임의 적용하지 않는다. Graph가 current asset reference authority가 되는 것은 금지한다. |
| Selected FTS5 cold/warm | Native with_selected_search_store_authority427은 whole-store exclusive→journal no-active snapshot→namespace/sidecar preflight→effect. Initialized writer는 별도 scoped effect, query reader는 read-only. projection runtime의 cold/busy/sidecar/backfill/read-only tests가 Native80668 projection38 PASS에 포함됨. | 기존 admission·namespace·read-only 계약 승계. 전체 gate에서 FTS5/Native 소비자를 재검증한다. NoActive 전체 snapshot을 page prefix로 바꾸지 않는다. |
| Restore/attachment discovery | Journal private advisory cursor와 page 밖 validation, runtime의 saturation/current handoff·claimed/prepared/pending retry tests. task022–025/030 및 이번 attachment24/restore14 PASS가 해당 계약을 소유한다. | 기존 진행·leased reload·namespace 계약 승계. Public prefix limit은 유지하며 current/version authority로 쓰지 않는다. |
| Import discovery | repository list_active166–205는 nonterminal prefix 반환. RecoverAssetImportsUsecase929 이후는 candidate마다 guard 취득→get reload→exact operation/workspace/document/bytes 검증→target scope admission한다. prefix를 전체 참조0 판정이나 deletion authority로 사용하지 않는다. task003/005/007/009/031과 이번 repository20 PASS가 identity/namespace/크기/publication 계약을 소유한다. | Advisory bounded batch로 분류. 기존 정책과 각 candidate의 재검증 승계; 이번 D1에 불필요한 queue fairness 정책이나 index/페이지 API를 추가하지 않는다. |

- 감사 종료 판정: 이 작업은 잔여 경로의 분류만 완료했다. Current publication과 Graph owned I/O 두 미확인 계약이 남아 A1은 미완료다. 이 목록 외 새 후보는 실제 production 호출과 D1/A1 영향 증거 없이는 추가하지 않는다. 두 계약을 닫은 뒤 최신 전체 gate로 이동한다.
- 다음: task043 current projection completion/readback·동일 요청 재시도를 실제 RED로 검증한다. Graph 경계는 그 다음 독립 작업이며 계획 전체 완료를 주장하지 않는다.
