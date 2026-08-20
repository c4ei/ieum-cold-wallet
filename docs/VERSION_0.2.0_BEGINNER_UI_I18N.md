# IEUM Cold Wallet v0.2.0

## 변경 내용

- 최초 사용자 기준으로 `금고 생성 → 거래 검토 → 오프라인 서명` 문구를 다시 작성했습니다.
- 현재 단계를 강조하고 완료 단계를 표시하는 3단계 사이드바를 추가했습니다.
- 첨부된 AAH Wallet 화면의 무한대·궤도·세 발광점 모티프를 앱 로고로 적용했습니다.
- 한국어, 영어, 러시아어, 중국어, 힌디어 전환과 선택 언어 저장을 추가했습니다.
- 데스크톱과 작은 화면에 대응하는 프리미엄 다크 UI로 개편했습니다.
- 앱 버전과 npm, Cargo, Tauri 버전을 `0.2.0`으로 통일했습니다.

## 검증

```bash
npm ci
npm run build
cd src-tauri
cargo check
cargo fmt --all --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --release --locked
```

