//! Lapisan penyimpanan SQLite.
//!
//! Semua query memakai parameter terikat (`?1`, `?2`, ...) untuk mencegah SQL
//! injection. Operasi yang mengubah data akun beserta riwayat aktivitas
//! dijalankan dalam satu transaksi.

use std::path::Path;

use rusqlite::{params, Connection, ErrorCode, OptionalExtension, Row};
use thiserror::Error;

use crate::models::{ActivityLog, User};

const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS users (
    id            INTEGER PRIMARY KEY AUTOINCREMENT,
    username      TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    created_at    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%d %H:%M:%f', 'now')),
    updated_at    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%d %H:%M:%f', 'now'))
);

CREATE TABLE IF NOT EXISTS activity_logs (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id    INTEGER NOT NULL,
    activity   TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%d %H:%M:%f', 'now')),
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_activity_logs_user_id
    ON activity_logs(user_id, id DESC);
"#;

#[derive(Debug, Error)]
pub enum DbError {
    #[error("Username sudah digunakan.")]
    UsernameTaken,
    #[error("Data pengguna tidak ditemukan.")]
    UserNotFound,
    #[error("Gagal mengakses database.")]
    Sqlite(#[from] rusqlite::Error),
}

pub struct Database {
    connection: Connection,
}

impl Database {
    /// Membuka (atau membuat) file SQLite dan menyiapkan skema.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, DbError> {
        let connection = Connection::open(path)?;
        Self::from_connection(connection)
    }

    /// Membuat database SQLite sementara di memori (untuk pengujian).
    pub fn open_in_memory() -> Result<Self, DbError> {
        let connection = Connection::open_in_memory()?;
        Self::from_connection(connection)
    }

    fn from_connection(connection: Connection) -> Result<Self, DbError> {
        connection.execute_batch("PRAGMA foreign_keys = ON;")?;
        connection.execute_batch(SCHEMA)?;
        Ok(Self { connection })
    }

    /// Membuat pengguna dan mencatat aktivitas registrasi secara atomik.
    pub fn create_user_with_activity(
        &mut self,
        username: &str,
        password_hash: &str,
        activity: &str,
    ) -> Result<User, DbError> {
        let transaction = self.connection.transaction()?;

        let insert_result = transaction.execute(
            "INSERT INTO users (username, password_hash) VALUES (?1, ?2)",
            params![username, password_hash],
        );
        if let Err(error) = insert_result {
            return Err(map_username_error(error));
        }

        let user_id = transaction.last_insert_rowid();
        transaction.execute(
            "INSERT INTO activity_logs (user_id, activity) VALUES (?1, ?2)",
            params![user_id, activity],
        )?;

        let user = find_user_by_id_in(&transaction, user_id)?.ok_or(DbError::UserNotFound)?;
        transaction.commit()?;
        Ok(user)
    }

    pub fn find_user_by_username(&self, username: &str) -> Result<Option<User>, DbError> {
        self.connection
            .query_row(
                "SELECT id, username, created_at, updated_at FROM users WHERE username = ?1",
                params![username],
                row_to_user,
            )
            .optional()
            .map_err(DbError::from)
    }

    pub fn find_user_by_id(&self, id: i64) -> Result<Option<User>, DbError> {
        find_user_by_id_in(&self.connection, id).map_err(DbError::from)
    }

    /// Mengambil data pengguna beserta encoded password hash-nya.
    ///
    /// Hanya dipakai lapisan autentikasi; hash tidak pernah ditampilkan ke UI.
    pub fn find_credentials_by_username(
        &self,
        username: &str,
    ) -> Result<Option<(User, String)>, DbError> {
        self.connection
            .query_row(
                "SELECT id, username, created_at, updated_at, password_hash
                 FROM users WHERE username = ?1",
                params![username],
                row_to_user_and_hash,
            )
            .optional()
            .map_err(DbError::from)
    }

    /// Mengambil data pengguna beserta encoded password hash-nya berdasarkan id.
    pub fn find_credentials_by_id(&self, id: i64) -> Result<Option<(User, String)>, DbError> {
        self.connection
            .query_row(
                "SELECT id, username, created_at, updated_at, password_hash
                 FROM users WHERE id = ?1",
                params![id],
                row_to_user_and_hash,
            )
            .optional()
            .map_err(DbError::from)
    }

    /// Mengubah username dan mencatat aktivitas secara atomik.
    pub fn update_username_with_activity(
        &mut self,
        user_id: i64,
        new_username: &str,
        activity: &str,
    ) -> Result<User, DbError> {
        let transaction = self.connection.transaction()?;

        let update_result = transaction.execute(
            "UPDATE users
             SET username = ?1, updated_at = strftime('%Y-%m-%d %H:%M:%f', 'now')
             WHERE id = ?2",
            params![new_username, user_id],
        );
        let changed_rows = match update_result {
            Ok(count) => count,
            Err(error) => return Err(map_username_error(error)),
        };
        if changed_rows == 0 {
            return Err(DbError::UserNotFound);
        }

        transaction.execute(
            "INSERT INTO activity_logs (user_id, activity) VALUES (?1, ?2)",
            params![user_id, activity],
        )?;

        let user = find_user_by_id_in(&transaction, user_id)?.ok_or(DbError::UserNotFound)?;
        transaction.commit()?;
        Ok(user)
    }

    /// Mengganti password hash dan mencatat aktivitas secara atomik.
    pub fn update_password_with_activity(
        &mut self,
        user_id: i64,
        new_password_hash: &str,
        activity: &str,
    ) -> Result<(), DbError> {
        let transaction = self.connection.transaction()?;

        let changed_rows = transaction.execute(
            "UPDATE users
             SET password_hash = ?1, updated_at = strftime('%Y-%m-%d %H:%M:%f', 'now')
             WHERE id = ?2",
            params![new_password_hash, user_id],
        )?;
        if changed_rows == 0 {
            return Err(DbError::UserNotFound);
        }

        transaction.execute(
            "INSERT INTO activity_logs (user_id, activity) VALUES (?1, ?2)",
            params![user_id, activity],
        )?;

        transaction.commit()?;
        Ok(())
    }

    /// Mencatat satu aktivitas (hanya metadata: jenis aktivitas dan waktu).
    pub fn log_activity(&self, user_id: i64, activity: &str) -> Result<(), DbError> {
        self.connection.execute(
            "INSERT INTO activity_logs (user_id, activity) VALUES (?1, ?2)",
            params![user_id, activity],
        )?;
        Ok(())
    }

    /// Mengambil riwayat aktivitas milik satu pengguna, terbaru lebih dulu.
    pub fn get_activity_logs(&self, user_id: i64) -> Result<Vec<ActivityLog>, DbError> {
        let mut statement = self.connection.prepare(
            "SELECT id, user_id, activity, created_at
             FROM activity_logs
             WHERE user_id = ?1
             ORDER BY id DESC",
        )?;

        let rows = statement.query_map(params![user_id], |row| {
            Ok(ActivityLog {
                id: row.get(0)?,
                user_id: row.get(1)?,
                activity: row.get(2)?,
                created_at: row.get(3)?,
            })
        })?;

        let mut logs = Vec::new();
        for row in rows {
            logs.push(row?);
        }
        Ok(logs)
    }
}

fn find_user_by_id_in(connection: &Connection, id: i64) -> rusqlite::Result<Option<User>> {
    connection
        .query_row(
            "SELECT id, username, created_at, updated_at FROM users WHERE id = ?1",
            params![id],
            row_to_user,
        )
        .optional()
}

fn row_to_user(row: &Row<'_>) -> rusqlite::Result<User> {
    Ok(User {
        id: row.get(0)?,
        username: row.get(1)?,
        created_at: row.get(2)?,
        updated_at: row.get(3)?,
    })
}

fn row_to_user_and_hash(row: &Row<'_>) -> rusqlite::Result<(User, String)> {
    Ok((row_to_user(row)?, row.get(4)?))
}

/// Mengubah pelanggaran UNIQUE pada username menjadi `UsernameTaken`.
fn map_username_error(error: rusqlite::Error) -> DbError {
    if is_unique_violation(&error) {
        DbError::UsernameTaken
    } else {
        DbError::Sqlite(error)
    }
}

fn is_unique_violation(error: &rusqlite::Error) -> bool {
    matches!(
        error,
        rusqlite::Error::SqliteFailure(code, _)
            if code.code == ErrorCode::ConstraintViolation
                && code.extended_code == rusqlite::ffi::SQLITE_CONSTRAINT_UNIQUE
    )
}
