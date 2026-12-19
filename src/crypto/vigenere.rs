//! Vigenere Cipher klasik dengan alfabet A-Z dan kriptanalisis otomatis.
//!
//! Huruf A-Z/a-z digeser sesuai kunci; huruf besar/kecil dipertahankan.
//! Spasi, angka, tanda baca, dan karakter non-alfabet lain tidak diubah dan
//! tidak memajukan posisi kunci. Cipher ini hanya untuk edukasi.
//!
//! Kriptanalisis memakai kombinasi Kasiski examination dan Index of Coincidence
//! untuk menyaring kandidat panjang kunci, lalu frequency analysis (chi-square)
//! untuk memulihkan pergeseran tiap kolom dan memilih model bahasa Indonesia
//! atau Inggris. Skor chi-square diberi penalti panjang kunci (BIC) agar
//! panjang kunci berlebih tidak dipilih hanya karena overfitting.

use std::collections::HashMap;

use thiserror::Error;

/// Jumlah minimum huruf alfabet agar kriptanalisis otomatis dapat dijalankan.
pub const MIN_CRYPTANALYSIS_LETTERS: usize = 50;

/// Batas praktis panjang kunci yang dicoba oleh kriptanalisis otomatis.
const MAX_KEY_LENGTH: usize = 20;

const ENGLISH_FREQUENCIES: [f64; 26] = [
    8.167, 1.492, 2.782, 4.253, 12.702, 2.228, 2.015, 6.094, 6.966, 0.153, 0.772, 4.025, 2.406,
    6.749, 7.507, 1.929, 0.095, 5.987, 6.327, 9.056, 2.758, 0.978, 2.360, 0.150, 1.974, 0.074,
];

const INDONESIAN_FREQUENCIES: [f64; 26] = [
    19.9, 2.4, 1.8, 4.3, 7.4, 0.5, 2.9, 2.6, 7.2, 1.2, 4.2, 3.7, 2.7, 7.7, 2.4, 2.6, 0.1, 5.4, 5.3,
    7.2, 6.2, 0.3, 1.1, 0.1, 2.4, 0.3,
];

#[derive(Debug, Error, PartialEq, Eq)]
pub enum VigenereError {
    #[error("Teks tidak boleh kosong.")]
    EmptyText,
    #[error("Kunci tidak boleh kosong.")]
    EmptyKey,
    #[error("Kunci hanya boleh berisi huruf A-Z atau a-z (tanpa spasi, angka, atau simbol).")]
    InvalidKey,
    #[error(
        "Ciphertext terlalu pendek untuk kriptanalisis otomatis: {0} huruf (minimal \
         {MIN_CRYPTANALYSIS_LETTERS} huruf; disarankan 200 huruf atau lebih)."
    )]
    TooShortForAnalysis(usize),
}

/// Model bahasa yang dipakai untuk memilih hasil kriptanalisis terbaik.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Indonesia,
    Inggris,
}

impl Language {
    pub fn label(self) -> &'static str {
        match self {
            Language::Indonesia => "Indonesia",
            Language::Inggris => "Inggris",
        }
    }
}

/// Hasil kriptanalisis Vigenere Cipher.
#[derive(Debug, Clone, PartialEq)]
pub struct CryptanalysisResult {
    pub letter_count: usize,
    pub key_length: usize,
    pub key: String,
    pub plaintext: String,
    pub language: Language,
}

/// Mengenkripsi teks dengan Vigenere Cipher.
pub fn encrypt(plaintext: &str, key: &str) -> Result<String, VigenereError> {
    transform(plaintext, key, Direction::Encrypt)
}

/// Mendekripsi teks dengan Vigenere Cipher.
pub fn decrypt(ciphertext: &str, key: &str) -> Result<String, VigenereError> {
    transform(ciphertext, key, Direction::Decrypt)
}

