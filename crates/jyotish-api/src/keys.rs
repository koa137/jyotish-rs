//! API keys: `jrs_` + 32 base62 characters from a CSPRNG. Only their SHA-256
//! hash is stored; a 12-character prefix identifies a key in admin output.

use rand::Rng;
use sha2::{Digest, Sha256};

const ALPHABET: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

/// A new random key.
pub fn generate() -> String {
    let mut rng = rand::rng();
    let body: String = (0..32).map(|_| ALPHABET[rng.random_range(0..ALPHABET.len())] as char).collect();
    format!("jrs_{body}")
}

/// SHA-256 of `s`, as lowercase hex (keys; also hashed IPs and addresses).
pub fn hash(s: &str) -> String {
    Sha256::digest(s.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

/// The display prefix: `jrs_` and the next 8 characters.
pub fn prefix(key: &str) -> String {
    key.chars().take(12).collect()
}

/// Whether `s` has a key's shape.
pub fn looks_like_key(s: &str) -> bool {
    s.len() == 36 && s.starts_with("jrs_") && s[4..].bytes().all(|b| b.is_ascii_alphanumeric())
}
