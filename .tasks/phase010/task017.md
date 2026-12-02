# 작업 017: Native dependency license and capability gate
Status: Completed

## 목표와 범위
- [x] global shortcut/status bar 후보 dependency의 license, macOS capability, required permission을 repository evidence로 확인한다.
- [x] dual-license product policy와 현재 macOS personal-local release gate에 맞는 dependency selection/deferral을 기록한다.
- 제외: dependency installation, native runtime/UI implementation.

## 방법 선택
- 현재 순간: P2는 global shortcut/status bar를 요구하나 native host dependency 및 capability/license evidence가 없다.
- 대상 언어·실행 단위: Cargo/Tauri manifests and project policy documents.
- 지배적 위험: GPL-only/transitive incompatibility 또는 Accessibility/background clipboard permission을 silent default로 도입하는 것.
- 선택한 방법론·패턴: manifest/license evidence and explicit capability matrix; no dependency addition until license and least-privilege gate is satisfied.
- 검증 근거·종료 기준: candidate, license, capability, permission and decision are documented with manifest evidence.

## 검증
- [x] RED: existing manifest에 global-shortcut candidate/license/capability evidence가 없음을 확인한다.
- [x] GREEN: approved/deferred decision and dependency boundary evidence를 document한다.
- [x] REFACTOR: no code behavior change.
- [x] DOCS: capability/license table and task result를 동기화한다.
- [x] REVIEW: no unapproved dependency, permission, environment config or runtime global setting is added.

## 결과
- 변경: `NATIVE-DEPENDENCY-GATE.md`에 exact-pin 전제의 approved global-shortcut candidate와 existing tray seam, explicit clipboard exclusion을 기록했다.
- 테스트: Not required: no runtime dependency is added.
- 문서: native dependency gate와 README link 동기화 완료.
- 위험/다음: global shortcut crate를 macOS target dependency로 pin하고 native capability adapter/smoke를 구현한다.
