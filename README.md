# IEUM Cold Wallet v0.2.2

IEUM Chain ID `21004` 전용 USB 기반 오프라인 거래 서명기입니다. 개인키는 Argon2id와
XChaCha20-Poly1305로 암호화되며 앱은 RPC, HTTP, shell, clipboard 권한을 요청하지 않습니다.

> 이 소프트웨어는 Secure Element가 있는 하드웨어 지갑이 아닙니다. 큰 금액을 보관하기
> 전에 독립 보안 검토, 소액 송금, 백업 복구 훈련을 완료하세요.

## 현재 기능

- 운영체제 CSPRNG를 사용한 secp256k1 계정 생성
- Argon2id(64 MiB, 3회) + XChaCha20-Poly1305 `vault v2`
- 공개 주소만 비밀번호 없이 확인
- IEUM Mainnet Chain ID, 주소, 수량, 수수료 검토
- EIP-155 legacy raw transaction 오프라인 서명
- 한국어·영어·러시아어·중국어·힌디어 UI
- 초보자를 위한 3단계 진행 안내와 IEUM 궤도 로고
- CSP `connect-src 'none'` 및 Tauri 네트워크/셸 플러그인 미사용
- 포커스를 잃으면 비밀번호 입력 제거, 서명 직후 비밀 메모리 zeroize

## 개발 검증

```bash
npm ci
npm run build
cd src-tauri
cargo fmt --all --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

개발 실행:

```bash
npm run tauri dev
```

Windows 설치 파일 생성:

```powershell
npm ci
npm run tauri build
```

## unsigned 거래 형식

모든 숫자 금액은 JavaScript 정밀도 손실을 피하기 위해 10진수 문자열로 전달합니다.

```json
{
  "chain_id": 21004,
  "nonce": 0,
  "gas_price": "1000000000000",
  "gas_limit": 21000,
  "to": "0x1111111111111111111111111111111111111111",
  "value": "1000000000000000000",
  "data": "0x"
}
```

## USB 운영 원칙

1. 전용 오프라인 PC에서 앱과 금고를 생성합니다.
2. 금고 백업 2개와 비밀번호 기록을 서로 다른 장소에 보관합니다.
3. 온라인 PC에서는 unsigned 거래만 만들고 별도 전달 USB로 옮깁니다.
4. 오프라인 PC에서 주소·금액·수수료를 확인하고 서명합니다.
5. signed raw transaction만 온라인 PC로 가져와 전파합니다.
6. `.vault.json`, 비밀번호, 개인키는 Git·클라우드·메신저에 올리지 않습니다.

USB 무인 AutoRun은 의도적으로 지원하지 않습니다. 사용자가 직접 실행하거나 신뢰하는
전용 PC의 실행 도우미를 사용해야 합니다.

## 출시 전 필수 작업

- IEUM Chain의 raw transaction decoder와 교차 호환 테스트
- nonce 만료/재사용 방지 정책
- vault 원자적 저장과 파일 권한 강화
- Windows 코드 서명과 재현 가능한 release
- 백업·복원 UI 및 변경 불가능한 감사 로그
- 독립 암호·공급망 보안 검토
