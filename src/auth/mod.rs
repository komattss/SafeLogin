//! Layanan autentikasi dan manajemen akun.
//!
//! Aturan validasi:
//! - Username dinormalisasi ke huruf kecil, panjang 3-30 karakter, diawali
//!   huruf, dan hanya boleh berisi huruf, angka, serta underscore.
//! - Password panjang 8-128 karakter serta mengandung minimal satu huruf dan
//!   satu angka. Password tidak di-trim.

use thiserror::Error;

use crate::crypto::argon2id::{hash_password, verify_password, Argon2Error};
use crate::database::{Database, DbError};
use crate::models::{activity, ActivityLog, User};

const USERNAME_MIN_LEN: usize = 3;
const USERNAME_MAX_LEN: usize = 30;
const PASSWORD_MIN_CHARS: usize = 8;
const PASSWORD_MAX_CHARS: usize = 128;

#[derive(Debug, Error)]
pub enum AuthError {
    #[error("{0}")]
    InvalidUsername(String),
    #[error("{0}")]
    WeakPassword(String),
    #[error("Password dan konfirmasi password tidak sama.")]
    PasswordMismatch,
    #[error("Username sudah digunakan.")]
    UsernameTaken,
    #[error("Username atau password salah.")]
    InvalidCredentials,
    #[error("Password saat ini salah.")]
    InvalidCurrentPassword,
    #[error("Username baru sama dengan username saat ini.")]
    UsernameUnchanged,
    #[error("Password baru tidak boleh sama dengan password saat ini.")]
    SamePassword,
    #[error("Data pengguna tidak ditemukan.")]
    UserNotFound,
    #[error("{0}")]
    Crypto(#[from] Argon2Error),
    #[error("{0}")]
    Database(#[source] DbError),
}

pub struct AuthService {
    db: Database,
}

impl AuthService {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    /// Registrasi akun baru. Password langsung di-hash dengan Argon2id.
    pub fn register(&mut self, username: &str, password: &str) -> Result<User, AuthError> {
        let username = validate_username(username)?;
        validate_password(password)?;

        if self
            .db
            .find_user_by_username(&username)
            .map_err(map_db_error)?
            .is_some()
        {
            return Err(AuthError::UsernameTaken);
        }

        let password_hash = hash_password(password)?;
        self.db
            .create_user_with_activity(&username, &password_hash, activity::REGISTER)
            .map_err(map_db_error)
    }

    /// Login dengan username dan password.
    ///
    /// Username yang tidak ada dan password yang salah menghasilkan error yang
    /// sama (`InvalidCredentials`) agar tidak membedakan keduanya.
    pub fn login(&mut self, username: &str, password: &str) -> Result<User, AuthError> {
        let username = username.trim().to_ascii_lowercase();
        if username.is_empty() || password.is_empty() {
            return Err(AuthError::InvalidCredentials);
        }

        let Some((user, password_hash)) = self
            .db
            .find_credentials_by_username(&username)
            .map_err(map_db_error)?
        else {
            return Err(AuthError::InvalidCredentials);
        };

        if !verify_password(password, &password_hash)? {
            return Err(AuthError::InvalidCredentials);
        }

        self.db
            .log_activity(user.id, activity::LOGIN)
            .map_err(map_db_error)?;
        Ok(user)
    }

    /// Mencatat aktivitas logout.
    pub fn logout(&mut self, user_id: i64) -> Result<(), AuthError> {
        self.db
            .log_activity(user_id, activity::LOGOUT)
            .map_err(map_db_error)
    }

    /// Mengambil profil pengguna berdasarkan id.
    pub fn get_user(&self, user_id: i64) -> Result<User, AuthError> {
        self.db
            .find_user_by_id(user_id)
            .map_err(map_db_error)?
            .ok_or(AuthError::UserNotFound)
    }

    /// Mengubah username setelah memverifikasi password saat ini.
    pub fn change_username(
        &mut self,
        user_id: i64,
        current_password: &str,
        new_username: &str,
    ) -> Result<User, AuthError> {
        let new_username = validate_username(new_username)?;

        let (user, password_hash) = self
            .db
            .find_credentials_by_id(user_id)
            .map_err(map_db_error)?
            .ok_or(AuthError::UserNotFound)?;

        if new_username == user.username {
            return Err(AuthError::UsernameUnchanged);
        }

        if current_password.is_empty() || !verify_password(current_password, &password_hash)? {
            return Err(AuthError::InvalidCurrentPassword);
        }

        self.db
            .update_username_with_activity(user_id, &new_username, activity::CHANGE_USERNAME)
            .map_err(map_db_error)
    }

    /// Mengubah password setelah verifikasi password saat ini dan konfirmasi
    /// password baru.
    pub fn change_password(
        &mut self,
        user_id: i64,
        current_password: &str,
        new_password: &str,
        confirm_password: &str,
    ) -> Result<(), AuthError> {
        if new_password != confirm_password {
            return Err(AuthError::PasswordMismatch);
        }
        validate_password(new_password)?;

        if current_password.is_empty() {
            return Err(AuthError::InvalidCurrentPassword);
        }

        let (_user, password_hash) = self
            .db
            .find_credentials_by_id(user_id)
            .map_err(map_db_error)?
            .ok_or(AuthError::UserNotFound)?;

        if !verify_password(current_password, &password_hash)? {
            return Err(AuthError::InvalidCurrentPassword);
        }
        if new_password == current_password {
            return Err(AuthError::SamePassword);
        }

        let new_password_hash = hash_password(new_password)?;
        self.db
            .update_password_with_activity(user_id, &new_password_hash, activity::CHANGE_PASSWORD)
            .map_err(map_db_error)
    }

    /// Mencatat aktivitas alat kriptografi (hanya label, tanpa data sensitif).
    pub fn record_activity(&self, user_id: i64, activity_name: &str) -> Result<(), AuthError> {
        self.db
            .log_activity(user_id, activity_name)
            .map_err(map_db_error)
    }

    /// Mengambil riwayat aktivitas milik pengguna tertentu saja.
    pub fn get_activity_logs(&self, user_id: i64) -> Result<Vec<ActivityLog>, AuthError> {
        self.db.get_activity_logs(user_id).map_err(map_db_error)
    }
}

/// Memvalidasi dan menormalisasi username (trim + huruf kecil).
pub fn validate_username(input: &str) -> Result<String, AuthError> {
    let normalized = input.trim().to_ascii_lowercase();
    let length = normalized.chars().count();

    if !(USERNAME_MIN_LEN..=USERNAME_MAX_LEN).contains(&length) {
        return Err(AuthError::InvalidUsername(format!(
            "Username harus {USERNAME_MIN_LEN}-{USERNAME_MAX_LEN} karakter."
        )));
    }

    if !normalized
        .chars()
        .next()
        .is_some_and(|character| character.is_ascii_alphabetic())
    {
        return Err(AuthError::InvalidUsername(
            "Username harus diawali dengan huruf.".to_string(),
        ));
    }

    if !normalized.chars().all(|character| {
        character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_'
    }) {
        return Err(AuthError::InvalidUsername(
            "Username hanya boleh berisi huruf, angka, dan underscore (_), tanpa spasi atau simbol lain."
                .to_string(),
        ));
    }

    Ok(normalized)
}

/// Memvalidasi kebijakan password.
pub fn validate_password(password: &str) -> Result<(), AuthError> {
    let length = password.chars().count();
    if !(PASSWORD_MIN_CHARS..=PASSWORD_MAX_CHARS).contains(&length) {
        return Err(AuthError::WeakPassword(format!(
            "Password harus {PASSWORD_MIN_CHARS}-{PASSWORD_MAX_CHARS} karakter."
        )));
    }

    let has_letter = password
        .chars()
        .any(|character| character.is_ascii_alphabetic());
    let has_digit = password.chars().any(|character| character.is_ascii_digit());
    if !has_letter || !has_digit {
        return Err(AuthError::WeakPassword(
            "Password harus mengandung minimal satu huruf dan satu angka.".to_string(),
        ));
    }

    Ok(())
}

fn map_db_error(error: DbError) -> AuthError {
    match error {
        DbError::UsernameTaken => AuthError::UsernameTaken,
        DbError::UserNotFound => AuthError::UserNotFound,
        other @ DbError::Sqlite(_) => AuthError::Database(other),
    }
}
