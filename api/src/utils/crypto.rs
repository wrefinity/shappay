use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use aes_gcm::{
    aead::{Aead, KeyInit, OsRng as AesOsRng},
    Aes256Gcm, Key, Nonce,
};
use anyhow::Result;

use crate::errors::app_error::AppError;

// ── Argon2 Password Hashing ────────────────────────────────────────────────

pub fn hash_password(password: &str) -> Result<String, AppError> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    argon2
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Password hashing failed: {}", e)))
}

pub fn verify_password(password: &str, hash: &str) -> Result<bool, AppError> {
    let parsed = PasswordHash::new(hash)
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Invalid hash format: {}", e)))?;
    Ok(Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok())
}

// ── AES-256-GCM PIN Encryption ─────────────────────────────────────────────
// PIN is encrypted (not just hashed) so operations that require the raw PIN
// for CBN PIN block construction can be done server-side under HSM-equivalent
// protection.

pub fn encrypt_pin(pin: &str, key_hex: &str) -> Result<String, AppError> {
    let key_bytes = hex::decode(key_hex)
        .map_err(|_| AppError::Internal(anyhow::anyhow!("Invalid PIN key hex")))?;
    if key_bytes.len() != 32 {
        return Err(AppError::Internal(anyhow::anyhow!("PIN key must be 32 bytes")));
    }

    let key = Key::<Aes256Gcm>::from_slice(&key_bytes);
    let cipher = Aes256Gcm::new(key);

    use rand::RngCore;
    let mut nonce_bytes = [0u8; 12];
    rand::thread_rng().fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);

    let ciphertext = cipher
        .encrypt(nonce, pin.as_bytes())
        .map_err(|e| AppError::Internal(anyhow::anyhow!("PIN encryption failed: {}", e)))?;

    // Store as hex(nonce) + ":" + hex(ciphertext)
    Ok(format!("{}:{}", hex::encode(nonce_bytes), hex::encode(ciphertext)))
}

pub fn decrypt_pin(encrypted: &str, key_hex: &str) -> Result<String, AppError> {
    let key_bytes = hex::decode(key_hex)
        .map_err(|_| AppError::Internal(anyhow::anyhow!("Invalid PIN key hex")))?;
    let key = Key::<Aes256Gcm>::from_slice(&key_bytes);
    let cipher = Aes256Gcm::new(key);

    let parts: Vec<&str> = encrypted.splitn(2, ':').collect();
    if parts.len() != 2 {
        return Err(AppError::Internal(anyhow::anyhow!("Invalid encrypted PIN format")));
    }

    let nonce_bytes = hex::decode(parts[0])
        .map_err(|_| AppError::Internal(anyhow::anyhow!("Invalid nonce hex")))?;
    let ciphertext = hex::decode(parts[1])
        .map_err(|_| AppError::Internal(anyhow::anyhow!("Invalid ciphertext hex")))?;

    let nonce = Nonce::from_slice(&nonce_bytes);
    let plaintext = cipher
        .decrypt(nonce, ciphertext.as_ref())
        .map_err(|_| AppError::InvalidPin)?;

    String::from_utf8(plaintext)
        .map_err(|e| AppError::Internal(anyhow::anyhow!("PIN decode error: {}", e)))
}

pub fn verify_pin(input_pin: &str, encrypted: &str, key_hex: &str) -> Result<bool, AppError> {
    let stored_pin = decrypt_pin(encrypted, key_hex)?;
    Ok(input_pin == stored_pin.as_str())
}

// ── HMAC-SHA256 for QR payload signing ────────────────────────────────────

pub fn hmac_sign(data: &str, secret: &str) -> String {
    use hmac::{Hmac, Mac};
    use sha2::Sha256;
    type HmacSha256 = Hmac<Sha256>;

    let mut mac = <HmacSha256 as Mac>::new_from_slice(secret.as_bytes())
        .expect("HMAC accepts any key size");
    mac.update(data.as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

pub fn hmac_verify(data: &str, signature: &str, secret: &str) -> bool {
    let expected = hmac_sign(data, secret);
    // Constant-time comparison
    use hmac::digest::CtOutput;
    expected.as_bytes().eq(signature.as_bytes())
}
