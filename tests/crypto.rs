//! Integration test untuk empat algoritma kriptografi (API publik).

use std::fs;

use safelogin_kampus::crypto::argon2id::{self, Argon2Error};
use safelogin_kampus::crypto::hmac::{self, HmacError};
use safelogin_kampus::crypto::sha256::{self, Sha256FileError};
use safelogin_kampus::crypto::vigenere::{self, CryptanalysisResult, Language, VigenereError};

// ---------------------------------------------------------------------------
// Argon2id
// ---------------------------------------------------------------------------

#[test]
fn argon2id_hash_is_encoded_and_verifies() {
    let hash = argon2id::hash_password("Rahasia123").unwrap();

    assert!(hash.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"));
    assert!(!hash.contains("Rahasia123"));
    assert!(argon2id::verify_password("Rahasia123", &hash).unwrap());
    assert!(!argon2id::verify_password("Rahasia124", &hash).unwrap());
}

#[test]
fn argon2id_uses_unique_random_salt_for_each_hash() {
    let first = argon2id::hash_password("PasswordSama1").unwrap();
    let second = argon2id::hash_password("PasswordSama1").unwrap();

    assert_ne!(first, second);
    assert!(argon2id::verify_password("PasswordSama1", &first).unwrap());
    assert!(argon2id::verify_password("PasswordSama1", &second).unwrap());
}

#[test]
fn argon2id_rejects_empty_and_invalid_input() {
    assert!(matches!(
        argon2id::hash_password(""),
        Err(Argon2Error::EmptyPassword)
    ));

    let hash = argon2id::hash_password("Rahasia123").unwrap();

    assert!(matches!(
        argon2id::verify_password("", &hash),
        Err(Argon2Error::EmptyPassword)
    ));
    assert!(matches!(
        argon2id::verify_password("Rahasia123", ""),
        Err(Argon2Error::InvalidHash)
    ));
    assert!(matches!(
        argon2id::verify_password("Rahasia123", "bukan-encoded-hash"),
        Err(Argon2Error::InvalidHash)
    ));
    assert!(matches!(
        argon2id::verify_password("Rahasia123", &hash[..hash.len() - 1]),
        Err(Argon2Error::InvalidHash)
    ));
}

// ---------------------------------------------------------------------------
// SHA-256
// ---------------------------------------------------------------------------

#[test]
fn sha256_matches_standard_vectors() {
    assert_eq!(
        sha256::hash_text("abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        sha256::hash_text(""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256::hash_text("abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
    assert_eq!(
        sha256::hash_text("The quick brown fox jumps over the lazy dog"),
        "d7a8fbb307d7809469ca9abcb0082e4f8d5651e46d3cdb762d02d0bf37c9e592"
    );
}

#[test]
fn sha256_hashes_utf8_and_arbitrary_bytes() {
    assert_eq!(
        sha256::hash_text("Halo, dunia!"),
        sha256::hash_bytes("Halo, dunia!".as_bytes())
    );
    let digest = sha256::hash_bytes(&[0x00, 0xff, 0x10, 0x80]);
    assert_eq!(digest.len(), 64);
    assert!(digest
        .chars()
        .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()));
}

#[test]
fn sha256_file_hashes_streaming_large_file() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("data_200kb.bin");
    let data: Vec<u8> = (0..200_000).map(|index| (index % 251) as u8).collect();
    fs::write(&path, &data).unwrap();

    let file_hash = sha256::hash_file(&path).unwrap();
    assert_eq!(file_hash, sha256::hash_bytes(&data));
    assert_eq!(file_hash.len(), 64);
}

#[test]
fn sha256_file_handles_empty_file_and_missing_file() {
    let directory = tempfile::tempdir().unwrap();
    let empty_path = directory.path().join("kosong.txt");
    fs::write(&empty_path, b"").unwrap();

    assert_eq!(
        sha256::hash_file(&empty_path).unwrap(),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );

    let missing_path = directory.path().join("tidak_ada.bin");
    assert!(matches!(
        sha256::hash_file(&missing_path),
        Err(Sha256FileError::Open(_))
    ));
}

// ---------------------------------------------------------------------------
// HMAC-SHA-256
// ---------------------------------------------------------------------------

#[test]
fn hmac_matches_rfc4231_test_case_1() {
    // RFC 4231, Test Case 1:
    // Key = 0x0b repeated 20 times, Data = "Hi There".
    let key = "\x0b".repeat(20);
    let expected = "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7";

    assert_eq!(hmac::generate_hmac("Hi There", &key).unwrap(), expected);
    assert!(hmac::verify_hmac("Hi There", &key, expected).unwrap());
}

#[test]
fn hmac_matches_rfc4231_test_case_2() {
    // RFC 4231, Test Case 2:
    // Key = "Jefe", Data = "what do ya want for nothing?".
    let expected = "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843";

    assert_eq!(
        hmac::generate_hmac("what do ya want for nothing?", "Jefe").unwrap(),
        expected
    );
    assert!(hmac::verify_hmac("what do ya want for nothing?", "Jefe", expected).unwrap());
}

#[test]
fn hmac_verification_is_case_insensitive_and_detects_tampering() {
    let generated = hmac::generate_hmac("Pesan rahasia", "kunci-rahasia").unwrap();
    let upper_with_spaces = format!("  {}  ", generated.to_ascii_uppercase());

    assert!(hmac::verify_hmac("Pesan rahasia", "kunci-rahasia", &upper_with_spaces).unwrap());
    assert!(!hmac::verify_hmac("Pesan diubah", "kunci-rahasia", &generated).unwrap());
    assert!(!hmac::verify_hmac("Pesan rahasia", "kunci-salah", &generated).unwrap());

    let mut tampered = generated.clone();
    let last = if generated.ends_with('0') { '1' } else { '0' };
    tampered.replace_range(63..64, &last.to_string());
    assert!(!hmac::verify_hmac("Pesan rahasia", "kunci-rahasia", &tampered).unwrap());
}

#[test]
fn hmac_rejects_empty_input_and_invalid_expected_format() {
    let valid = "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7";

    assert_eq!(
        hmac::generate_hmac("", "kunci").unwrap_err(),
        HmacError::EmptyMessage
    );
    assert_eq!(
        hmac::generate_hmac("pesan", "").unwrap_err(),
        HmacError::EmptyKey
    );
    assert_eq!(
        hmac::verify_hmac("", "kunci", valid).unwrap_err(),
        HmacError::EmptyMessage
    );
    assert_eq!(
        hmac::verify_hmac("pesan", "", valid).unwrap_err(),
        HmacError::EmptyKey
    );
    assert_eq!(
        hmac::verify_hmac("pesan", "kunci", "abc").unwrap_err(),
        HmacError::InvalidExpectedFormat
    );
    assert_eq!(
        hmac::verify_hmac("pesan", "kunci", &"z".repeat(64)).unwrap_err(),
        HmacError::InvalidExpectedFormat
    );
}

// ---------------------------------------------------------------------------
// Vigenere Cipher
// ---------------------------------------------------------------------------

#[test]
fn vigenere_matches_standard_vector() {
    // Contoh klasik: ATTACKATDAWN dengan kunci LEMON.
    assert_eq!(
        vigenere::encrypt("ATTACKATDAWN", "LEMON").unwrap(),
        "LXFOPVEFRNHR"
    );
    assert_eq!(
        vigenere::decrypt("LXFOPVEFRNHR", "LEMON").unwrap(),
        "ATTACKATDAWN"
    );
}

#[test]
fn vigenere_preserves_case_and_non_alphabetic_characters() {
    assert_eq!(
        vigenere::encrypt("Attack at dawn!", "LEMON").unwrap(),
        "Lxfopv ef rnhr!"
    );
    assert_eq!(
        vigenere::decrypt("Lxfopv ef rnhr!", "LEMON").unwrap(),
        "Attack at dawn!"
    );
    assert_eq!(
        vigenere::encrypt("1234 - 5678!?", "LEMON").unwrap(),
        "1234 - 5678!?"
    );
}

#[test]
fn vigenere_key_is_case_insensitive_but_must_contain_letters_only() {
    assert_eq!(
        vigenere::encrypt("Attack at dawn!", "lemon").unwrap(),
        vigenere::encrypt("Attack at dawn!", "LEMON").unwrap()
    );

    assert_eq!(
        vigenere::encrypt("Halo", "").unwrap_err(),
        VigenereError::EmptyKey
    );
    for invalid_key in ["   ", "LE MON", "KUNCI1", "kunci!", "kunci-2026"] {
        assert_eq!(
            vigenere::encrypt("Halo", invalid_key).unwrap_err(),
            VigenereError::InvalidKey,
            "kunci '{invalid_key}' seharusnya ditolak"
        );
    }
}

#[test]
fn vigenere_rejects_empty_text() {
    assert_eq!(
        vigenere::encrypt("", "LEMON").unwrap_err(),
        VigenereError::EmptyText
    );
    assert_eq!(
        vigenere::decrypt("", "LEMON").unwrap_err(),
        VigenereError::EmptyText
    );
}

#[test]
fn vigenere_roundtrip_with_digits_punctuation_and_unicode() {
    let plaintext = "Serang pukul 07:30, koordinat A-12! Kopi café enak?";
    let key = "KunciRahasia";

    let ciphertext = vigenere::encrypt(plaintext, key).unwrap();
    assert_ne!(ciphertext, plaintext);
    assert!(ciphertext.contains("07:30"));
    assert!(ciphertext.contains("A-12!"));
    assert_eq!(
        ciphertext
            .chars()
            .filter(|character| *character == 'é')
            .count(),
        1
    );
    assert_eq!(vigenere::decrypt(&ciphertext, key).unwrap(), plaintext);
}

#[test]
fn vigenere_wraps_key_for_long_text_and_known_mixed_vector() {
    let text = "The quick brown fox jumps over the lazy dog 12345.";
    let key = "ABC";
    let encrypted = vigenere::encrypt(text, key).unwrap();

    assert_eq!(vigenere::decrypt(&encrypted, key).unwrap(), text);
    assert_eq!(vigenere::encrypt("abc", "ABC").unwrap(), "ace");
}

#[test]
fn vigenere_cryptanalysis_recovers_english_key_and_plaintext() {
    let plaintext = "The quick brown fox jumps over the lazy dog while the curious cat watches from the window and wonders why the dog is always in such a hurry every single morning before breakfast. Cryptography is the practice and study of techniques for secure communication in the presence of adversarial behavior, and classical ciphers such as the Vigenere cipher are excellent subjects for understanding how frequency analysis can break weak encryption schemes.";
    let key = "KRIPTOGRAFI";
    let ciphertext = vigenere::encrypt(plaintext, key).unwrap();

    let result: CryptanalysisResult = vigenere::cryptanalyze(&ciphertext).unwrap();

    assert_eq!(result.key, key);
    assert_eq!(result.key_length, key.len());
    assert_eq!(result.language, Language::Inggris);
    assert_eq!(result.plaintext, plaintext);
    assert_eq!(
        result.letter_count,
        plaintext
            .chars()
            .filter(|character| character.is_ascii_alphabetic())
            .count()
    );
}

#[test]
fn vigenere_cryptanalysis_recovers_indonesian_key_and_preserves_formatting() {
    let plaintext = "Pada pagi hari yang cerah, mahasiswa berkumpul di ruang kelas untuk membahas tugas akhir tentang keamanan informasi dan penerapan algoritma kriptografi modern maupun klasik di lingkungan kampus. Kriptografi klasik merupakan ilmu yang mempelajari cara menyandikan pesan agar hanya pihak yang berhak dapat membaca isi pesan tersebut, dan Vigenere cipher adalah salah satu contoh cipher klasik yang menggunakan kunci berulang untuk menggeser setiap huruf pada teks.";
    let key = "RAHASIA";
    let ciphertext = vigenere::encrypt(plaintext, key).unwrap();

    let result = vigenere::cryptanalyze(&ciphertext).unwrap();

    assert_eq!(result.key, key);
    assert_eq!(result.key_length, key.len());
    assert_eq!(result.language, Language::Indonesia);
    assert_eq!(result.plaintext, plaintext);
    assert!(result.plaintext.contains(", "));
    assert!(result.plaintext.ends_with('.'));
}

#[test]
fn vigenere_cryptanalysis_accepts_lowercase_ciphertext_and_short_key() {
    let plaintext = "Pada pagi hari yang cerah, mahasiswa berkumpul di ruang kelas untuk membahas tugas akhir tentang keamanan informasi dan penerapan algoritma kriptografi modern maupun klasik di lingkungan kampus. Kriptografi klasik merupakan ilmu yang mempelajari cara menyandikan pesan agar hanya pihak yang berhak dapat membaca isi pesan tersebut, dan Vigenere cipher adalah salah satu contoh cipher klasik yang menggunakan kunci berulang untuk menggeser setiap huruf pada teks.";
    let key = "KUNCI";
    let ciphertext = vigenere::encrypt(plaintext, key)
        .unwrap()
        .to_ascii_lowercase();

    let result = vigenere::cryptanalyze(&ciphertext).unwrap();

    assert_eq!(result.key, key);
    assert_eq!(result.key_length, key.len());
    // Ciphertext huruf kecil menghasilkan plaintext huruf kecil; kunci tetap A-Z.
    assert_eq!(result.plaintext, plaintext.to_ascii_lowercase());
}

#[test]
fn vigenere_cryptanalysis_rejects_empty_and_short_text() {
    assert_eq!(
        vigenere::cryptanalyze("").unwrap_err(),
        VigenereError::EmptyText
    );
    assert_eq!(
        vigenere::cryptanalyze("halo dunia!").unwrap_err(),
        VigenereError::TooShortForAnalysis(9)
    );

    let short = "A".repeat(vigenere::MIN_CRYPTANALYSIS_LETTERS - 1);
    assert_eq!(
        vigenere::cryptanalyze(&short).unwrap_err(),
        VigenereError::TooShortForAnalysis(vigenere::MIN_CRYPTANALYSIS_LETTERS - 1)
    );

    let long_enough = "A".repeat(vigenere::MIN_CRYPTANALYSIS_LETTERS);
    assert!(vigenere::cryptanalyze(&long_enough).is_ok());
}
