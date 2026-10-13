# 작업 005: 실제 메타데이터 writer와 보관 계약 감사
Status: Completed

## 목표와 범위
- [x] Native import 등록·실패 cleanup·startup cleanup의 metadata write가 같은 Root authority/대상 범위 안에서 수행되는지 확인한다.
- [x] 실제 앱에 없는 archive/remove 경로를 신규 UI로 만들지 않고, 기존 core 계약·backup apply·Search 경로를 명확히 구분한다.
- 제외: Search/backup 구현, 원본 삭제 action, 신규 API/앱 인증.

## 방법 선택
- 현재 순간: namespace/changed metadata 삭제 RED를 수정하고 동일 source full adapter523·ports/usecases715 terminal PASS 및 review를 확인했다. atomic import owner는 shared put 소유권 이전·same-hash old cleanup·legacy 미확인 cleanup을 차단한다. Native archive/remove UI는 미연결 유지.
- 대상 언어·실행 단위: Rust Native command/composition, asset import/lifecycle usecases, durable metadata port adapter.
- 지배적 위험: old cleanup intent가 현재 metadata의 소유권/변경을 확인하지 않고 삭제함. current reference 0만으로 operation-owned record임을 증명할 수 없다.
- 방법론·패턴: actual Native/catalog no-write TDD, publication 전 admission, atomic same-record compensation ownership. schema3 owner는 동일 import identity에만 정리 권한을 주고 legacy/changed/타 owner는 fail-closed한다. version/lifecycle heuristic으로 전체 소유권을 대체하지 않는다.
- 종료 기준: 실제 metadata entry의 동일 authority/target/reload/lifetime 근거와 미연결 경로의 경계를 문서화하고 Search/backup의 남은 경로를 분리한다.

## 검증
- [x] BASELINE/RED: 실제 main command/import put/remove/startup Root→Doc·target scope 확인; metadata alias Native FAIL1, raw catalog PASS4/FAIL2. 미연결 archive/remove와 backup apply, Search worker 및 status Graph enqueue를 구분했다.
- [x] GREEN: port 기본 ownership 미지원 fail-closed, actual catalog owned compensation/restart/ABA/alias, Native changed·legacy·reimport metadata/staging/intent 보존, 정상 정리 재시도와 영향·공유 전체 회귀의 terminal PASS 확인.
- [x] REFACTOR: ownership은 catalog atomic record의 adapter-only 필드로 제한하고 Domain/DTO·import journal schema 변경을 피했다. 경계 tests targeted rustfmt만 적용; 전체 dirty Native/usecase 파일 일괄 포맷 없음.
- [x] DOCS: ownership/schema3 port·adapter/usecase/Native 계약 및 major5·plan/state/context의 집중 통과/전체 대기 동기화. 5개 관련 index explicit path291/missing0/duplicate0, diff check·plan validate PASS.
- [x] REVIEW: production metadata adapter는 DurableAssetMetadataCatalog 하나이며 Root→Doc/full old/new target·publication admission·replay scope·효과/handoff lifetime을 실제 Native/source에서 확인했다. startup은 Root 아래 live operation/complete Document·archived Canvas 참조를 확인한다. owner는 checksum의 동일 atomic record 필드이며 Domain/DTO/log에 누출하지 않는다; shared put·archive·raw remove/reimport와 unsupported adapter는 old cleanup authority를 인증하지 않는다. Search/status Graph enqueue와 backup apply는 다음 보호 대상으로 남기고 D1 command/UI를 활성화하지 않았다.

## 결과
- 변경: namespace/exact record identity와 publication 전 admission; port에 owned put/remove를 추가, durable schema3 같은 atomic metadata record에 import owner를 저장한다. shared put은 owner를 이전하지 않고 archive는 권한을 무효화한다. schema1/2는 읽되 정리 소유권으로 인증하지 않는다. startup ownership/삭제 오류는 staging/intent 변경 전에 유예한다. 원본 삭제 command와 구분한다.
- 테스트: namespace 변경 adapter21 PASS/exit0(session69703, `/tmp/cabinet-metadata-current-adapter-impact.log`); Native import24/Assets16/attachment16=56 PASS/exit0(session94909, `/tmp/cabinet-metadata-current-native-impact.log`). 추가 startup drift test는 FAIL1/exit101(session35524, `/tmp/cabinet-metadata-startup-live-drift-red.log`): Archived current record가 None으로 삭제됐다. 앞선 version2 fixture assertion FAIL은 archive가 version1을 유지하는 fixture 가정 오류이며 제품 RED로 세지 않는다. task004 full520은 새 metadata 검증으로 합산하지 않는다.
- 최신 검증: port1(session16904), usecase18(session21220), adapter22(session75044), Native58(session73777), 각각 exit0/failed0/ignored0/warnings0. 로그 `/tmp/cabinet-metadata-owned-{port-contract,usecase-final,adapter-final,native-final}.log`. 전체 adapter523 PASS/failed0/ignored1/warnings0/exit0(session13391), 110 summaries: `/tmp/cabinet-metadata-owned-full-adapters.log`. ignored1은 parent PASS가 실제 실행하는 `workspace_claim_child`이며 성능 제외가 아니다. 전체 ports+usecases715 PASS/failed0/ignored0/warnings0/exit0(session49371): `/tmp/cabinet-metadata-owned-full-contract-usecases.log`; 두 full 실행 모두 최종 종료 확인.
- 최종 공유 검증: `cargo test -p cabinet-ports -p cabinet-usecases --locked --offline` 715 PASS/failed0/ignored0/warnings0/exit0(session49371), 186 summaries, `/tmp/cabinet-metadata-owned-full-contract-usecases.log`. 앞선 adapter523 및 Native58과 합산해 새 기능 수로 보고하지 않는다.
- 문서: schema/ownership port와 adapter/usecase/Native indexes·계약·major5·plan/state/context를 scoped 완료와 다음 미구현 보호 범위로 동기화했다.
- 승계 위험: backup package/apply는 `AssetMetadata` 폴더 bytes를 그대로 이동한다(`durable_backup_package_store.rs::source_root`, `local_backup_restore_store.rs::targets`). 이후 backup 보호 task는 복원된 schema3 owner가 오래된 import cleanup 권한을 부활시키지 않도록 invalidation/권한 재검증을 actual same-root fixture로 검증해야 한다. metadata scoped PASS를 backup 인증으로 확대하지 않는다.
- 위험/다음: 두 full 회귀 모두 최종 종료 확인; buffered empty log를 hang으로 판정/재시작하지 않았다. Search `run_once`/selected asset worker의 common claim, rebuild asset readback와 `status` Graph enqueue, backup 보호가 남는다. D1 action 비활성, 과거 full520 재사용 금지.
