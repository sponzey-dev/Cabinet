# 작업 071: DMG 분리 실패 시 mounted tree 정리 방지
Status: Completed

## 목표
- [x] Phase4/A4 package 자원 안전성: detach 실패 시 경로를 건드리지 않고, 나머지는 rmdir로 빈 mountpoint만 제거한다. Partial attach/nonempty/detach 실패의 synthetic bytes 보존과 typed failure, 정상 detach 뒤 mountpoint 부재를 확인했다.
- 인수 기준: synthetic mount tree에 marker가 있고 detach가 실패하면 marker bytes/경로 보존·typed 실패. 성공 detach 후 빈 mountpoint 없음. Attach 실패의 비어 있지 않은 경로도 탐색/삭제하지 않고 실패한다.

## 범위
- 기존 `verifyUnsignedMacosDmgAppIdentity` cleanup 경계와 injected DMG executor tests, 직접 source index만 수정한다. 기존 identity/digest/readonly attach/실패 code와 task070 transaction을 유지한다.
- Tests의 fake detach는 실제 unmount처럼 synthetic mounted app를 직접 정리해 정상 경로를 모델링한다. 실패 fixture 정리는 test가 exact owned 경로만 수행한다.
- 제외: 실제 hdiutil mount/강제 detach/OS 설정/실사용 경로, 신규 recovery 서비스/API, 실제 package 인수 대체.

## 검증
- [x] RED: 기존 detach 실패 test에 mounted executable bytes 보존 검사를 추가했다. Actual exit1/41PASS1FAIL/0skip, `ENOENT`로 mounted executable 소실 검출, `/tmp/cabinet-dmg-detach-cleanup-red.log`. 실제 hdiutil 실행/원본 손상 증거는 아니며 synthetic injected mount tree에서 기존 recursive cleanup을 확인했다. 실패 fixture는 exact test-owned mountpoint를 finally 정리했다.
- [x] GREEN: 집중42PASS 후 partial attach/unconfirmed detach/mismatch+detach 실패 세 경계 추가, 직접 runner45/probe·notice36=81PASS/0skip/exit0, `/tmp/cabinet-dmg-detach-cleanup-consumers.log` session96018. 기존 readonly attach·digest·primary/cleanup error 우선순위·task070 rollback 유지.
- [x] REVIEW: 예상 verifier/test/두 source index만 변경. Fake detach가 실제 unmount처럼 owned synthetic 앱을 제거하며 finally 정리는 tmpdir 바로 아래 exact 소유 mountpoint만 수행한다. 전체TS85480 exit0/1119PASS/0FAIL/0skip/40.268s, `/tmp/cabinet-dmg-detach-cleanup-full-ts.log`; 전·후 sourcebb3487c739e402d1045acedcfd4202896eba76bd0962dcec362d818d7c257733/1444files 동일. `git diff --check` PASS. 실제 mount/패키지 변경 없음.

## 결과
- 선행: task070 runner/CLI DMG transaction·78directPASS/1116fullTSPASS 완료. 현재 source87825e59…/1444files. 실제 artifact는 변경하지 않았다.
- 자원: synthetic mountpoints는 exact test ownership으로 finally 정리하며 실제 package build는 이 작업 마감 뒤 fixed output에서만 수행한다.
- 테스트: RED41PASS/1FAIL→GREEN42PASS→경계/직접81PASS→전체TS1119PASS. 실패 로그 보존. Rust runtime 변경이 없어 task069 기능 근거를 재사용하며 변경 후 Rust 전체 실행으로 주장하지 않는다. 실제 hdiutil 동작은 다음 package 인수에서 검증한다.
- 다음: task072 최신 unsigned app/DMG build와 source/artifact identity. A4 전체 미완료.
