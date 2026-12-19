//! Message authentication dengan HMAC-SHA-256.
//!
//! Verifikasi memakai `Mac::verify_slice` dari crate `hmac` yang melakukan
//! perbandingan constant-time.

use hmac::{Hmac, Mac};
use sha2::Sha256;
use thiserror::Error;

use crate::crypto::encode_hex;

type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum HmacError {
    #[error("Pesan tidak boleh kosong.")]
    EmptyMessage,
    #[error("Secret key tidak boleh kosong.")]
    EmptyKey,
    #[error("Nilai HMAC harus berupa 64 karakter hexadecimal (32 byte).")]
    InvalidExpectedFormat,
}

/// Menghasilkan HMAC-SHA-256 dalam format hexadecimal lowercase.
pub fn generate_hmac(message: &str, secret_key: &str) -> Result<String, HmacError> {
    validate_input(message, secret_key)?;
    Ok(encode_hex(&compute_mac(
        message.as_bytes(),
        secret_key.as_bytes(),
    )))
}

/// Memverifikasi HMAC-SHA-256 yang diberikan pengguna secara constant-time.
///
/// `expected_hex` harus 64 karakter hexadecimal (huruf besar/kecil diterima,
/// spasi di awal/akhir diabaikan). Mengembalikan `Ok(false)` jika HMAC tidak
/// cocok dan `Err` jika input tidak valid.
pub fn verify_hmac(message: &str, secret_key: &str, expected_hex: &str) -> Result<bool, HmacError> {
    validate_input(message, secret_key)?;
    let expected = decode_expected_hmac(expected_hex)?;

    let mut mac = HmacSha256::new_from_slice(secret_key.as_bytes())
        .expect("HMAC-SHA-256 menerima secret key dengan panjang berapa pun");
    mac.update(message.as_bytes());

    // Constant-time comparison terhadap 32 byte hasil decode.
    Ok(mac.verify_slice(&expected).is_ok())
}

fn validate_input(message: &str, secret_key: &str) -> Result<(), HmacError> {
    if message.is_empty() {
        return Err(HmacError::EmptyMessage);
    }
    if secret_key.is_empty() {
        return Err(HmacError::EmptyKey);
    }
    Ok(())
}

fn compute_mac(message: &[u8], secret_key: &[u8]) -> [u8; 32] {
    let mut mac = HmacSha256::new_from_slice(secret_key)
        .expect("HMAC-SHA-256 menerima secret key dengan panjang berapa pun");
    mac.update(message);

    let bytes = mac.finalize().into_bytes();
    let mut output = [0u8; 32];
    output.copy_from_slice(&bytes);
    output
}

fn decode_expected_hmac(expected_hex: &str) -> Result<Vec<u8>, HmacError> {
    let trimmed = expected_hex.trim();
    if trimmed.len() != 64 {
        return Err(HmacError::InvalidExpectedFormat);
    }

    let mut decoded = Vec::with_capacity(32);
    for pair in trimmed.as_bytes().as_chunks::<2>().0 {
        let high = hex_nibble(pair[0]).ok_or(HmacError::InvalidExpectedFormat)?;
        let low = hex_nibble(pair[1]).ok_or(HmacError::InvalidExpectedFormat)?;
        decoded.push((high << 4) | low);
    }
    Ok(decoded)
}

fn hex_nibble(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decode_hex(input: &str) -> Vec<u8> {
        input
            .as_bytes()
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| (hex_nibble(pair[0]).unwrap() << 4) | hex_nibble(pair[1]).unwrap())
            .collect()
    }

    #[test]
    fn rfc4231_test_case_3_binary_key_and_data() {
        let key = [0xaa; 20];
        let data = [0xdd; 50];
        let expected = "773ea91e36800e46854db8ebd09181a72959098b3ef8c122d9635514ced565fe";

        assert_eq!(encode_hex(&compute_mac(&data, &key)), expected);
    }

    #[test]
    fn rfc4231_test_case_6_key_larger_than_block_size() {
        let key = [0xaa; 131];
        let data = b"Test Using Larger Than Block-Size Key - Hash Key First";
        let expected =
            decode_hex("60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54");

        assert_eq!(compute_mac(data, &key).as_slice(), expected.as_slice());
    }
}
