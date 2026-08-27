# IEUM Cold Wallet agent guide

작업 전에 `docs/PROJECT_CONTINUITY.md`, `README.md`, `docs/THREAT_MODEL.md`, `docs/RELEASE_CHECKLIST.md`, `SECURITY.md`를 읽는다.

## 현재 기준

- 소스 버전: `1.0.1-0`
- 표시/태그: `1.0.1.0` / `v1.0.1.0`
- 안정 Release: `cold-wallet-latest`
- IEUM Mainnet Chain ID `21004` 전용 오프라인 서명기

## 절대 보존할 보안 경계

- Tauri CSP의 `connect-src 'none'`을 유지한다.
- 네트워크, updater, 셸, 외부 URL, 클립보드 권한을 추가하지 않는다.
- vault, seed, private key, 비밀번호를 로그·오류·분석 이벤트·GitHub·AI 응답에 넣지 않는다.
- 거래 서명 전에 chain ID, from/to, 금액, nonce, gas와 fee를 사람이 확인할 수 있게 한다.
- 개인키는 암호화 금고 밖으로 내보내지 않는다. 서명 결과에 비밀정보를 포함하지 않는다.
- 하드웨어 Secure Element 지갑이라고 표현하지 않는다.

## 변경 절차

Cold Wallet은 현재 `dev`가 없으므로 `main`에서 기능 브랜치를 만들고 Draft PR을 사용한다. `main` 직접 push를 피하고 branch protection을 설정하는 것이 우선 운영 개선사항이다.

동작 변경이면 package/Tauri/Cargo의 대응 버전을 함께 마지막 자리 +1 하고 `docs/VERSION_<display>_<TOPIC>.md`, README, 테스트를 갱신한다. 태그 빌드 성공 뒤 `cold-wallet-latest`에는 현재 설치 파일과 `SHA256SUMS.txt`만 유지한다.

## 필수 검증

```bash
npm ci
npm run build
cd src-tauri
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Release에서는 Windows x64, Linux x64, macOS Intel/Apple Silicon 설치 파일과 체크섬을 확인한다. 큰 금액 사용 전 소액 생성→입금→서명→온라인 전송 왕복 테스트를 안내한다.
