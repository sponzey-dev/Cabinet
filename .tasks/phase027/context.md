# 개발 루프 컨텍스트
Plan-SHA256: 7c7bcff3aa27d3bec04c56c0aba496e1d5d54121e8e4b628f622496151b431e9
Agents-SHA256: 7a54a829bf9e96f2e548f2d047787fad4e0f376667e2ef2a85d363b5c24d0041
목표: macOS 개인 로컬 첨부 원본 삭제를 모든 writer 보호·복구·실제 앱 검증까지 완결
현재 단계: Phase 2 — Canvas·metadata·Search·backup 보호
다음 우선순위: task015 destructive rollback의 target 제거~preimage rename~marker cleanup interruption ownership/재개 RED(session61936). Current drift RED67091은 durable checkpoint로 해소; 이후 remaining discovery/readback·Native projection handoff와 old cleanup owner 무효화
인수 기준:
- 모든 production writer가 같은 authority와 complete 참조를 사용
- current Document/archived-inclusive Canvas 참조가 남으면 삭제 거부
- exact expected version·durable reservation·absence readback 후 성공
- 동일 operation 중단/restart 복구 비중복 수렴
- history/타 asset/기존 export 보존
- missing-asset restore no-write, 미래 backup은 삭제 bytes 제외
- 최신 영향 기능/성능·같은-Mac app initial/restart identity 증거
- 주요 문서/index/상태/링크 일치
적용 규칙:
- C1 Layered/Clean·명시적 DI·bootstrap 1회 immutable config
- C2 TDD/Tidy 분리, dirty 변경 보존·자동 commit 금지
- C3 complete-or-error·exact checkpoint·idempotency
- C4 shared store→Root→Doc, 효과/readback/handoff까지 lease
- C5 상태머신·안전 로그·내부 identity 비노출
- C6 synthetic 같은-Mac만, actual terminal/fixture/source evidence
- MCP/신규 API/AI/타 플랫폼/컴퓨터/사람 GUI/최종 RC 제외
문서 계약:
- PROJECT/README/ROADMAP/SCHEDULE/MVP_RELEASE 역할 분리
- 변경 source index와 조건부 module/declaration 동기화
- 보관 근거는 phase026, cache/완료 복제 금지
미확정:
- Phase2 Canvas·Native metadata·Search worker/rebuild·actual repair/status·backup snapshot은 scoped 완료; backup restore/apply·old compensation owner 보호 미완료
- Phase3 실제 삭제 runtime/복구·기존 Assets action 미완료
- Phase4 최신 동일 source app/DMG initial/restart·영향/성능·문서 완료 감사 미완료
- 다음 metadata 감사 주의: core Archive/RemoveAssetMetadata는 Native 미연결; Remove는 association count만 검사하므로 D1 원본 삭제 command의 대체로 연결하지 않음(`asset_lifecycle.rs::RemoveAssetMetadataUsecase`)
- backup apply는 snapshot의 schema3 import owner로 old cleanup 권한을 부활시키지 않도록 검증/무효화해야 함; 현재 raw folder replacement는 미인증
