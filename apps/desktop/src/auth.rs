//! Password / PIN hashing with Argon2id (never store plaintext).

use argon2::password_hash::SaltString;
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};

/// Hash a password (or PIN) into a PHC string: `$argon2id$v=19$m=...$...`.
pub fn hash_secret(secret: &str) -> String {
    // 16 random bytes from a v4 UUID (uuid uses OS randomness internally).
    // Avoids the argon2 `rand_core::OsRng` re-export, whose path/availability
    // changes between password-hash releases.
    let salt = SaltString::encode_b64(uuid::Uuid::new_v4().as_bytes())
        .unwrap_or_else(|_| SaltString::from_b64("AAAAAAAAAAAAAAAAAAAAAA").expect("valid salt literal"));
    Argon2::default()
        .hash_password(secret.as_bytes(), &salt)
        .map(|h| h.to_string())
        .unwrap_or_default()
}

/// Verify a candidate secret against a stored PHC hash.
pub fn verify_secret(secret: &str, stored_hash: &str) -> bool {
    if stored_hash.is_empty() {
        return false;
    }
    match PasswordHash::new(stored_hash) {
        Ok(parsed) => Argon2::default()
            .verify_password(secret.as_bytes(), &parsed)
            .is_ok(),
        Err(_) => false,
    }
}
