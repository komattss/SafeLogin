//! Pengukuran kinerja bawaan untuk `safelogin --benchmark`.
//!
//! Benchmark berjalan tanpa membuka database dan tidak memakai data akun.
//! Angka yang dihasilkan bergantung pada perangkat keras dan profil build,
//! sehingga hasil representatif didapat dari build release.

use std::fs::{self, File};
use std::hint::black_box;
use std::io::{BufWriter, Write};
use std::path::PathBuf;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use anyhow::{bail, Context, Result};

use crate::crypto::{argon2id, hmac, sha256, vigenere};

const ARGON2_ITERATIONS: usize = 5;
const SHA256_TEXT_SIZE: usize = 1024 * 1024;
const SHA256_TEXT_ITERATIONS: usize = 20;
const SHA256_FILE_SIZE: usize = 8 * 1024 * 1024;
const SHA256_FILE_ITERATIONS: usize = 3;
const HMAC_SIZE: usize = 512 * 1024;
const HMAC_ITERATIONS: usize = 20;
const VIGENERE_SIZE: usize = 256 * 1024;
const VIGENERE_ITERATIONS: usize = 20;

const BENCHMARK_PASSWORD: &str = "BenchmarkPassword123";
const HMAC_SECRET_KEY: &str = "benchmark-secret-key";
const VIGENERE_KEY: &str = "LEMON";
const VIGENERE_SAMPLE: &str = "Kriptografi klasik menggeser huruf A-Z sesuai kunci berulang. ";

/// Satu baris hasil benchmark untuk sebuah operasi.
#[derive(Debug, Clone, PartialEq)]
pub struct BenchmarkRow {
    operation: &'static str,
    size_label: String,
    iterations: usize,
    durations_ms: Vec<f64>,
    total_bytes: Option<u64>,
}

impl BenchmarkRow {
    /// Rata-rata durasi per iterasi dalam milidetik.
    pub fn average_ms(&self) -> f64 {
        if self.durations_ms.is_empty() {
            return 0.0;
        }
        self.durations_ms.iter().sum::<f64>() / self.durations_ms.len() as f64
    }

    /// Median durasi per iterasi dalam milidetik.
    pub fn median_ms(&self) -> f64 {
        if self.durations_ms.is_empty() {
            return 0.0;
        }
        let mut sorted = self.durations_ms.clone();
        sorted.sort_by(f64::total_cmp);
        let middle = sorted.len() / 2;
        if sorted.len().is_multiple_of(2) {
            (sorted[middle - 1] + sorted[middle]) / 2.0
        } else {
            sorted[middle]
        }
    }

    /// Throughput efektif dalam MiB/detik, atau `None` jika tidak relevan.
    pub fn throughput_mb_s(&self) -> Option<f64> {
        let total_bytes = self.total_bytes?;
        let total_seconds: f64 = self.durations_ms.iter().sum::<f64>() / 1000.0;
        if total_seconds <= 0.0 {
            return None;
        }
        Some((total_bytes as f64 / total_seconds) / (1024.0 * 1024.0))
    }
}

/// Menjalankan seluruh benchmark lalu mencetak tabel hasil ke stdout.
pub fn run() -> Result<()> {
    let rows = collect_rows()?;
    print_report(&rows);
    Ok(())
}

fn collect_rows() -> Result<Vec<BenchmarkRow>> {
    let argon2_hash = benchmark_argon2_hash()?;
    let argon2_verify = benchmark_argon2_verify()?;
    let sha256_text = benchmark_sha256_text();
    let sha256_file = benchmark_sha256_file()?;
    let hmac_generate = benchmark_hmac_generate()?;
    let hmac_verify = benchmark_hmac_verify()?;
    let (vigenere_encrypt, vigenere_decrypt) = benchmark_vigenere()?;

    Ok(vec![
        argon2_hash,
        argon2_verify,
        sha256_text,
        sha256_file,
        hmac_generate,
        hmac_verify,
        vigenere_encrypt,
        vigenere_decrypt,
    ])
}

