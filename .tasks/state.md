# 개발 루프 상태
Status: Active
목표: 같은 Mac 기존 앱의 실사용 여정과 복구·재시작을 실제 인수한다.
현재 상세 태스크: 0003
현재 진행 문서: task0003-0011.md, task0003-0009.md
완료 상세 태스크: 0001, 0002, 0022
현재 상태:임시 중복 제목은 사용자 확인과 저장소 대조로 원래대로 복구했다. Apply 진행 표시·한글 조합 추천·중복 안내를 구현했지만 실제 앱 반영 및 검증은 남았다.
다음 작업:중단된 전체 Rust 검사를 다시 실행하고 변경 검증 후 수정 앱을 빌드해 실제 입력·적용 피드백을 확인한다. D의 기존 Graph 이전 버전 상태가 새 앱에서 어떻게 복구되는지 확인한다.
마지막 검증:0011 RED4FAIL→67PASS/0skip, 마지막 입력 RED→최종67PASS. 소비자16·exact frontend Apply/Save/fallback 진단 PASS 재사용. 실제source title 변경 confirmed4current/history/FTS/Graph exact·C95/16·D128/36.
- 한글 조합 중 추천 소실은 사용자 보고로 확인했다. 조합 중 표시·선택 잠금·오래된 응답 무시와 접두어 제거/재입력 수정의 기능 검사 14PASS/0skip. 실제 macOS 앱 반영 및 사람 검증은 아직 미완료다. GUI 입력 중 포함됐던 별도 성능 측정은 인수 근거로 사용하지 않는다.
- 중복 안내는 사용자에게 보이지 않았고 상단 안내 추가의 관련 기능 29PASS다. Graph의 이전 버전 정체는 [readback](task0003-recovery-revision-recommendation-duplicate-rechecked-readback.json)으로 관찰했으며 resolver의 중복 오류와의 인과는 미확정이다.
- 중복 제목 resolver 오류가 projection 갱신을 막는 경로는 별도 테스트에서 재현하고 미해결 링크로 처리하도록 수정했다. 관련 Rust 검사 5PASS. 전체 workspace 검사는 중단되어 결과가 없다. 실제 기존 Graph 정체가 같은 원인인지는 아직 미확정이다.
제약:
- 새 owned fixture4문서/첨부1개/보관 Canvas1개를 재사용한다. old9문서 연속성/전체 lifecycle 인수/새 사람 IME를 주장하지 않는다. build/성능과 GUI를 중첩하지 않는다.
- 실제 사람 인수를 자동 PASS로 바꾸거나 Phase3~5 선행 gate를 건너뛰지 않는다.
- 개인 데이터·다른 Mac·OS 권한 변경 없음. 과거 blocked audit는 당시 기록으로 보존한다.
제약/미완료:UI host 불가·0011 및 추천 수정 실제 앱·Graph 복구·Inbox/미지원 안내 미완료.0010 새 앱 포함/37PASS이나 새 태그 actual 미완료. 전체 READY-03~05 gate/과거 FAIL 유지.
