# 작업 003: 문서 생성·저장의 common authority와 첨부 projection 일치
Status: Completed

## 목표와 범위
- [x] standalone 및 Native current create/update가 same-root Root→Doc authority를 전체 reads/effects/readback/handoff까지 유지하고 borrowed exact origin을 검증한다.
- [x] 생성·Known 첨부 본문 저장 뒤 canonical attachment snapshot·association·Ready marker가 새 current version과 일치하고 complete reader가 재시작 뒤 같은 참조 수를 반환한다. LegacyUnknown 승격은 후속 경계다.
- 제외: current delete, capture outer handoff, migration/legacy import, Canvas/Search/backup writer, 삭제 runtime/UI/package. 이 경로의 새 호출 계약만 필요한 만큼 조정하고 각 별도 보호는 후속 task다.

## 방법 선택
- 현재 순간: Local/Native create/update의 Doc-only 우회와 stale/missing attachment Ready marker를 실제 저장소 RED 4개로 확인했다. create Known empty와 update Known references의 complete reader 실패이며 기존 7개는 통과한다.
- 대상 언어·실행 단위: Rust create/update local adapters 및 Native current mutation composition, actual synthetic stores.
- 지배적 위험: 삭제 예약 우회, 새 version과 stale Ready marker 불일치, unknown/page 일부를 참조0으로 오인, nested Root 취득.
- 선택한 방법론·패턴: actual Root-busy no-write 및 create/update complete reader 실패 RED; Task002 exact-origin borrowed guard와 complete scope 원칙 재사용, canonical attachment projection 포트 조립.
- 검증 근거·종료 기준: Root conflict/reserved old asset/corrupt scope no-write, unrelated 허용, foreign origin/root 거부, full current refs·Ready marker·본문/title/replay/restart 일치와 lease-held handoff; marker가 누락돼도 과거 operation replay가 최신 current/association을 고치지 않는지 검증하고 영향 local/Native/capture/restore를 회귀한다.

## 검증
- [x] RED: Root-held create/update는 Fresh write, 생성 및 Known 첨부 본문 저장 뒤 complete reader는 ProjectionNotReady로 실패한다. 기존7 PASS/추가4 FAIL(exit101).
- [x] GREEN: 최소 조립과 집중 계약/성능 PASS, 최신 Native45 PASS; shared adapter479 PASS/failed0/ignored1(exit0). ignored는 부모가 실행하는 subprocess helper다.
- [x] REFACTOR: 별도 동작 없는 정리는 불필요. 두 adapter의 full scope/Ready 검증을 private helper로 조립하고 변경 부분만 포맷했다. shared 영향 회귀는 실행 중이다.
- [x] DOCS: 새 helper와 create/update module/public API·expected-version getter·source indexes 4개·주요5개·plan/context/state 동기화. index233 paths/중복0·문서67 links·diff check PASS; 중복 capture/search index는 의미를 보존해 합쳤고 최종 실행 결과는 종료 후 반영.
- [x] REVIEW: full scope·guard lifetime·pointer/replay/current/history·Unknown 미인증·로그/설정 경계를 실제 source와 대조; diff check 및 대상 TODO/debug 검사 PASS. shared package 완료는 GREEN에서 별도 확인한다.

## 결과
- 변경: standalone 및 Native create/update owned/borrowed Root→Doc, complete physical/current/expected scope와 Known Ready projection/readback 구현. Doc-only public entry를 제거해 우회를 막고 Native event handoff까지 outer lease 유지. 과거 revision replay의 current pointer 재검증과 501-capacity preflight 포함. legacy Unknown 승격은 별도 후속 계약이다.
- 테스트: RED 추가4 FAIL(exit101). 집중 adapter20/module9/scope-readback12/borrowed2/core update4/obsolete replay2 PASS. Native45 PASS cabinet-current-writer-native-final.pTxcsbmWYB. capture 초기9 PASS/2 FAIL(fixture·debug p95) 유지; 정정 functional10 PASS/filtered1. release/serial p95300ms PASS(exit0, 20 warmups/200 samples), log cabinet-current-capture-release-serial.WHE1v1traU. `cargo test -p cabinet-adapters --locked --offline --jobs 2` 479 PASS/failed0/ignored1(exit0), log cabinet-current-writer-adapters-all.C0BEvQ9nrK; helper 제외뿐이며 obsolete2 포함, warnings0.
- 문서: Root→Doc·complete scope·Known Ready와 legacy Unknown 미인증 경계, capture 후속 공백 및 release/serial 근거를 주요5개와 소스에 반영했다. 전체 회귀는 아직 완료로 표기하지 않는다.
- 위험/다음: current delete/capture/migration/legacy import와 나머지 writers·삭제 제품 흐름은 미완료다. Capture commit-before-write 실패가 receipt 없는 RecoveryRequired로 고정되는 기존 경계가 Root 차단으로 드러났다. 다음 capture task에서 반드시 재현·복구하며 현재 보호 완료로 보고하지 않는다. 기존 handoff 실패 fixture는 전체 operations가 아니라 실제 operations/projection만 차단해야 post-commit 검증이다. capture p95도 debug/concurrent FAIL을 숨기지 않고 release/serial 조건에서 측정한다.