/// Memulihkan kunci dan plaintext dari ciphertext Vigenere secara otomatis.
///
/// Hanya huruf A-Z/a-z yang dianalisis. Kapitalisasi dan karakter non-alfabet
/// pada plaintext hasil dekripsi dipertahankan. Diperlukan minimal
/// [`MIN_CRYPTANALYSIS_LETTERS`] huruf alfabet; hasil paling andal untuk teks
/// yang panjang (disarankan 200 huruf atau lebih).
pub fn cryptanalyze(ciphertext: &str) -> Result<CryptanalysisResult, VigenereError> {
    if ciphertext.is_empty() {
        return Err(VigenereError::EmptyText);
    }

    let letters: Vec<u8> = ciphertext
        .bytes()
        .filter(u8::is_ascii_alphabetic)
        .map(|byte| byte.to_ascii_uppercase() - b'A')
        .collect();
    let letter_count = letters.len();

    if letter_count < MIN_CRYPTANALYSIS_LETTERS {
        return Err(VigenereError::TooShortForAnalysis(letter_count));
    }

    let max_key_length = MAX_KEY_LENGTH.min(letter_count / 4).max(1);
    let models = [
        (Language::Indonesia, normalize(&INDONESIAN_FREQUENCIES)),
        (Language::Inggris, normalize(&ENGLISH_FREQUENCIES)),
    ];
    let length_penalty = (letter_count as f64).ln();
    let candidate_lengths = candidate_key_lengths(&letters, max_key_length);

    let mut best: Option<Candidate> = None;

    for (language, model) in &models {
        for &key_length in &candidate_lengths {
            let raw_key = recover_key(&letters, key_length, model);
            let key = minimal_period(&raw_key);
            let recovered_length = key.len();
            let plaintext_letters = decrypt_letters(&letters, key);
            let fit = chi_square(&plaintext_letters, model);
            let score = fit + (recovered_length.saturating_sub(1) as f64) * length_penalty;

            let candidate = Candidate {
                score,
                key_length: recovered_length,
                key: key.to_string(),
                language: *language,
            };

            let is_better = match &best {
                None => true,
                Some(current) => {
                    score < current.score - 1e-9
                        || ((score - current.score).abs() <= 1e-9
                            && recovered_length < current.key_length)
                }
            };

            if is_better {
                best = Some(candidate);
            }
        }
    }

    let best = best.expect("minimal satu kandidat kunci selalu dievaluasi");
    let plaintext = decrypt(ciphertext, &best.key)?;

    Ok(CryptanalysisResult {
        letter_count,
        key_length: best.key_length,
        key: best.key,
        plaintext,
        language: best.language,
    })
}

#[derive(Clone, Copy)]
enum Direction {
    Encrypt,
    Decrypt,
}

struct Candidate {
    score: f64,
    key_length: usize,
    key: String,
    language: Language,
}

fn transform(text: &str, key: &str, direction: Direction) -> Result<String, VigenereError> {
    if text.is_empty() {
        return Err(VigenereError::EmptyText);
    }

    let shifts = key_shifts(key)?;
    let mut output = String::with_capacity(text.len());
    let mut key_index = 0usize;

    for character in text.chars() {
        if character.is_ascii_alphabetic() {
            let shift = shifts[key_index % shifts.len()];
            let base = if character.is_ascii_uppercase() {
                b'A'
            } else {
                b'a'
            };
            let value = character as u8 - base;
            let transformed = match direction {
                Direction::Encrypt => (value + shift) % 26,
                Direction::Decrypt => (value + 26 - shift) % 26,
            };

            output.push((base + transformed) as char);
            key_index += 1;
        } else {
            output.push(character);
        }
    }

    Ok(output)
}

fn key_shifts(key: &str) -> Result<Vec<u8>, VigenereError> {
    if key.is_empty() {
        return Err(VigenereError::EmptyKey);
    }

    let mut shifts = Vec::with_capacity(key.len());
    for character in key.chars() {
        if !character.is_ascii_alphabetic() {
            return Err(VigenereError::InvalidKey);
        }
        shifts.push(character.to_ascii_uppercase() as u8 - b'A');
    }
    Ok(shifts)
}

fn normalize(frequencies: &[f64; 26]) -> [f64; 26] {
    let total: f64 = frequencies.iter().sum();
    let mut normalized = [0.0; 26];
    for (target, &value) in normalized.iter_mut().zip(frequencies.iter()) {
        *target = value / total;
    }
    normalized
}

