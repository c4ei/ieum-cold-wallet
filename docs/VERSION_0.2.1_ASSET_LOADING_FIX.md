# IEUM Cold Wallet v0.2.1

## 수정 내용

- Tauri의 사용자 지정 프로토콜과 로컬 파일 실행 환경에서 CSS와 로고가 누락되지 않도록 Vite 자산 경로를 상대경로로 변경했습니다.
- HTML의 중복 Content Security Policy 선언을 제거하고 `tauri.conf.json`의 앱 보안 정책만 사용하도록 정리했습니다.
- 화면과 npm, Cargo, Tauri 버전을 `0.2.1`로 통일했습니다.

## 확인 방법

`npm run build` 후 `dist/index.html`의 JavaScript와 CSS 경로가 `./assets/`로 시작해야 합니다.