fn benchmark_argon2_hash() -> Result<BenchmarkRow> {
    let mut durations = Vec::with_capacity(ARGON2_ITERATIONS);
    for _ in 0..ARGON2_ITERATIONS {
        let start = Instant::now();
        let hash =
            argon2id::hash_password(BENCHMARK_PASSWORD).context("benchmark Argon2id hash gagal")?;
        black_box(hash);
        durations.push(elapsed_ms(start));
    }

    Ok(BenchmarkRow {
        operation: "Argon2id - hash",
        size_label: "password".to_string(),
        iterations: ARGON2_ITERATIONS,
        durations_ms: durations,
        total_bytes: None,
    })
}

fn benchmark_argon2_verify() -> Result<BenchmarkRow> {
    let hash = argon2id::hash_password(BENCHMARK_PASSWORD)
        .context("benchmark Argon2id verifikasi gagal membuat hash acuan")?;
    let mut durations = Vec::with_capacity(ARGON2_ITERATIONS);

    for _ in 0..ARGON2_ITERATIONS {
        let start = Instant::now();
        let valid = argon2id::verify_password(BENCHMARK_PASSWORD, &hash)
            .context("benchmark Argon2id verifikasi gagal")?;
        black_box(valid);
        durations.push(elapsed_ms(start));
    }

    Ok(BenchmarkRow {
        operation: "Argon2id - verifikasi",
        size_label: "password".to_string(),
        iterations: ARGON2_ITERATIONS,
        durations_ms: durations,
        total_bytes: None,
    })
}

fn benchmark_sha256_text() -> BenchmarkRow {
    let data = vec![b'a'; SHA256_TEXT_SIZE];
    let mut durations = Vec::with_capacity(SHA256_TEXT_ITERATIONS);

    for _ in 0..SHA256_TEXT_ITERATIONS {
        let start = Instant::now();
        let digest = sha256::hash_bytes(&data);
        black_box(digest);
        durations.push(elapsed_ms(start));
    }

    BenchmarkRow {
        operation: "SHA-256 - hash teks/byte",
        size_label: format_bytes(SHA256_TEXT_SIZE),
        iterations: SHA256_TEXT_ITERATIONS,
        durations_ms: durations,
        total_bytes: Some((SHA256_TEXT_SIZE * SHA256_TEXT_ITERATIONS) as u64),
    }
}

fn benchmark_sha256_file() -> Result<BenchmarkRow> {
    let path = create_temp_file(SHA256_FILE_SIZE)?;

    let result = (|| -> Result<Vec<f64>> {
        let mut durations = Vec::with_capacity(SHA256_FILE_ITERATIONS);
        for _ in 0..SHA256_FILE_ITERATIONS {
            let start = Instant::now();
            let digest = sha256::hash_file(&path).context("benchmark SHA-256 file gagal")?;
            black_box(digest);
            durations.push(elapsed_ms(start));
        }
        Ok(durations)
    })();

    let _ = fs::remove_file(&path);
    let durations = result?;

    Ok(BenchmarkRow {
        operation: "SHA-256 - hash file (streaming)",
        size_label: format_bytes(SHA256_FILE_SIZE),
        iterations: SHA256_FILE_ITERATIONS,
        durations_ms: durations,
        total_bytes: Some((SHA256_FILE_SIZE * SHA256_FILE_ITERATIONS) as u64),
    })
}

