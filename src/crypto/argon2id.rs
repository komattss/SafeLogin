//! Password hashing dan verifikasi dengan Argon2id.
//!
//! Parameter memakai default crate `argon2` 0.5 (Argon2id v1.3,
//! m=19456 KiB, t=2, p=1, output 32 byte) dan salt acak 16 byte dari `OsRng`.

use argon2::password_hash::{rand_core::OsRng, Error as PasswordHashError};
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use thiserror::Error;

const ARGON2ID_IDENT: &str = "argon2id";

#[derive(Debug, Error)]
pub enum Argon2Error {
    #[error("Password tidak boleh kosong.")]
    EmptyPassword,
    #[error("Format hash Argon2id tidak valid.")]
    InvalidHash,
    #[error("Gagal membuat hash Argon2id.")]
    Hashing(PasswordHashError),
}

/// Membuat encoded hash Argon2id dengan salt acak unik.
pub fn hash_password(password: &str) -> Result<String, Argon2Error> {
    if password.is_empty() {
        return Err(Argon2Error::EmptyPassword);
    }

    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(Argon2Error::Hashing)
}

/// Memverifikasi password terhadap encoded hash Argon2id.
///
/// Mengembalikan `Ok(false)` jika password tidak cocok dan `Err` jika input
/// kosong atau format hash tidak valid.
pub fn verify_password(password: &str, encoded_hash: &str) -> Result<bool, Argon2Error> {
    if password.is_empty() {
        return Err(Argon2Error::EmptyPassword);
    }

    let encoded_hash = encoded_hash.trim();
    if encoded_hash.is_empty() {
        return Err(Argon2Error::InvalidHash);
    }

    let parsed_hash = PasswordHash::new(encoded_hash).map_err(|_| Argon2Error::InvalidHash)?;

    // Aplikasi hanya menerima hash Argon2id dengan digest 32 byte, bukan
    // varian Argon2 lain atau hash yang terpotong.
    let has_expected_digest_length = parsed_hash
        .hash
        .as_ref()
        .is_some_and(|hash| hash.len() == 32);
    if parsed_hash.algorithm.as_str() != ARGON2ID_IDENT || !has_expected_digest_length {
        return Err(Argon2Error::InvalidHash);
    }

    match Argon2::default().verify_password(password.as_bytes(), &parsed_hash) {
        Ok(()) => Ok(true),
        Err(PasswordHashError::Password) => Ok(false),
        Err(_) => Err(Argon2Error::InvalidHash),
    }
}
