# 작업 002: backup 복원 후 오래된 import 정리 권한 차단
Status: Completed

## 목표
- [x] 복원된 오래된 metadata owner로 import compensation이 현재 metadata를 삭제하지 못한다.

## 범위
- 실제 DurableAssetMetadataCatalog의 put/remove_import_owned와 LocalBackupPackageStore/LocalBackupRestoreStore metadata 복원 경계, private local_asset_import_ownership adapter, 직접 ownership/restore tests·source index.
- 기존 소유권은 schema3 operation ID에만 결합된다. Backup payload가 해당 metadata를 통째로 복원하므로 archive/reimport로 무효화된 권한의 부활 여부부터 확인한다.
- 먼저 real package build→current ownership 무효화→restore→old cleanup의 보존 RED를 작성한다. 보완 설계는 실제 실패 후 결정한다. Core/UI/API/Domain·전체 writer audit/삭제 action은 별도 작업이다.

## 검증
- [x] 첫 RED: real backup→archive 소유권 무효화→restore→old cleanup이 Ok(Removed)를 반환해 metadata를 지웠다. 기대 Conflict; session12861 FAILED1/exit101(12 filtered), `/tmp/cabinet-restored-import-owner-red.log`.
- [x] 확장 RED: archive 유무 두 경우 모두 old cleanup이 Ok(Removed)를 반환했다. Session84118 terminal FAILED2/exit101(ignored0/filtered12), `/tmp/cabinet-restored-import-owner-two-red.log`. 단순 lifecycle witness 무효화만으로는 archive 없는 restore를 보호하지 못한다.
- [x] GREEN: payload와 분리된 live ownership을 restore effect 전에 invalidation; 정상 restart/정당한 cleanup 유지.
- [x] REVIEW: retained same-root caller admission, workspace/operation/opaque epoch, bounded/plain namespace, checksum/durable publication/readback, legacy fail-closed, missing/reset와 rollback 영향.
- [x] 직접 adapter84·Native94 terminal PASS/exit0, source index/diff check. Domain/port/usecase 동작은 변경하지 않았다.

## 결과
- 변경: private live authority는 asset-import-authority/<workspace>.epoch에 OS UUID-v4 opaque 세대를 보관한다. Restore는 payload 검증 뒤 target/checkpoint 효과 전에 retained admission에서 새 세대를 durable publish/readback한다. Schema4 owner metadata는 operation+epoch를 같은 checksum record에 넣고 live epoch 일치에서만 cleanup한다. 일반 shared put은 owner를 이전하지 않는다. Schema1/2/3 읽기는 유지하고 legacy cleanup 인증은 거부한다. Missing epoch는 기존 owner를 거부하고 새 초기화도 fresh 값을 발급해 ABA reset을 막는다. No new config/dependency/Domain/port/UI 변경.
- 설계 판단: operation ID만 payload에 저장하는 현재 schema3은 live ownership 증거가 아니다. Restore 전에 compensation 전용 workspace epoch를 payload 밖의 durable authority에서 전진시키고 새 import metadata를 해당 epoch에 결합하는 좁은 local adapter 대안을 검토한다. 일반 admission generation은 모든 writer마다 변하므로 정상 cleanup까지 무효화해 부적합하다. Domain/UI/port에 epoch를 누출하거나 canonical metadata 내용을 바꾸는 규칙을 복제하지 않는다.
- 첫 GREEN67148: metadata14 PASS/exit0. 확장80683 terminal PASS72/exit0(metadata18+package16+restore38), failed/ignored/filtered0; `/tmp/cabinet-import-owner-boundary-green.log`. Missing/corrupt/oversize/redirected authority, schema3 readable/no cleanup, corrupt restore no-target/status-write를 포함한다.
- 최종 adapter51569 terminal PASS84/exit0(import-operation6+metadata19+package16+restore38+publisher5), failed/ignored/filtered0, warnings/errors0; `/tmp/cabinet-import-owner-final-adapters.log`. Restore/rollback payload bytes는 그대로이며 old cleanup은 거부된다. 독립 workspace cleanup과 fresh import cleanup은 정상이다. Native23197/PID18328은 live backup_operation_runtime_tests 단계로 직접 소비자를 검증 중이다.
- Review: epoch는 고정 BackupDataClass source/target 목록 밖의 private namespace에 있고 restore preflight/payload validation 후 canonical checkpoint/target/status 변화 전에 publish된다. 모든 호출은 기존 caller workspace authority 안에서 수행하고 nested claim/config/로그/Domain 규칙을 추가하지 않는다. Missing 기록은 cleanup Conflict, 새 초기화는 fresh opaque UUID로 old value를 재사용하지 않는다. Corrupt/redirected/oversized epoch는 효과 전 차단된다. Legacy schema3은 read-compatible이며 owner-only 값으로 cleanup 인증하지 않는다.
- Frozen production SHA256: ownership `03d612d3f78d11e3446f857f50b33452adcfdfcbbdd46cf3bdd8f1e171fbc550`; metadata `7d57bf6edd7d7c32a41382f2e08922f696b3a96ca87a1a9e947d616a79672c0c`; restore `ebfcff19e166d9158286d9e41032233f61d47816e7da5464fe7beefce319d4cc`. Native/full completion 전 source를 더 변경하지 않는다.
- Native23197 terminal PASS94/exit0(library27+import26+selection2+backup operation5/recovery6+Assets16+migration9+upgrade1+cross-surface1+shared roundtrip1), ignored/filtered0, warnings/errors0; `/tmp/cabinet-import-owner-native-consumers.log`. Latest adapter84+Native94가 scoped 완료 증거다. 전체 adapter/전체 writer/최신 app 인증은 아니다. Frozen source 해시도 종료 후 재확인했다.
- Resource: 기존 target/Debug 출력을 재사용했다. 확인된 첫 RED/두 RED synthetic fixture3개는 안전 삭제 명령 제한으로 휴지통에 이동했으며 복구 가능하다. 실행 temp root에는 해당 fixture가 남지 않았고 로그는 보존했다. 실사용 profile/다른 fixture는 건드리지 않았다.
- 다음: task003에서 실제 production writer 목록·authority/scope/readback/test mapping과 누락 경계를 감사한다. Phase 2 전체 adapter 회귀는 writer 감사/보완이 끝난 source에서 수행한다.
- 최종 회귀 진행: adapter51569는 metadata/restore/package/publisher/import-operation 직접 suites, Native는 library와 import/selection/Assets/backup/migration/shared-roundtrip/cross-surface restart를 같은 source로 실행한다. 없는 linker integration target을 지정한 앞선 명령은 Cargo selection exit101이며 테스트 failure 근거가 아니다; linker는 Native import consumer에서 검증한다.
- Scope 근거: 두 actual RED 때문에 atomic metadata owner에 live epoch를 추가하고 restore effect 이전의 private invalidation이 필요했다. Backup payload owner만 검사하거나 archive witness만 무효화하는 대안은 archive 없는 restore RED를 해결하지 못한다. Root/store 일반 generation은 unrelated admission마다 변하므로 사용하지 않는다. 기존 uuid v4 dependency를 재사용하며 private epoch module만 rustfmt했다.
- 다음: rollback에서도 old authority 미복구·payload byte 보존·독립 workspace·fresh import cleanup 검증과 Native 직접 소비자 회귀; source index/review 후 완료 판단.
