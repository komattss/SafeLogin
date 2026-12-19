//! Implementasi empat algoritma kriptografi.
//!
//! Primitive modern (Argon2id, SHA-256, HMAC-SHA-256) memakai crate standar
//! yang sudah teruji. Vigenere Cipher adalah cipher klasik edukasional.

pub mod argon2id;
pub mod hmac;
pub mod sha256;
pub mod vigenere;

/// Mengubah byte menjadi string hexadecimal lowercase.
pub(crate) fn encode_hex(bytes: &[u8]) -> String {
    const HEX_DIGITS: &[u8; 16] = b"0123456789abcdef";

    let mut output = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        output.push(HEX_DIGITS[(byte >> 4) as usize] as char);
        output.push(HEX_DIGITS[(byte & 0x0f) as usize] as char);
    }
    output
}
