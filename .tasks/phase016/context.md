# 개발 루프 컨텍스트
Plan-SHA256: 90205dac0f1351dd18df6cc19770c49ad05992f8e413d9a443a7e19756ae2fde
Agents-SHA256: 7a54a829bf9e96f2e548f2d047787fad4e0f376667e2ef2a85d363b5c24d0041
목표: macOS personal-local 현행 기능을 7개 검증 가능한 사용자 흐름으로 완료한다.
현재 단계: Phase 3 — 첨부 생명주기
다음 우선순위: synthetic import에서 cancel·staging/publishing/link failure와 orphan metadata 방지, startup recovery를 검증한다.
인수 기준:
- 첨부 작업은 Selected→Validating→Staging→Storing→Associating→Completed와 실패/취소/recovery 상태를 명시한다.
- asset original, metadata, document association과 Canvas reference는 서로 다른 소유 경계를 유지한다.
- 실패 시 부분 association·고아 metadata가 남지 않고 같은 operation 재시도는 중복 결과를 만들지 않는다. Import operation ID는 attachment operation ID와 같고 완료 asset identity는 재시작 후에도 복구된다.
- synthetic restart 뒤 unlink되지 않은 문서·Canvas reference가 원본 bytes와 association/metadata를 읽고, unlink된 문서 association은 재등장하지 않는다.
- 실패·취소는 명시적 terminal/RecoveryRequired 상태로 반환하고 부분 association 또는 새로 고아가 된 metadata를 남기지 않으며 재시작 repair 후 안전한 상태로 수렴한다.
- 사용자의 자료, Keychain, MCP, 다른 플랫폼 및 시각 재설계는 범위 밖이다.
적용 규칙:
- TDD·Tidy First, domain/usecase/port 경계와 바깥→안쪽 의존 방향을 지킨다.
- current, history, asset object, association, derived projection은 별도 소유 경계다.
- create/update/restore는 guard와 durable readback을 거치며 부분 실패를 성공으로 반환하지 않는다.
- 실제 사용자 data/Keychain은 사용하지 않고 MCP 및 다른 플랫폼을 추가하지 않는다.
문서 계약:
- 코드 경계가 바뀌면 가까운 source.md와 필요한 contract docs를 같은 task에서 갱신한다.
- PROJECT 요구상태, README 요약, ROADMAP/SCHEDULE 계획, MVP_RELEASE artifact 근거를 분리한다.
미확정:
- 없음. Phase 1/2의 same-receipt package evidence는 `.tasks/task006-phase2-final-receipt.json`에 기록되었다. 이는 새 Phase 3나 clean-machine/사람 GUI gate까지 완료됐다는 뜻은 아니다.
