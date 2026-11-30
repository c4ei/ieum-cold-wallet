# IEUM Cold Wallet v1.0.1.1

<p align="center"><img src="src/assets/ieum-orbit-logo.png" width="150" alt="IEUM Cold Wallet 로고"></p>
<p align="center"><strong>인터넷 없이 IEUM 거래를 확인하고 서명하는 데스크톱 지갑</strong></p>
<p align="center"><a href="https://github.com/c4ei/ieum-cold-wallet/releases/tag/cold-wallet-latest">최신 버전 다운로드</a> · <a href="docs/USER_GUIDE_KO.md">초보자 사용설명서</a> · <a href="SECURITY.md">보안 안내</a></p>

## 무엇을 하는 앱인가요?

IEUM Cold Wallet은 개인키를 암호화된 금고 파일에 보관하고 거래 서명을 오프라인에서 처리합니다. 인터넷에 연결된 일반 지갑은 보낼 거래를 준비하고, 이 앱은 그 내용을 눈으로 확인한 뒤 서명합니다.

개인키와 금고 비밀번호는 서명 결과에 포함되지 않습니다. 앱도 인터넷·셸·클립보드 권한을 사용하지 않습니다.

> 이 앱은 Secure Element가 들어간 Ledger 같은 하드웨어 지갑은 아닙니다. 큰 금액을 넣기 전에 반드시 소액으로 생성 → 입금 → 서명 → 전송 과정을 시험하세요.

## 다운로드

[최신 Release](https://github.com/c4ei/ieum-cold-wallet/releases/tag/cold-wallet-latest)에는 현재 버전의 설치 파일만 유지됩니다.

| 운영체제 | 다운로드 파일 |
| --- | --- |
| Windows 10/11 64비트 | `IEUM-Cold-Wallet-Windows-x64.exe` |
| Apple Silicon Mac | `IEUM-Cold-Wallet-macOS-Apple-Silicon.dmg` |
| Intel Mac | `IEUM-Cold-Wallet-macOS-Intel.dmg` |
| Linux x86_64 | `IEUM-Cold-Wallet-Linux-x86_64.AppImage` |

설치부터 첫 서명까지는 **[초보자 사용설명서](docs/USER_GUIDE_KO.md)**를 따라가면 됩니다.

## 현재 지원하는 기능

- IEUM Mainnet 전용(Chain ID `21004`)
- 새 IEUM 주소와 암호화 금고 만들기
- 비밀번호를 입력하지 않고 내 주소 확인
- 받을 주소·보낼 수량·수수료 확인
- EIP-155 legacy raw transaction 오프라인 서명
- 한국어·영어·러시아어·중국어·힌디어 화면
- Windows, macOS Intel/Apple Silicon, Linux 자동 빌드

## 개발자 확인

```bash
npm ci
npm run build
cd src-tauri
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
cd ..
npm run tauri build
```

## 새 버전 배포

`main`에 검증된 변경을 반영한 뒤 버전 태그를 올리면 네 운영체제용 설치 파일이 자동 생성됩니다.

```bash
git tag -a v1.0.1.1 -m "IEUM Cold Wallet v1.0.1.1"
git push origin v1.0.1.1
```

Actions가 성공하면 `cold-wallet-latest` Release가 새 파일로 교체됩니다. 과거 설치 파일은 해당 최신 Release에 남지 않습니다.

## 꼭 알아둘 점

- `.vault.json`과 비밀번호를 같은 USB 또는 같은 장소에 보관하지 마세요.
- 금고 파일, 비밀번호, 개인키를 GitHub·클라우드·메신저에 올리지 마세요.
- 현재 버전은 거래를 네트워크에 전송하지 않습니다. 서명 결과는 온라인 IEUM Wallet 또는 호환 RPC 도구에서 전송해야 합니다.
- 설치 파일은 아직 코드 서명되지 않아 Windows SmartScreen 또는 macOS 경고가 나타날 수 있습니다.

라이선스: [MIT](LICENSE)