/// Menyaring kandidat panjang kunci dari Kasiski examination (jarak kemunculan
/// trigram berulang yang habis dibagi panjang kunci) dan Index of Coincidence
/// (kolom dengan panjang kunci benar memiliki IoC mendekati bahasa aslinya).
fn candidate_key_lengths(letters: &[u8], max_key_length: usize) -> Vec<usize> {
    let ioc_scores: Vec<f64> = (1..=max_key_length)
        .map(|key_length| average_column_ioc(letters, key_length))
        .collect();
    let kasiski_scores = kasiski_scores(letters, max_key_length);

    let mut ranked: Vec<(usize, f64)> = ioc_scores
        .iter()
        .enumerate()
        .map(|(index, &score)| (index + 1, score))
        .collect();
    ranked.sort_by(|left, right| {
        right
            .1
            .total_cmp(&left.1)
            .then_with(|| left.0.cmp(&right.0))
    });

    let mut candidates = vec![1usize];
    candidates.extend(ranked.into_iter().take(6).map(|(length, _)| length));
    candidates.extend(
        kasiski_scores
            .iter()
            .enumerate()
            .filter_map(|(index, &score)| (score > 0 && index > 0).then_some(index + 1)),
    );

    candidates.sort_unstable();
    candidates.dedup();
    candidates
}

/// Rata-rata Index of Coincidence tiap kolom bila teks dipecah per `key_length`.
fn average_column_ioc(letters: &[u8], key_length: usize) -> f64 {
    let mut total = 0.0;
    let mut columns = 0usize;

    for column in 0..key_length {
        let mut counts = [0usize; 26];
        let mut length = 0usize;
        for &letter in letters.iter().skip(column).step_by(key_length) {
            counts[letter as usize] += 1;
            length += 1;
        }
        if length >= 2 {
            let pairs: usize = counts
                .iter()
                .map(|&count| count * count.saturating_sub(1))
                .sum();
            total += pairs as f64 / (length * (length - 1)) as f64;
            columns += 1;
        }
    }

    if columns == 0 {
        0.0
    } else {
        total / columns as f64
    }
}

/// Skor Kasiski: jumlah jarak antar kemunculan trigram berulang yang habis
/// dibagi oleh tiap panjang kunci kandidat.
fn kasiski_scores(letters: &[u8], max_key_length: usize) -> Vec<usize> {
    let mut occurrences: HashMap<(u8, u8, u8), Vec<usize>> = HashMap::new();
    for (index, window) in letters.windows(3).enumerate() {
        let trigram = (window[0], window[1], window[2]);
        occurrences.entry(trigram).or_default().push(index);
    }

    let mut scores = vec![0usize; max_key_length];
    for positions in occurrences.values() {
        for pair in positions.windows(2) {
            let distance = pair[1] - pair[0];
            for (offset, score) in scores.iter_mut().enumerate().skip(1) {
                let length = offset + 1;
                if distance.is_multiple_of(length) {
                    *score += 1;
                }
            }
        }
    }

    scores
}

fn recover_key(letters: &[u8], key_length: usize, model: &[f64; 26]) -> String {
    let mut key = String::with_capacity(key_length);

    for column in 0..key_length {
        let mut counts = [0usize; 26];
        let mut column_len = 0usize;

        for &letter in letters.iter().skip(column).step_by(key_length) {
            counts[letter as usize] += 1;
            column_len += 1;
        }

        let mut best_shift = 0u8;
        let mut best_chi = f64::INFINITY;

        for shift in 0..26u8 {
            let mut chi = 0.0;
            for plain in 0..26usize {
                let observed = counts[(plain + shift as usize) % 26] as f64;
                let expected = model[plain] * column_len as f64;
                let difference = observed - expected;
                chi += difference * difference / expected;
            }

            if chi < best_chi {
                best_chi = chi;
                best_shift = shift;
            }
        }

        key.push((b'A' + best_shift) as char);
    }

    key
}

fn minimal_period(key: &str) -> &str {
    let bytes = key.as_bytes();
    for period in 1..=bytes.len() {
        if bytes.len().is_multiple_of(period)
            && bytes
                .iter()
                .enumerate()
                .all(|(index, byte)| *byte == bytes[index % period])
        {
            return &key[..period];
        }
    }
    key
}

fn decrypt_letters(letters: &[u8], key: &str) -> Vec<u8> {
    let shifts: Vec<u8> = key.bytes().map(|byte| byte - b'A').collect();
    letters
        .iter()
        .enumerate()
        .map(|(index, &letter)| (letter + 26 - shifts[index % shifts.len()]) % 26)
        .collect()
}

fn chi_square(letters: &[u8], model: &[f64; 26]) -> f64 {
    let mut counts = [0usize; 26];
    for &letter in letters {
        counts[letter as usize] += 1;
    }

    let total = letters.len() as f64;
    let mut chi = 0.0;
    for (index, &count) in counts.iter().enumerate() {
        let expected = model[index] * total;
        let difference = count as f64 - expected;
        chi += difference * difference / expected;
    }
    chi
}
