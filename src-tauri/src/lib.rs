use argon2::{Algorithm, Argon2, Params, Version};
use base64::{Engine, engine::general_purpose::STANDARD as B64};
use chacha20poly1305::{
    XChaCha20Poly1305, XNonce,
    aead::{Aead, KeyInit},
};
use k256::ecdsa::SigningKey;
use rand_core::{OsRng, RngCore};
use rlp::RlpStream;
use serde::{Deserialize, Serialize};
use sha3::{Digest, Keccak256};
use std::{fs, path::Path};
use zeroize::Zeroize;

const CHAIN_ID: u64 = 21_004;
const KDF_MEMORY_KIB: u32 = 65_536;
const KDF_ITERATIONS: u32 = 3;

#[derive(Serialize, Deserialize)]
struct Vault {
    version: u32,
    address: String,
    created_at: String,
    kdf: Kdf,
    cipher: Cipher,
}
#[derive(Serialize, Deserialize)]
struct Kdf {
    algorithm: String,
    memory_kib: u32,
    iterations: u32,
    parallelism: u32,
    salt: String,
}
#[derive(Serialize, Deserialize)]
struct Cipher {
    algorithm: String,
    nonce: String,
    ciphertext: String,
}
#[derive(Serialize)]
struct VaultInfo {
    address: String,
    created_at: String,
    version: u32,
}
#[derive(Clone, Serialize, Deserialize)]
struct UnsignedTx {
    chain_id: u64,
    nonce: u64,
    gas_price: String,
    gas_limit: u64,
    to: String,
    value: String,
    #[serde(default = "empty_data")]
    data: String,
}
fn empty_data() -> String {
    "0x".into()
}

fn validate_password(password: &str) -> Result<(), String> {
    if password.chars().count() < 12 {
        Err("비밀번호는 12자 이상이어야 합니다.".into())
    } else {
        Ok(())
    }
}
fn address(key: &SigningKey) -> String {
    let point = key.verifying_key().to_encoded_point(false);
    let hash = Keccak256::digest(&point.as_bytes()[1..]);
    format!("0x{}", hex::encode(&hash[12..]))
}
fn derive(password: &str, kdf: &Kdf) -> Result<[u8; 32], String> {
    let salt = B64
        .decode(&kdf.salt)
        .map_err(|_| "금고 salt가 손상되었습니다.")?;
    let params = Params::new(kdf.memory_kib, kdf.iterations, kdf.parallelism, Some(32))
        .map_err(|e| e.to_string())?;
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut out = [0u8; 32];
    argon
        .hash_password_into(password.as_bytes(), &salt, &mut out)
        .map_err(|_| "키 파생에 실패했습니다.")?;
    Ok(out)
}
fn load(path: &str) -> Result<Vault, String> {
    serde_json::from_slice(&fs::read(path).map_err(|e| format!("금고를 읽을 수 없습니다: {e}"))?)
        .map_err(|_| "금고 JSON이 손상되었습니다.".into())
}
fn info(v: &Vault) -> VaultInfo {
    VaultInfo {
        address: v.address.clone(),
        created_at: v.created_at.clone(),
        version: v.version,
    }
}

#[tauri::command]
fn create_vault(path: String, password: String) -> Result<VaultInfo, String> {
    validate_password(&password)?;
    if Path::new(&path).exists() {
        return Err("같은 경로에 파일이 이미 있습니다. 덮어쓰지 않았습니다.".into());
    }
    let mut secret = [0u8; 32];
    OsRng.fill_bytes(&mut secret);
    let signing = SigningKey::from_bytes((&secret).into())
        .map_err(|_| "안전한 개인키 생성에 실패했습니다.")?;
    let mut salt = [0u8; 16];
    let mut nonce = [0u8; 24];
    OsRng.fill_bytes(&mut salt);
    OsRng.fill_bytes(&mut nonce);
    let kdf = Kdf {
        algorithm: "argon2id-v1.3".into(),
        memory_kib: KDF_MEMORY_KIB,
        iterations: KDF_ITERATIONS,
        parallelism: 1,
        salt: B64.encode(salt),
    };
    let mut key = derive(&password, &kdf)?;
    let cipher = XChaCha20Poly1305::new((&key).into());
    let encrypted = cipher
        .encrypt(XNonce::from_slice(&nonce), secret.as_ref())
        .map_err(|_| "금고 암호화에 실패했습니다.")?;
    let vault = Vault {
        version: 2,
        address: address(&signing),
        created_at: chrono::Utc::now().to_rfc3339(),
        kdf,
        cipher: Cipher {
            algorithm: "xchacha20-poly1305".into(),
            nonce: B64.encode(nonce),
            ciphertext: B64.encode(encrypted),
        },
    };
    let bytes = serde_json::to_vec_pretty(&vault).map_err(|e| e.to_string())?;
    fs::write(&path, bytes).map_err(|e| format!("금고 저장 실패: {e}"))?;
    secret.zeroize();
    key.zeroize();
    Ok(info(&vault))
}
#[tauri::command]
fn inspect_vault(path: String) -> Result<VaultInfo, String> {
    let v = load(&path)?;
    if v.version != 2 {
        return Err("지원하지 않는 금고 버전입니다.".into());
    }
    Ok(info(&v))
}

