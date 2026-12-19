//! Data hashing dengan SHA-256 (output hexadecimal lowercase).

use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

use sha2::{Digest, Sha256};
use thiserror::Error;

use crate::crypto::encode_hex;

const FILE_BUFFER_SIZE: usize = 64 * 1024;

#[derive(Debug, Error)]
pub enum Sha256FileError {
    #[error("File tidak ditemukan atau tidak dapat dibuka.")]
    Open(#[source] std::io::Error),
    #[error("Gagal membaca isi file.")]
    Read(#[source] std::io::Error),
}

/// Menghitung SHA-256 dari byte apa pun dan mengembalikan hex lowercase.
pub fn hash_bytes(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    encode_hex(&hasher.finalize())
}

/// Menghitung SHA-256 dari teks (UTF-8).
pub fn hash_text(text: &str) -> String {
    hash_bytes(text.as_bytes())
}

/// Menghitung SHA-256 dari file dengan pembacaan streaming per 64 KiB.
///
/// Seluruh isi file tidak pernah dimuat sekaligus ke memori.
pub fn hash_file(path: impl AsRef<Path>) -> Result<String, Sha256FileError> {
    let file = File::open(path).map_err(Sha256FileError::Open)?;
    let mut reader = BufReader::new(file);
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; FILE_BUFFER_SIZE];

    loop {
        let bytes_read = reader.read(&mut buffer).map_err(Sha256FileError::Read)?;
        if bytes_read == 0 {
            break;
        }
        hasher.update(&buffer[..bytes_read]);
    }

    Ok(encode_hex(&hasher.finalize()))
}
