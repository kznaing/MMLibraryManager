use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::Read;
use std::time::{SystemTime, UNIX_EPOCH};

const SESSION_TTL_SECS: u64 = 60 * 60 * 24 * 7; // 7 days

pub fn generate_random_hex(num_bytes: usize) -> String {
    let mut buf = vec![0u8; num_bytes];
    if let Ok(mut f) = File::open("/dev/urandom") {
        if f.read_exact(&mut buf).is_ok() {
            return to_hex(&buf);
        }
    }
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{nanos:016x}")
}

pub fn verify_credentials(
    input_user: &str,
    input_pass: &str,
    expected_user: &str,
    expected_pass_hash: &str,
) -> bool {
    constant_time_eq(input_user.as_bytes(), expected_user.as_bytes())
        && verify_password_hash(input_pass, expected_pass_hash)
}

pub fn hash_password_with_salt(password: &str, salt: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(salt.as_bytes());
    hasher.update(b":");
    hasher.update(password.as_bytes());
    let digest = hasher.finalize();
    format!("{salt}${}", to_hex(&digest))
}

pub fn verify_password_hash(password: &str, stored: &str) -> bool {
    let Some((salt, expected_hex)) = stored.split_once('$') else {
        return false;
    };
    if salt.is_empty() || expected_hex.is_empty() {
        return false;
    }
    let computed = hash_password_with_salt(password, salt);
    let Some((_, computed_hex)) = computed.split_once('$') else {
        return false;
    };
    constant_time_eq(computed_hex.as_bytes(), expected_hex.to_ascii_lowercase().as_bytes())
}

pub fn create_token(username: &str, secret: &str) -> String {
    let now = current_unix_secs();
    let exp = now + SESSION_TTL_SECS;
    let payload = format!("{username}:{exp}");
    let sig = hmac_sha256_hex(secret.as_bytes(), payload.as_bytes());
    format!("{payload}:{sig}")
}

pub fn verify_token(token: &str, secret: &str) -> Option<String> {
    let mut parts = token.rsplitn(2, ':');
    let sig = parts.next()?;
    let payload = parts.next()?;
    let expected_sig = hmac_sha256_hex(secret.as_bytes(), payload.as_bytes());
    if !constant_time_eq(sig.as_bytes(), expected_sig.as_bytes()) {
        return None;
    }

    let (username, exp_str) = payload.rsplit_once(':')?;
    let exp: u64 = exp_str.parse().ok()?;
    if current_unix_secs() > exp {
        return None;
    }
    Some(username.to_string())
}

fn current_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn hmac_sha256_hex(key: &[u8], data: &[u8]) -> String {
    const BLOCK_SIZE: usize = 64;
    let mut key_block = [0u8; BLOCK_SIZE];
    if key.len() > BLOCK_SIZE {
        let hashed = Sha256::digest(key);
        key_block[..hashed.len()].copy_from_slice(&hashed);
    } else {
        key_block[..key.len()].copy_from_slice(key);
    }

    let mut ipad = [0x36u8; BLOCK_SIZE];
    let mut opad = [0x5cu8; BLOCK_SIZE];
    for i in 0..BLOCK_SIZE {
        ipad[i] ^= key_block[i];
        opad[i] ^= key_block[i];
    }

    let mut inner = Sha256::new();
    inner.update(ipad);
    inner.update(data);
    let inner_hash = inner.finalize();

    let mut outer = Sha256::new();
    outer.update(opad);
    outer.update(inner_hash);
    let result = outer.finalize();

    to_hex(&result)
}

fn to_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_roundtrip_and_tamper() {
        let token = create_token("admin", "super-secret");
        assert_eq!(verify_token(&token, "super-secret").as_deref(), Some("admin"));
        assert_eq!(verify_token(&token, "wrong-secret"), None);
        let tampered = format!("{token}a");
        assert_eq!(verify_token(&tampered, "super-secret"), None);
    }

    #[test]
    fn salted_password_hash_verify() {
        let salt = generate_random_hex(8);
        assert_eq!(salt.len(), 16);
        let stored = hash_password_with_salt("admin123", &salt);
        assert!(verify_credentials("admin", "admin123", "admin", &stored));
        assert!(!verify_credentials("admin", "wrong", "admin", &stored));
        assert!(!verify_credentials("other", "admin123", "admin", &stored));
        assert!(!verify_password_hash("admin123", "no-dollar-separator"));
    }
}
