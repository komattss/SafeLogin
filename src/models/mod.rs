//! Model data dan konstanta label aktivitas.

/// Data pengguna yang aman ditampilkan (tanpa `password_hash`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    pub id: i64,
    pub username: String,
    pub created_at: String,
    pub updated_at: String,
}

/// Satu baris riwayat aktivitas (hanya metadata).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivityLog {
    pub id: i64,
    pub user_id: i64,
    pub activity: String,
    pub created_at: String,
}

/// Label aktivitas yang dicatat ke `activity_logs`.
///
/// Label tidak pernah memuat password, secret key, plaintext, atau output
/// kriptografi.
pub mod activity {
    pub const REGISTER: &str = "Registrasi akun";
    pub const LOGIN: &str = "Login";
    pub const LOGOUT: &str = "Logout";
    pub const CHANGE_USERNAME: &str = "Ubah username";
    pub const CHANGE_PASSWORD: &str = "Ubah password";

    pub const CRYPTO_ARGON2ID_HASH: &str = "Alat kriptografi: Argon2id (hash)";
    pub const CRYPTO_ARGON2ID_VERIFY: &str = "Alat kriptografi: Argon2id (verifikasi)";
    pub const CRYPTO_SHA256_TEXT: &str = "Alat kriptografi: SHA-256 (teks)";
    pub const CRYPTO_SHA256_FILE: &str = "Alat kriptografi: SHA-256 (file)";
    pub const CRYPTO_HMAC_GENERATE: &str = "Alat kriptografi: HMAC-SHA-256 (generate)";
    pub const CRYPTO_HMAC_VERIFY: &str = "Alat kriptografi: HMAC-SHA-256 (verifikasi)";
    pub const CRYPTO_VIGENERE_ENCRYPT: &str = "Alat kriptografi: Vigenere Cipher (enkripsi)";
    pub const CRYPTO_VIGENERE_DECRYPT: &str = "Alat kriptografi: Vigenere Cipher (dekripsi)";
    pub const CRYPTO_VIGENERE_CRYPTANALYSIS: &str =
        "Alat kriptografi: Vigenere Cipher (kriptanalisis)";
}
