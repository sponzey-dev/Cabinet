# 작업 005: current 문서 삭제의 공통 authority와 전체 scope
Status: Completed

## 목표와 범위
- [x] Native current delete가 Root→Doc를 취득하고 complete physical/current/expected scope를 효과 전에 검증한다.
- [x] current 제거·DocumentDeleted fan-out·Inbox 정리·pointer 삭제와 readback/동일 expected 재시도까지 leases를 유지하며 history/공유 bytes는 보존한다.
- 제외: legacy promotion/import, Canvas/Search/backup writer, asset 원본 삭제 runtime/UI/package.

## 방법 선택
- 현재 순간: Root/namespace RED3, physical/incomplete scope RED2, canonical refs RED1과 missing expected history RED1 후 local exact-authority·complete physical/current/expected scope와 success readback을 구현했다. strict-history adapter5 및 최신 Native70 PASS(exit0), adapter 전체481 PASS/failed0/ignored1(exit0, warnings0)로 종료됐다.
- 대상 언어·실행 단위: Rust local adapter authorization boundary와 Native current deletion composition, same-Mac synthetic stores.
- 지배적 위험: current/association 변경 중 예약 우회, 삭제 중 Root→Doc 역순, partial deletion retry가 old refs를 누락하거나 성공 readback 없이 끝남.
- 선택한 방법론·패턴: actual Root-held/corrupt/reserved old scope RED → exact borrowed authority·complete preflight → 기존 expected-version/idempotent deletion 보존.
- 검증 근거·종료 기준: collision/reserved/corrupt/incomplete no-write; 독립 asset 허용; fan-out/Inbox/pointer 실패 뒤 동일 expected restart 복구; current absence/history/shared bytes 보존. 신규 public boundary는 foreign-origin/root/document 계약과 영향 회귀를 검증한다.

## 검증
- [x] RED: actual Root-held 삭제/recovery retry·corrupt namespace3, reserved physical/incomplete scope2, canonical scope1, missing expected history1을 각각 실제 실패로 확인했다.
- [x] GREEN: exact-authority·complete physical/current/expected scope·missing-history fail-closed·durable current/pointer absence, adapter5 및 최신 Native70 PASS(exit0).
- [x] REFACTOR: 별도 무관한 정리 없음. authorization/readback 책임을 작은 adapter proof로 모아 Native 정책 복제를 피했고 strict-history adapter5/Native70으로 검증했다.
- [x] DOCS: 신규 module/public와 adapter/Native indexes·major5·plan/context/state의 구현/부분 상태 동기화, index321 paths/중복0/누락0·major5 task 링크·plan11539자/97줄 검증. 전체 terminal 결과와 새 boundary 포함/ignored helper도 최종 반영했다.
- [x] REVIEW: exact issuing instance/root/document·expected conflict·missing history·complete scope·lease proof와 no-history/no-byte-write 경계를 확인했다. 새로운 환경/로그/global I/O 없음; scoped rustfmt-check·diff-check PASS. package 전체 fmt-check의 기존 형식 차이는 별도이며 일괄 변경하지 않았다.
- [x] SHARED: `cargo test -p cabinet-adapters --locked --offline --jobs 2` -> 481 PASS/failed0/ignored1(exit0, warnings0), 108 summaries. 신규 deletion authority5 포함, ignored workspace_claim_child는 부모 subprocess가 실제 실행했다. Domain/Port/UseCase 계약은 이번 task에서 변경하지 않았다.

## 결과
- 변경: Native Root→Doc 뒤 local authorization proof가 exact origin/root/document, expected-current conflict와 complete physical/current/expected-history scope를 검사한다. proof는 효과/fan-out/Inbox/pointer removal/absence readback까지 양 lease를 유지한다. missing expected history/손상/초과는 fail-closed, 독립 asset 허용, history/공유 bytes 보존이다.
- 테스트: Root RED3 cabinet-delete-root-red.Ssv35NzAbC; scope RED2 cabinet-delete-physical-red.nNBngLz9hJ, canonical RED1 cabinet-delete-scope-red.hGuOtL6mrV, missing history RED1 cabinet-delete-missing-expected-red.6zkrHOKZ9I(exit101). scoped GREEN Native31 cabinet-delete-scope-green.a0XF2eCi68, strict-history adapter5 cabinet-delete-authority-final.1QsaZcIRnu(exit0). 잘못된 trait import compile 실패는 PASS가 아니다. 최신 Native70 terminal exit0 확인, adapter 전체481 PASS/failed0/ignored1(exit0, warnings0), log cabinet-delete-adapters-all.jJwWmOY4Gj.
- 문서: 신규 module/public boundary와 adapter/Native source indexes, major5의 실제 task005 부분 상태를 동기화했다. 최종 결과·index321 paths/중복0/누락0·major5 링크·diff-check를 확인했다. package 전체 fmt-check는 기존 무관한 형식 차이로 실패했으며 전체 포맷하지 않았다; 변경 adapter module/test만 rustfmt 적용했다.
- 위험/다음: Native authoring lib.rs:5907은 Restore만 Root를 취득하며 Create/Update/Rename은 Doc-only다. lib.rs:5839의 legacy revision migration도 constructor에서 workspace authority 없이 실행된다. 다음 writer는 legacy command·old scope, 후속 경계는 canonical promotion/시작 migration이다. 전체 참여/삭제 runtime/Assets/package는 미완료다.
- 최종 집중: strict-history 보강 후 Native attachment14/authoring19/mutation17/Inbox4/capture15/roundtrip1=70 PASS/failed0/ignored0(exit0), cabinet-delete-native-final.aqHoqieJ1G. capture의 serial perf1은 이번 기능 회귀에서 제외했고 Task004 release 성능 근거를 유지한다. 신규 adapter authority5 PASS(exit0), cabinet-delete-authority-final.1QsaZcIRnu. adapter 전체 terminal481 PASS/failed0/ignored1(exit0)도 확인했으며 core 계약은 이번 task에서 변경하지 않았다.
