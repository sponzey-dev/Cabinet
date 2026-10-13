# 작업 070: Packaged Graph 입력 최종 승인
Status: Completed

## 목표와 범위
- [x] 실제 release 앱에서 Home/Global/Local의 pointer, keyboard, activation과 context 입력을 검증했다.
- [x] node drag가 accidental open 없이 위치를 고정하고 reload 뒤 설정 namespace가 복원되는지 확인했다.
- 제외: 새 기능, 디자인 변경, 자동 테스트로 이미 닫힌 대규모 성능 gate 재구현.

## 검증
- [x] BASELINE: current release app과 source state가 task069와 task071 결과를 포함하는지 확인했다.
- [x] INPUT: hover, custom-only context, wheel zoom, background pan, keyboard zoom/pan, single-click open과 drag-without-open을 확인했다.
- [x] SETTINGS: task072 수정 후 저장된 `첨부 포함`, 독립 camera와 Global/Local namespace가 release 재시작에서 복원됨을 확인했다.
- [x] DOCS: 최종 증거와 fingerprint를 기준 문서와 plan에 동기화한다.
- [x] REVIEW: internal ID/path 노출, blank/freeze, accidental activation과 resource 잔존을 확인한다.

## 결과
- 변경: task071에서 native context menu를 차단했고, task072에서 startup preference load와 초기 Graph query의 경쟁을 제거했다.
- 테스트: desktop 925/925, Rust desktop shell 전체, 나머지 Rust workspace 전체, asset/release build, packaged initial/restart/scale와 actual pointer/keyboard/context/drag/resize/route/restart gate PASS.
- 지문: source `50773918e276b122876e988a26f8cca0325bc7869f3189df30997cb428d69150`, app `0e9e90ea00a45559a7a2bcb73203688ff6605bd66c612b38081ea098001b02f0`.
- 문서: `.tasks/plan.md`, `README.md`, `PROJECT.md`, `ROADMAP.md`, task065-task072를 실제 완료 상태로 동기화했다.
- 위험/다음: 현재 계획의 필수 자동·수동 gate에 남은 차단 항목이 없다.