fn parse_u128(value: &str, label: &str) -> Result<u128, String> {
    value
        .parse()
        .map_err(|_| format!("{label}은 10진수 정수 문자열이어야 합니다."))
}
fn tx_values(tx: &UnsignedTx) -> Result<(u128, u128, Vec<u8>), String> {
    if tx.chain_id != CHAIN_ID {
        return Err(format!("Chain ID가 IEUM 메인넷 {CHAIN_ID}가 아닙니다."));
    }
    let to = tx.to.strip_prefix("0x").unwrap_or(&tx.to);
    if to.len() != 40 || !to.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("받는 주소가 올바르지 않습니다.".into());
    }
    let value = parse_u128(&tx.value, "수량")?;
    let gas_price = parse_u128(&tx.gas_price, "gas_price")?;
    if tx.gas_limit < 21_000 {
        return Err("gas_limit은 21000 이상이어야 합니다.".into());
    }
    let data = hex::decode(tx.data.strip_prefix("0x").unwrap_or(&tx.data))
        .map_err(|_| "data가 hex가 아닙니다.")?;
    Ok((value, gas_price, data))
}
fn ieum(wei: u128) -> String {
    let whole = wei / 10u128.pow(18);
    let frac = wei % 10u128.pow(18);
    if frac == 0 {
        return whole.to_string();
    }
    let mut f = format!("{frac:018}");
    while f.ends_with('0') {
        f.pop();
    }
    format!("{whole}.{f}")
}
#[tauri::command]
fn review_transaction(transaction: UnsignedTx) -> Result<String, String> {
    let (value, gas_price, data) = tx_values(&transaction)?;
    let fee = gas_price
        .checked_mul(transaction.gas_limit as u128)
        .ok_or("수수료가 범위를 넘습니다.")?;
    Ok(format!(
        "네트워크: IEUM Mainnet ({})\nNonce: {}\n받는 주소: {}\n수량: {} IEUM\n최대 수수료: {} IEUM{}",
        transaction.chain_id,
        transaction.nonce,
        transaction.to,
        ieum(value),
        ieum(fee),
        data_summary(&transaction.to, &data)
    ))
}

// 계약 호출이 섞인 거래를 단순 송금처럼 보이지 않게 확인 화면에 따로 알린다.
const IEUM_NAMES_CONTRACT: &str = "0x0336e6a1ff78f930acb6abd87783a27f50e6b97f";
fn data_summary(to: &str, data: &[u8]) -> String {
    if data.is_empty() {
        return String::new();
    }
    let selector = if data.len() >= 4 {
        format!("0x{}", hex::encode(&data[..4]))
    } else {
        "(4바이트 미만)".into()
    };
    let target = if to.eq_ignore_ascii_case(IEUM_NAMES_CONTRACT) {
        " · 대상: .ieum 이름 계약"
    } else {
        ""
    };
    format!(
        "\n\n⚠ 계약 호출 포함: {}바이트, 함수 {selector}{target}\n단순 송금이 아닙니다. 이 거래를 만든 곳과 목적을 확인한 뒤 서명하세요.",
        data.len()
    )
}