fn benchmark_hmac_generate() -> Result<BenchmarkRow> {
    let message = "a".repeat(HMAC_SIZE);
    let mut durations = Vec::with_capacity(HMAC_ITERATIONS);

    for _ in 0..HMAC_ITERATIONS {
        let start = Instant::now();
        let mac = hmac::generate_hmac(&message, HMAC_SECRET_KEY)
            .context("benchmark generate HMAC gagal")?;
        black_box(mac);
        durations.push(elapsed_ms(start));
    }

    Ok(BenchmarkRow {
        operation: "HMAC-SHA-256 - generate",
        size_label: format_bytes(HMAC_SIZE),
        iterations: HMAC_ITERATIONS,
        durations_ms: durations,
        total_bytes: Some((HMAC_SIZE * HMAC_ITERATIONS) as u64),
    })
}

fn benchmark_hmac_verify() -> Result<BenchmarkRow> {
    let message = "a".repeat(HMAC_SIZE);
    let expected = hmac::generate_hmac(&message, HMAC_SECRET_KEY)
        .context("benchmark verifikasi HMAC gagal membuat HMAC acuan")?;
    let mut durations = Vec::with_capacity(HMAC_ITERATIONS);

    for _ in 0..HMAC_ITERATIONS {
        let start = Instant::now();
        let valid = hmac::verify_hmac(&message, HMAC_SECRET_KEY, &expected)
            .context("benchmark verifikasi HMAC gagal")?;
        if !valid {
            bail!("benchmark verifikasi HMAC menghasilkan nilai yang tidak valid");
        }
        durations.push(elapsed_ms(start));
    }

    Ok(BenchmarkRow {
        operation: "HMAC-SHA-256 - verifikasi",
        size_label: format_bytes(HMAC_SIZE),
        iterations: HMAC_ITERATIONS,
        durations_ms: durations,
        total_bytes: Some((HMAC_SIZE * HMAC_ITERATIONS) as u64),
    })
}

fn benchmark_vigenere() -> Result<(BenchmarkRow, BenchmarkRow)> {
    let repeat_count = VIGENERE_SIZE / VIGENERE_SAMPLE.len() + 1;
    let plaintext = VIGENERE_SAMPLE.repeat(repeat_count);
    let data_size = plaintext.len();

    let mut encrypt_durations = Vec::with_capacity(VIGENERE_ITERATIONS);
    let mut ciphertext = String::new();
    for _ in 0..VIGENERE_ITERATIONS {
        let start = Instant::now();
        let output = vigenere::encrypt(&plaintext, VIGENERE_KEY)
            .context("benchmark enkripsi Vigenere gagal")?;
        black_box(&output);
        encrypt_durations.push(elapsed_ms(start));
        ciphertext = output;
    }

    let mut decrypt_durations = Vec::with_capacity(VIGENERE_ITERATIONS);
    for _ in 0..VIGENERE_ITERATIONS {
        let start = Instant::now();
        let output = vigenere::decrypt(&ciphertext, VIGENERE_KEY)
            .context("benchmark dekripsi Vigenere gagal")?;
        black_box(&output);
        decrypt_durations.push(elapsed_ms(start));
    }

    let total_bytes = Some((data_size * VIGENERE_ITERATIONS) as u64);
    let size_label = format_bytes(data_size);

    Ok((
        BenchmarkRow {
            operation: "Vigenere - enkripsi",
            size_label: size_label.clone(),
            iterations: VIGENERE_ITERATIONS,
            durations_ms: encrypt_durations,
            total_bytes,
        },
        BenchmarkRow {
            operation: "Vigenere - dekripsi",
            size_label,
            iterations: VIGENERE_ITERATIONS,
            durations_ms: decrypt_durations,
            total_bytes,
        },
    ))
}

fn create_temp_file(size: usize) -> Result<PathBuf> {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let path = std::env::temp_dir().join(format!(
        "safelogin_benchmark_{}_{}.tmp",
        std::process::id(),
        unique
    ));

    let file = File::create(&path)
        .with_context(|| format!("gagal membuat file sementara {}", path.display()))?;
    let mut writer = BufWriter::new(file);
    let block = vec![0x5au8; 64 * 1024];
    let mut remaining = size;

    while remaining > 0 {
        let take = remaining.min(block.len());
        writer
            .write_all(&block[..take])
            .with_context(|| format!("gagal menulis file sementara {}", path.display()))?;
        remaining -= take;
    }
    writer
        .flush()
        .with_context(|| format!("gagal menyelesaikan file sementara {}", path.display()))?;

    Ok(path)
}

