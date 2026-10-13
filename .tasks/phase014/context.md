# 개발 루프 컨텍스트
Plan-SHA256: f4e2ad4e61a22734060f0c31be55aef51ec48d0e015d081b40e8ebcd5d205a28
Agents-SHA256: 7a54a829bf9e96f2e548f2d047787fad4e0f376667e2ef2a85d363b5c24d0041
목표: macOS 로컬 앱에서 공유 첨부·문서 복원·백업/복구 후 Markdown, 이력, asset 원본과 association이 일치하도록 보장한다.
현재 단계: 완료 — Phase 1–5와 scoped Definition of Done 충족 (2026-09-30)
다음 우선순위: 없음. 다른 제품 요구, MCP 제외 aggregate, 실사용자 Keychain, clean-machine/사람 GUI와 DOC-09는 유예·미결정 상태로 둔다.
인수 기준:
- 두 문서가 공유하는 asset의 import/link/unlink와 refcount 원본 보존을 확인한다.
- preview version guard, append/current 전환, restore 재시작 보상과 idempotent 재시도를 확인한다.
- backup package에 current/history와 asset bytes/metadata/association, Canvas가 들어가고 복원 후 읽히는지 확인한다.
- clean·phase011·legacy upgrade 및 손상/미지원 schema의 무변경 거부를 확인한다.
- 단위·adapter·native 통합 evidence와 연결되지 않은 합성 시나리오의 gap을 구분한다.
적용 규칙:
- Domain은 순수하게, 외부 저장/IPC는 port·adapter 경계에 둔다.
- 사용자 app-data를 쓰지 않고 test temp root/synthetic data만 사용한다.
- 동작 결함은 RED부터, 최소 구현 후 영향 회귀로 닫는다.
- same operation retry는 association/version을 중복 생성하지 않는다.
- 실패는 이전 current 보존 또는 RecoveryRequired로 표현한다.
- Product log/evidence에는 body, bytes, filename, absolute path, secret, internal ID를 남기지 않는다.
- current/history·asset metadata·restore preview의 release p95 목표는 300ms 이하다.
- 결합 E2E와 packaged restart에서 복원 후 두 연결 문서 제목이 current Markdown에서 파생됨을 읽기 검증했고 same-receipt package `initial,restart,preservation,preservation_restart,rest`를 통과했다. Artifact identity 및 p95는 `.tasks/task004.md`와 `.tasks/task004-local-release-receipt.json`에 기록했다.
문서 계약:
- Phase 5에서 PROJECT REQ-04/06/13/14와 README/ROADMAP/SCHEDULE/MVP_RELEASE 상태를 동기화한다.
- source.md는 책임·경계 변경 시만 갱신하고 코드/테스트 계약보다 낮은 권위로 사용한다.
미확정:
- DOC-09 Git engine 채택은 이번 data preservation 계약을 막지 않으며 RC 범위는 별도 미결정이다.
- 실사용자 Keychain, clean-machine 설치, MCP와 타 플랫폼은 이 계획의 DoD가 아니다.
