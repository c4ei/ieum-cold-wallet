# IEUM Cold Wallet v0.2.4

## 작업 내용

- 태그를 올리면 Windows, Linux, macOS Intel, macOS Apple Silicon 설치 파일을 각각 빌드합니다.
- `cold-wallet-latest` Release를 매번 교체해 이전 설치 파일이 남지 않게 했습니다.
- 배포 파일 이름을 운영체제별로 고정하고 SHA-256 체크섬을 함께 제공합니다.
- 전문 용어를 줄인 한국어 초보자 사용설명서를 추가했습니다.
- README를 다운로드와 실제 사용 순서 중심으로 개편했습니다.

## 배포 순서

```bash
git switch main
git pull --ff-only origin main
git tag -a v0.2.4 -m "IEUM Cold Wallet v0.2.4"
git push origin v0.2.4
```

Actions의 `Build latest installers`가 성공하면 `cold-wallet-latest` Release가 갱신됩니다.

## 중요한 현재 제한

Cold Wallet은 거래를 검토하고 서명하지만 온라인 전송은 하지 않습니다. IEUM Wallet에 서명 전 JSON 생성과 서명된 Raw Transaction 전송 기능이 있어야 초보자가 전체 과정을 완료할 수 있습니다.
