# IEUM Cold Wallet v0.1.0 초기 소스

## 포함 내용

- Rust + Tauri 2 데스크톱 앱
- USB 금고 v2 생성·조회
- Argon2id + XChaCha20-Poly1305 개인키 암호화
- IEUM Mainnet Chain ID `21004` 거래 검토
- EIP-155 legacy raw transaction 오프라인 서명
- 네트워크·shell·clipboard 권한 없는 Tauri capability/CSP
- 한국어 반응형 UI
- 단위 테스트, GitHub Actions CI, 위협 모델, 보안 정책, 출시 체크리스트

## 검증 상태

- 프런트엔드 TypeScript 및 Vite production build 통과
- `git diff --check` 통과
- 현재 작업 환경에 Rust toolchain이 없어 Rust fmt/clippy/test는 실행하지 못함
- GitHub Actions에서 Rust fmt/clippy/test와 Linux Tauri 의존성 빌드를 검증하도록 구성

## 2026-08-20 컴파일 수정

- Tauri 기본 앱 아이콘 `src-tauri/icons/icon.png` 추가
- `while` 본문의 `f.pop()` 반환값을 버리도록 세미콜론 추가
- RLP 정수 byte slice 타입을 `&[u8]`로 명시해 추론 오류 수정

## 주의

독립 보안 검토와 IEUM Chain raw transaction 교차 호환 시험 전에는 실제 재단 자금을
보관하지 마세요. 이 버전은 초기 개발·시험용입니다.
