# IEUM Cold Wallet v0.2.3

## 수정 내용

- IEUM 로고를 이용해 Tauri 데스크톱 번들용 아이콘 세트를 생성했습니다.
- Linux AppImage가 요구하는 정사각형 PNG 아이콘을 추가했습니다.
- Windows 설치 프로그램과 실행 파일용 `icon.ico`를 추가했습니다.
- macOS 애플리케이션용 `icon.icns`를 추가했습니다.
- `tauri.conf.json`의 번들 아이콘 목록을 설정했습니다.
- 앱, npm, Cargo, Tauri 버전을 `0.2.3`으로 통일했습니다.

## 확인 명령

```bash
npm run build
cd src-tauri
cargo fmt --all --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo tauri build
```