fn print_report(rows: &[BenchmarkRow]) {
    let profile = if cfg!(debug_assertions) {
        "debug (gunakan build release untuk hasil representatif)"
    } else {
        "release"
    };

    println!();
    println!("SafeLogin Kampus - Benchmark Kinerja");
    println!("Versi        : {}", env!("CARGO_PKG_VERSION"));
    println!("Profil build : {profile}");
    println!(
        "Platform     : {} / {}",
        std::env::consts::OS,
        std::env::consts::ARCH
    );
    println!(
        "Metode       : rata-rata dan median per iterasi; throughput = total byte / total waktu."
    );
    println!();
    println!(
        "  {:<32} {:<10} {:>7}  {:>15}  {:>12}  {:>19}",
        "Operasi", "Ukuran", "Iterasi", "Rata-rata (ms)", "Median (ms)", "Throughput (MiB/s)"
    );
    println!("  {}", "-".repeat(106));

    for row in rows {
        let throughput = match row.throughput_mb_s() {
            Some(value) => format!("{value:>19.2}"),
            None => format!("{:>19}", "-"),
        };
        println!(
            "  {:<32} {:<10} {:>7}  {:>15.3}  {:>12.3}  {}",
            row.operation,
            row.size_label,
            row.iterations,
            row.average_ms(),
            row.median_ms(),
            throughput
        );
    }

    println!();
    println!("Catatan: hasil bergantung pada perangkat keras. Benchmark tidak membuka database");
    println!("dan tidak memakai data akun.");
}

fn elapsed_ms(start: Instant) -> f64 {
    start.elapsed().as_secs_f64() * 1000.0
}

fn format_bytes(bytes: usize) -> String {
    const KIB: f64 = 1024.0;
    const MIB: f64 = 1024.0 * 1024.0;

    if bytes as f64 >= MIB {
        format!("{:.1} MiB", bytes as f64 / MIB)
    } else if bytes as f64 >= KIB {
        format!("{:.1} KiB", bytes as f64 / KIB)
    } else {
        format!("{bytes} B")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_row(durations_ms: Vec<f64>, total_bytes: Option<u64>) -> BenchmarkRow {
        BenchmarkRow {
            operation: "contoh",
            size_label: "1.0 MiB".to_string(),
            iterations: durations_ms.len(),
            durations_ms,
            total_bytes,
        }
    }

    #[test]
    fn statistics_average_and_median_are_correct() {
        let odd = sample_row(vec![3.0, 1.0, 2.0], None);
        assert!((odd.average_ms() - 2.0).abs() < f64::EPSILON);
        assert!((odd.median_ms() - 2.0).abs() < f64::EPSILON);

        let even = sample_row(vec![4.0, 1.0, 3.0, 2.0], None);
        assert!((even.average_ms() - 2.5).abs() < f64::EPSILON);
        assert!((even.median_ms() - 2.5).abs() < f64::EPSILON);
    }

    #[test]
    fn throughput_uses_total_bytes_and_total_time() {
        let row = sample_row(vec![500.0, 1500.0], Some(2 * 1024 * 1024));
        let throughput = row.throughput_mb_s().unwrap();
        assert!((throughput - 1.0).abs() < 1e-9);

        let without_bytes = sample_row(vec![1.0], None);
        assert!(without_bytes.throughput_mb_s().is_none());
    }

    #[test]
    fn byte_sizes_are_formatted_readably() {
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(1536), "1.5 KiB");
        assert_eq!(format_bytes(2 * 1024 * 1024), "2.0 MiB");
    }
}
