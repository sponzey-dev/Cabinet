# Task 052. Desktop build source와 app identity 동결

## 1. Task Purpose
- [x] 실제 desktop build 입력 source와 생성 artifact fingerprint를 하나의 immutable build identity로 결합한다.
- [x] evidence 생성 시 서로 다른 source와 app build의 fingerprint를 조합하지 못하게 한다.
- [x] build가 사용한 repository source manifest를 추정 목록이 아니라 bundler 결과에서 수집한다.

## 2. Current Context
- [x] Task 051에서 실제 dist 세 artifact의 app fingerprint 계약을 완료했다.
- [x] source fingerprint 순수 계약은 존재하지만 현재 테스트는 `src/*.ts` 전체를 별도로 스캔해 실제 bundle 입력과 차이가 날 수 있다.
- [x] desktop builder는 esbuild를 사용하지만 metafile/source input manifest를 반환하지 않는다.
- [x] public HTML/CSS도 app output에 영향을 주므로 source manifest에 포함해야 한다.

## 3. Scope
### Included
- [x] desktop asset builder가 esbuild repository input과 public HTML/CSS의 정렬된 relative source path를 반환하게 한다.
- [x] source/app fingerprint와 각 count를 검증해 combined build identity를 만드는 순수 계약을 구현한다.
- [x] 현재 build를 실행하고 실제 source/app fingerprint가 재현되는 integration test를 추가한다.
### Excluded
- [x] Rust/Tauri native binary source 및 code-signing identity는 후속 범위다.
- [x] evidence receipt 영속화와 전체 139개 requirement 매핑은 포함하지 않는다.
- [x] 제품 runtime에 build manifest나 Node.js를 포함하지 않는다.

## 4. Functional Units
### Functional Unit 1. Build source manifest
- [x] esbuild metafile input 중 repository 내부이며 `node_modules`가 아닌 경로만 수집한다.
- [x] `apps/desktop/public/index.html`, `styles.css`를 source path에 포함한다.
- [x] path는 repository-relative, 중복 없는 정렬된 immutable 목록으로 반환한다.

### Functional Unit 2. Combined build identity
- [x] 입력은 source digest/file count와 app digest/artifact count/total bytes다.
- [x] 모든 digest와 양의 count를 검증하고 length-framed combined SHA-256을 생성한다.
- [x] 출력은 source/app/combined digest와 count만 포함하고 path, 원문, timestamp를 포함하지 않는다.

### Functional Unit 3. Actual build integration
- [x] builder 결과 source path의 내용을 adapter에서 읽어 source fingerprint를 계산한다.
- [x] dist artifact bytes로 app fingerprint를 계산한다.
- [x] 두 결과로 build identity를 생성하고 반복 계산이 동일함을 검증한다.

## 5. Architecture Notes
- [x] pure build identity 계약은 filesystem, crypto와 bundler를 import하지 않는다.
- [x] esbuild/filesystem/crypto는 build 및 test adapter 경계에 둔다.
- [x] runtime domain/usecase/UI 의존성을 변경하지 않는다.

## 6. Configuration Rules
- [x] 환경 변수와 설정 파일을 추가하지 않는다.
- [x] root와 hash 함수는 호출 시 명시적으로 전달한다.
- [x] build 도중 source/app identity를 재설정하지 않는다.

## 7. Logging Requirements
- [x] Product Log와 Field Debug Log 변경은 없다.
- [x] Development 출력은 digest와 count만 허용하고 절대 경로와 source 원문을 남기지 않는다.

## 8. State Machine Requirements
- [x] 결정적 build 조립이며 runtime 상태머신 대상이 아니다.

## 9. TDD Plan
- [x] build identity module 부재와 builder source manifest 부재 RED를 먼저 확인한다.
- [x] invalid digest/count와 content 변경 identity 차이를 테스트한다.
- [x] builder 최소 변경 후 current integration test와 기존 asset build를 통과시킨다.

## 10. Implementation Checklist
- [x] `desktop_build_identity_contract.ts`와 focused test를 먼저 추가한다.
- [x] `desktop_asset_builder.mjs`에서 esbuild metafile source manifest를 반환한다.
- [x] 실제 source/app fingerprint integration을 연결한다.
- [x] focused evidence tests와 desktop build를 실행한다.

## 11. Validation Checklist
- [x] source manifest가 실제 bundle repository inputs와 public HTML/CSS를 포함한다.
- [x] source/app/combined digest가 모두 64자리 lowercase SHA-256이다.
- [x] 같은 build 결과는 같은 identity를 생성하고 source 또는 artifact 변경은 identity를 바꾼다.
- [x] 결과에 절대 경로, source 원문과 timestamp가 없다.

## 12. Completion Report
- [x] `desktop_build_identity_contract.ts` 부재 RED와 최소 구현 뒤 `sourcePaths` 부재 RED를 순서대로 확인했다.
- [x] `desktop_asset_builder.mjs`가 esbuild metafile repository inputs와 public HTML/CSS를 정렬된 source manifest로 반환하게 했다.
- [x] build identity 계약 및 실제 build integration test를 추가하고 관련 focused 테스트 18개 통과, 실패 0개를 확인했다.
- [x] current source fingerprint는 `1efccbf40c571ccfb523a7eeb11d03e7c9318f7a66b1af39f9549876608e4892`, source input은 89개다.
- [x] current app fingerprint는 `aa1efce7fa7bb284af6e9d8979fbd48dd7260db30cd752f4f5dbcfa20951b66b`, artifact는 3개, 3,259,348 bytes다.
- [x] combined identity fingerprint는 `f6912b5c456e12ecc17ba5f48f364a15b87e95c806a22ae349da6120ba1e93ea`다.
- [x] 다음 gap은 evidence metadata를 이 immutable identity에서 생성해 source/app fingerprint의 수동 조합을 차단하는 것이다.

## 13. Next Task Decision Hook
- [x] build identity를 requirement evidence metadata에 주입하는 Task 053이 필요하다고 판단했다.
- [x] plan 목표가 남으므로 Task 053을 생성하고 즉시 실행한다.

## 14. Stop Conditions
- [ ] esbuild metafile이 repository source를 안정적으로 구분하지 못한다.
- [ ] current build output이 동일 source에서 결정적으로 생성되지 않는다.
