# Release checklist

v0.1.x는 시험판이며 실제 재단 자금을 보관하지 않습니다.

- [ ] `npm install && npm run build`
- [ ] `cargo fmt --all --check`
- [ ] `cargo clippy --all-targets -- -D warnings`
- [ ] `cargo test`
- [ ] IEUM Chain `decode_legacy` 교차 호환 테스트
- [ ] Windows 11 신규 VM 설치·실행 시험
- [ ] 네트워크 차단 패킷 캡처 확인
- [ ] 금고 생성·백업·복원·오류 비밀번호 시험
- [ ] 0.01 IEUM 수신·오프라인 서명·전파 시험
- [ ] 독립 보안 검토
- [ ] 코드 서명 인증서로 실행 파일 서명
- [ ] SHA-256 및 서명된 release manifest 게시