fn rlp_int(stream: &mut RlpStream, value: u128) {
    if value == 0 {
        stream.append_empty_data();
        return;
    }
    let bytes = value.to_be_bytes();
    let first = bytes.iter().position(|b| *b != 0).unwrap();
    let encoded: &[u8] = &bytes[first..];
    stream.append(&encoded);
}
fn unsigned_rlp(
    tx: &UnsignedTx,
    value: u128,
    gas_price: u128,
    data: &[u8],
) -> Result<Vec<u8>, String> {
    let to = hex::decode(tx.to.trim_start_matches("0x")).map_err(|_| "주소 hex 오류")?;
    let mut s = RlpStream::new_list(9);
    rlp_int(&mut s, tx.nonce as u128);
    rlp_int(&mut s, gas_price);
    rlp_int(&mut s, tx.gas_limit as u128);
    s.append(&to.as_slice());
    rlp_int(&mut s, value);
    s.append(&data);
    rlp_int(&mut s, tx.chain_id as u128);
    s.append_empty_data();
    s.append_empty_data();
    Ok(s.out().to_vec())
}
#[tauri::command]
fn sign_transaction(
    path: String,
    password: String,
    transaction: UnsignedTx,
) -> Result<String, String> {
    validate_password(&password)?;
    let (value, gas_price, data) = tx_values(&transaction)?;
    let vault = load(&path)?;
    let mut key = derive(&password, &vault.kdf)?;
    let nonce = B64.decode(&vault.cipher.nonce).map_err(|_| "nonce 손상")?;
    let encrypted = B64
        .decode(&vault.cipher.ciphertext)
        .map_err(|_| "암호문 손상")?;
    let cipher = XChaCha20Poly1305::new((&key).into());
    let mut secret = cipher
        .decrypt(XNonce::from_slice(&nonce), encrypted.as_ref())
        .map_err(|_| "비밀번호가 틀렸거나 금고가 변조되었습니다.")?;
    let signing = SigningKey::from_slice(&secret).map_err(|_| "개인키가 손상되었습니다.")?;
    if address(&signing).to_lowercase() != vault.address.to_lowercase() {
        secret.zeroize();
        key.zeroize();
        return Err("금고 주소 검증에 실패했습니다.".into());
    }
    let signing_rlp = unsigned_rlp(&transaction, value, gas_price, &data)?;
    let digest = Keccak256::new_with_prefix(&signing_rlp);
    let (sig, recovery) = signing
        .sign_digest_recoverable(digest)
        .map_err(|_| "거래 서명 실패")?;
    let bytes = sig.to_bytes();
    let v = 35 + transaction.chain_id * 2 + u64::from(recovery.to_byte());
    let to = hex::decode(transaction.to.trim_start_matches("0x")).map_err(|_| "주소 hex 오류")?;
    let mut out = RlpStream::new_list(9);
    rlp_int(&mut out, transaction.nonce as u128);
    rlp_int(&mut out, gas_price);
    rlp_int(&mut out, transaction.gas_limit as u128);
    out.append(&to.as_slice());
    rlp_int(&mut out, value);
    out.append(&data);
    rlp_int(&mut out, v as u128);
    rlp_int(
        &mut out,
        u128::from_be_bytes(bytes[..32].try_into().unwrap()),
    );
    rlp_int(
        &mut out,
        u128::from_be_bytes(bytes[32..].try_into().unwrap()),
    );
    secret.zeroize();
    key.zeroize();
    Ok(format!("0x{}", hex::encode(out.out())))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            create_vault,
            inspect_vault,
            review_transaction,
            sign_transaction
        ])
        .run(tauri::generate_context!())
        .expect("IEUM Cold Wallet 실행 실패")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn amount_format() {
        assert_eq!(ieum(1_120_000_000_000_000_000), "1.12")
    }
    #[test]
    fn rejects_wrong_chain() {
        let tx = UnsignedTx {
            chain_id: 1,
            nonce: 0,
            gas_price: "1".into(),
            gas_limit: 21000,
            to: format!("0x{}", "11".repeat(20)),
            value: "1".into(),
            data: "0x".into(),
        };
        assert!(review_transaction(tx).unwrap_err().contains("21004"));
    }
    #[test]
    fn review_warns_contract_call() {
        let plain = UnsignedTx {
            chain_id: CHAIN_ID,
            nonce: 0,
            gas_price: "1".into(),
            gas_limit: 21000,
            to: format!("0x{}", "11".repeat(20)),
            value: "1".into(),
            data: "0x".into(),
        };
        assert!(
            !review_transaction(plain.clone())
                .unwrap()
                .contains("계약 호출")
        );
        let call = UnsignedTx {
            to: "0x0336E6A1ff78F930aCB6Abd87783A27F50e6B97f".into(),
            gas_limit: 200000,
            data: "0x12345678abcd".into(),
            ..plain
        };
        let text = review_transaction(call).unwrap();
        assert!(text.contains("계약 호출 포함: 6바이트, 함수 0x12345678"));
        assert!(text.contains(".ieum 이름 계약"));
    }
}
