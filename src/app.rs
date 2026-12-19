//! Alur utama aplikasi CLI SafeLogin Kampus.

use std::path::{Path, PathBuf};

use anyhow::{anyhow, Context, Result};

use crate::auth::AuthService;
use crate::crypto::{argon2id, hmac, sha256, vigenere};
use crate::database::Database;
use crate::models::{activity, User};
use crate::ui;

const DEFAULT_DB_PATH: &str = "safelogin.db";

/// Menjalankan aplikasi sampai pengguna memilih keluar.
pub fn run() -> Result<()> {
    let db_path = database_path();
    let database = Database::open(&db_path)
        .with_context(|| format!("gagal membuka database di {}", db_path.display()))?;
    let mut auth = AuthService::new(database);
    let mut current_user: Option<User> = None;

    loop {
        ui::clear_screen();
        let current = current_user.clone();

        match current {
            None => {
                ui::banner("Autentikasi & Alat Kriptografi - Offline");
                ui::section("Menu Utama");
                ui::info("Status: Belum login");
                ui::menu(&[
                    ("1", "Registrasi"),
                    ("2", "Login"),
                    ("3", "Help & About"),
                    ("4", "Keluar"),
                ]);

                let Some(choice) = prompt_choice("Pilih menu (1-4): ")? else {
                    break;
                };

                match choice.as_str() {
                    "1" => register_action(&mut auth)?,
                    "2" => current_user = login_action(&mut auth)?,
                    "3" => help_action(&db_path)?,
                    "4" => break,
                    _ => invalid_choice(),
                }
            }
            Some(user) => {
                ui::banner("Menu Pengguna");
                ui::section(&format!("Login sebagai: {}", user.username));
                ui::menu(&[
                    ("1", "Account Management"),
                    ("2", "Cryptography Tools"),
                    ("3", "Activity History"),
                    ("4", "Logout"),
                ]);

                let Some(choice) = prompt_choice("Pilih menu (1-4): ")? else {
                    break;
                };

                match choice.as_str() {
                    "1" => account_menu(&mut auth, &mut current_user)?,
                    "2" => crypto_menu(&auth, &user)?,
                    "3" => history_action(&auth, &user)?,
                    "4" => logout_action(&mut auth, &user, &mut current_user),
                    _ => invalid_choice(),
                }
            }
        }
    }

    println!();
    ui::info("Terima kasih telah menggunakan SafeLogin Kampus. Sampai jumpa!");
    Ok(())
}

fn database_path() -> PathBuf {
    std::env::var_os("SAFELOGIN_DB_PATH")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(DEFAULT_DB_PATH))
}

fn prompt_choice(prompt: &str) -> Result<Option<String>> {
    Ok(ui::read_line(prompt)?.map(|value| value.trim().to_string()))
}

fn require_line(prompt: &str) -> Result<String> {
    ui::read_line(prompt)?.ok_or_else(|| anyhow!("Input berakhir sebelum proses selesai."))
}

fn require_secret(prompt: &str) -> Result<String> {
    ui::read_secret(prompt)?.ok_or_else(|| anyhow!("Input berakhir sebelum proses selesai."))
}

fn require_current_user_id(current_user: &Option<User>) -> Result<i64> {
    current_user
        .as_ref()
        .map(|user| user.id)
        .ok_or_else(|| anyhow!("Sesi login tidak ditemukan. Silakan login kembali."))
}

fn invalid_choice() {
    ui::warning("Pilihan tidak valid. Silakan pilih angka yang tersedia.");
    ui::pause();
}

fn record_crypto_activity(auth: &AuthService, user_id: i64, label: &str) {
    if auth.record_activity(user_id, label).is_err() {
        ui::warning("Aktivitas berhasil, tetapi riwayat aktivitas gagal dicatat.");
    }
}

// ---------------------------------------------------------------------------
// Menu utama (belum login)
// ---------------------------------------------------------------------------

fn register_action(auth: &mut AuthService) -> Result<()> {
    ui::section("Registrasi Akun");
    println!("  Username : 3-30 karakter, diawali huruf, hanya huruf/angka/underscore.");
    println!("  Password : 8-128 karakter, minimal satu huruf dan satu angka.");
    println!();

    let username = require_line("Username: ")?;
    let password = require_secret("Password (tidak ditampilkan): ")?;
    let confirm_password = require_secret("Konfirmasi password (tidak ditampilkan): ")?;

    if password != confirm_password {
        ui::error("Registrasi gagal: Password dan konfirmasi password tidak sama.");
    } else {
        match auth.register(&username, &password) {
            Ok(user) => ui::success(&format!(
                "Registrasi berhasil untuk username '{}'. Silakan login.",
                user.username
            )),
            Err(error) => ui::error(&format!("Registrasi gagal: {error}")),
        }
    }

    ui::pause();
    Ok(())
}

fn login_action(auth: &mut AuthService) -> Result<Option<User>> {
    ui::section("Login");
    let username = require_line("Username: ")?;
    let password = require_secret("Password (tidak ditampilkan): ")?;

    match auth.login(&username, &password) {
        Ok(user) => {
            ui::success(&format!(
                "Login berhasil. Selamat datang, {}!",
                user.username
            ));
            ui::pause();
            Ok(Some(user))
        }
        Err(error) => {
            ui::error(&format!("Login gagal: {error}"));
            ui::pause();
            Ok(None)
        }
    }
}

fn help_action(db_path: &Path) -> Result<()> {
    ui::section("Help & About");
    println!("  SafeLogin Kampus adalah aplikasi CLI lokal (offline) untuk demonstrasi");
    println!("  autentikasi multi-user dan empat algoritma kriptografi.");

    ui::section("1. Argon2id - Password Hashing");
    println!("  Fungsi  : mengubah password menjadi hash satu arah untuk disimpan.");
    println!("  Cara    : fungsi memory-hard yang tahan terhadap brute-force/GPU.");
    println!("            Salt acak unik membuat hash setiap password berbeda.");
    println!("  Aplikasi: password akun di-hash Argon2id (memori 19 MiB, 2 iterasi,");
    println!("            paralelisme 1) dan disimpan sebagai encoded hash.");
    println!("  Catatan : hash tidak dapat dibalik menjadi password asli.");

    ui::section("2. SHA-256 - Data Hashing");
    println!("  Fungsi  : membuat sidik jari digital 256-bit (64 karakter hex).");
    println!("  Sifat   : satu arah, deterministik, dan sensitif terhadap perubahan.");
    println!("  Aplikasi: hash teks dan hash file (streaming per 64 KiB).");
    println!("  Catatan : SHA-256 bukan pengganti Argon2id untuk menyimpan password.");

    ui::section("3. HMAC-SHA-256 - Message Authentication");
    println!("  Fungsi  : membuktikan keaslian dan integritas pesan dengan secret key.");
    println!("  Cara    : HMAC menggabungkan SHA-256 dengan secret key bersama.");
    println!("  Aplikasi: generate HMAC dan verifikasi HMAC secara constant-time.");
    println!("  Catatan : HMAC bukan enkripsi; pesan asli tetap dapat dibaca.");

    ui::section("4. Vigenere Cipher - Enkripsi, Dekripsi & Kriptanalisis Klasik");
    println!("  Fungsi  : menggeser tiap huruf A-Z sesuai kunci yang berulang.");
    println!("  Aplikasi: huruf besar/kecil dipertahankan; spasi, angka, tanda baca,");
    println!("            dan karakter non-alfabet lain tidak diubah.");
    println!("            Kunci wajib berisi huruf saja dan tidak boleh kosong.");
    println!("  Kriptanalisis: memulihkan kunci dari ciphertext memakai Kasiski,");
    println!("            Index of Coincidence, dan frequency analysis (chi-square).");
    println!("            Minimal 50 huruf alfabet; disarankan 200 huruf atau lebih.");
    println!("  Catatan : cipher klasik ini TIDAK aman untuk data modern (edukasi).");

    ui::section("Keamanan & Keterbatasan");
    println!("  - Database SQLite TIDAK dienkripsi. Pihak yang memiliki akses ke file");
    println!("    database dapat membaca atau memodifikasi data di dalamnya.");
    println!("  - Password tidak pernah disimpan sebagai plaintext; password di-hash");
    println!("    dengan Argon2id dan password/secret key tidak ditulis ke log.");
    println!("  - Riwayat aktivitas hanya berisi jenis aktivitas dan waktu (UTC).");
    println!("  - Password dan secret key disembunyikan saat diketik di terminal.");
    println!("  - Setiap pengguna hanya dapat melihat profil dan riwayatnya sendiri.");
    println!("  - Tidak ada fitur lupa password, 2FA, peran admin, atau enkripsi DB.");

    ui::section("Tentang Aplikasi");
    ui::field("Nama", "SafeLogin Kampus");
    ui::field("Versi", env!("CARGO_PKG_VERSION"));
    ui::field("Mode", "CLI interaktif, offline");
    ui::field("Database", &db_path.display().to_string());
    println!();
    println!("  Lokasi database dapat diubah lewat variabel lingkungan SAFELOGIN_DB_PATH.");
    println!("  Ukur kinerja aplikasi dengan perintah: safelogin --benchmark");
    println!("  Bantuan argumen command line: safelogin --help");
    ui::pause();
    Ok(())
}

// ---------------------------------------------------------------------------
// Menu pengguna (setelah login)
// ---------------------------------------------------------------------------

fn logout_action(auth: &mut AuthService, user: &User, current_user: &mut Option<User>) {
    match auth.logout(user.id) {
        Ok(()) => ui::success(&format!(
            "Logout berhasil. Sampai jumpa, {}!",
            user.username
        )),
        Err(_) => ui::warning("Anda telah keluar, tetapi riwayat aktivitas logout gagal dicatat."),
    }

    *current_user = None;
    ui::pause();
}

fn history_action(auth: &AuthService, user: &User) -> Result<()> {
    ui::section(&format!("Activity History - {}", user.username));

    match auth.get_activity_logs(user.id) {
        Ok(logs) if logs.is_empty() => {
            ui::info("Belum ada aktivitas yang tercatat.");
        }
        Ok(logs) => {
            println!("  {:<4} {:<24} Aktivitas", "No", "Waktu (UTC)");
            println!("  {}", "-".repeat(76));
            for (index, log) in logs.iter().enumerate() {
                println!("  {:<4} {:<24} {}", index + 1, log.created_at, log.activity);
            }
            println!();
            ui::info(&format!(
                "Total {} aktivitas. Hanya riwayat milik akun Anda yang ditampilkan.",
                logs.len()
            ));
        }
        Err(error) => ui::error(&format!("Gagal memuat riwayat aktivitas: {error}")),
    }

    ui::pause();
    Ok(())
}

// ---------------------------------------------------------------------------
// Account Management
// ---------------------------------------------------------------------------

fn account_menu(auth: &mut AuthService, current_user: &mut Option<User>) -> Result<()> {
    loop {
        ui::clear_screen();
        ui::banner("Account Management");
        ui::menu(&[
            ("1", "Lihat Profil"),
            ("2", "Ubah Username"),
            ("3", "Ubah Password"),
            ("4", "Kembali"),
        ]);

        let Some(choice) = prompt_choice("Pilih menu (1-4): ")? else {
            return Ok(());
        };

        match choice.as_str() {
            "1" => {
                profile_action(auth, current_user)?;
                ui::pause();
            }
            "2" => {
                change_username_action(auth, current_user)?;
                ui::pause();
            }
            "3" => {
                change_password_action(auth, current_user)?;
                ui::pause();
            }
            "4" => return Ok(()),
            _ => invalid_choice(),
        }
    }
}

fn profile_action(auth: &AuthService, current_user: &Option<User>) -> Result<()> {
    let user_id = require_current_user_id(current_user)?;
    ui::section("Profil Pengguna");

    match auth.get_user(user_id) {
        Ok(user) => {
            ui::field("ID Pengguna", &user.id.to_string());
            ui::field("Username", &user.username);
            ui::field("Dibuat (UTC)", &user.created_at);
            ui::field("Diperbarui (UTC)", &user.updated_at);
        }
        Err(error) => ui::error(&format!("Gagal memuat profil: {error}")),
    }

    Ok(())
}

fn change_username_action(auth: &mut AuthService, current_user: &mut Option<User>) -> Result<()> {
    let user_id = require_current_user_id(current_user)?;
    ui::section("Ubah Username");
    println!("  Username: 3-30 karakter, diawali huruf, hanya huruf/angka/underscore.");
    println!();

    let new_username = require_line("Username baru: ")?;
    let current_password = require_secret("Password saat ini (tidak ditampilkan): ")?;

    match auth.change_username(user_id, &current_password, &new_username) {
        Ok(updated) => {
            ui::success(&format!(
                "Username berhasil diubah menjadi '{}'.",
                updated.username
            ));
            *current_user = Some(updated);
        }
        Err(error) => ui::error(&format!("Gagal mengubah username: {error}")),
    }

    Ok(())
}

fn change_password_action(auth: &mut AuthService, current_user: &Option<User>) -> Result<()> {
    let user_id = require_current_user_id(current_user)?;
    ui::section("Ubah Password");
    println!("  Password baru: 8-128 karakter, minimal satu huruf dan satu angka.");
    println!();

    let current_password = require_secret("Password saat ini (tidak ditampilkan): ")?;
    let new_password = require_secret("Password baru (tidak ditampilkan): ")?;
    let confirm_password = require_secret("Konfirmasi password baru (tidak ditampilkan): ")?;

    match auth.change_password(user_id, &current_password, &new_password, &confirm_password) {
        Ok(()) => {
            ui::success("Password berhasil diubah. Gunakan password baru pada login berikutnya.")
        }
        Err(error) => ui::error(&format!("Gagal mengubah password: {error}")),
    }

    Ok(())
}

// ---------------------------------------------------------------------------
// Cryptography Tools
// ---------------------------------------------------------------------------

fn crypto_menu(auth: &AuthService, user: &User) -> Result<()> {
    loop {
        ui::clear_screen();
        ui::banner("Cryptography Tools");
        ui::info(&format!("Pengguna: {}", user.username));
        ui::menu(&[
            ("1", "Argon2id"),
            ("2", "SHA-256"),
            ("3", "HMAC-SHA-256"),
            ("4", "Vigenere Cipher"),
            ("5", "Kembali"),
        ]);

        let Some(choice) = prompt_choice("Pilih menu (1-5): ")? else {
            return Ok(());
        };

        match choice.as_str() {
            "1" => argon2id_menu(auth, user.id)?,
            "2" => sha256_menu(auth, user.id)?,
            "3" => hmac_menu(auth, user.id)?,
            "4" => vigenere_menu(auth, user.id)?,
            "5" => return Ok(()),
            _ => invalid_choice(),
        }
    }
}

fn argon2id_menu(auth: &AuthService, user_id: i64) -> Result<()> {
    loop {
        ui::clear_screen();
        ui::banner("Cryptography Tools - Argon2id");
        ui::menu(&[
            ("1", "Hash password"),
            ("2", "Verifikasi password"),
            ("3", "Kembali"),
        ]);

        let Some(choice) = prompt_choice("Pilih menu (1-3): ")? else {
            return Ok(());
        };

        match choice.as_str() {
            "1" => {
                argon2id_hash_action(auth, user_id)?;
                ui::pause();
            }
            "2" => {
                argon2id_verify_action(auth, user_id)?;
                ui::pause();
            }
            "3" => return Ok(()),
            _ => invalid_choice(),
        }
    }
}

fn argon2id_hash_action(auth: &AuthService, user_id: i64) -> Result<()> {
    ui::section("Argon2id - Hash Password");
    let password = require_secret("Password yang akan di-hash (tidak ditampilkan): ")?;

    match argon2id::hash_password(&password) {
        Ok(hash) => {
            ui::success("Hash Argon2id berhasil dibuat:");
            println!("  {hash}");
            record_crypto_activity(auth, user_id, activity::CRYPTO_ARGON2ID_HASH);
        }
        Err(error) => ui::error(&format!("Gagal membuat hash: {error}")),
    }

    Ok(())
}

fn argon2id_verify_action(auth: &AuthService, user_id: i64) -> Result<()> {
    ui::section("Argon2id - Verifikasi Password");
    let password = require_secret("Password yang akan diverifikasi (tidak ditampilkan): ")?;
    let encoded_hash = require_line("Encoded hash Argon2id: ")?;

    match argon2id::verify_password(&password, &encoded_hash) {
        Ok(true) => {
            ui::success("COCOK: Password sesuai dengan hash Argon2id.");
            record_crypto_activity(auth, user_id, activity::CRYPTO_ARGON2ID_VERIFY);
        }
        Ok(false) => {
            ui::warning("TIDAK COCOK: Password tidak sesuai dengan hash Argon2id.");
            record_crypto_activity(auth, user_id, activity::CRYPTO_ARGON2ID_VERIFY);
        }
        Err(error) => ui::error(&format!("Verifikasi gagal: {error}")),
    }

    Ok(())
}

fn sha256_menu(auth: &AuthService, user_id: i64) -> Result<()> {
    loop {
        ui::clear_screen();
        ui::banner("Cryptography Tools - SHA-256");
        ui::menu(&[
            ("1", "Hash teks"),
            ("2", "Hash file (streaming)"),
            ("3", "Kembali"),
        ]);

        let Some(choice) = prompt_choice("Pilih menu (1-3): ")? else {
            return Ok(());
        };

        match choice.as_str() {
            "1" => {
                sha256_text_action(auth, user_id)?;
                ui::pause();
            }
            "2" => {
                sha256_file_action(auth, user_id)?;
                ui::pause();
            }
            "3" => return Ok(()),
            _ => invalid_choice(),
        }
    }
}

fn sha256_text_action(auth: &AuthService, user_id: i64) -> Result<()> {
    ui::section("SHA-256 - Hash Teks");
    let text = require_line("Teks yang akan di-hash: ")?;

    if text.is_empty() {
        ui::error("Gagal: Teks tidak boleh kosong.");
        return Ok(());
    }

    let hash = sha256::hash_text(&text);
    ui::success("SHA-256 (hexadecimal):");
    println!("  {hash}");
    record_crypto_activity(auth, user_id, activity::CRYPTO_SHA256_TEXT);
    Ok(())
}

fn sha256_file_action(auth: &AuthService, user_id: i64) -> Result<()> {
    ui::section("SHA-256 - Hash File");
    println!("  File dibaca secara streaming (64 KiB per blok), bukan sekaligus ke memori.");
    let raw_path = require_line("Lokasi file: ")?;
    let path = strip_wrapping_quotes(raw_path.trim());

    if path.is_empty() {
        ui::error("Gagal: Lokasi file tidak boleh kosong.");
        return Ok(());
    }

    match sha256::hash_file(path) {
        Ok(hash) => {
            ui::success("SHA-256 file (hexadecimal):");
            println!("  {hash}");
            record_crypto_activity(auth, user_id, activity::CRYPTO_SHA256_FILE);
        }
        Err(error) => ui::error(&format!("Gagal menghitung hash file: {error}")),
    }

    Ok(())
}

fn strip_wrapping_quotes(input: &str) -> &str {
    let bytes = input.as_bytes();
    let wrapped_in_double_quotes =
        bytes.len() >= 2 && bytes.first() == Some(&b'"') && bytes.last() == Some(&b'"');
    let wrapped_in_single_quotes =
        bytes.len() >= 2 && bytes.first() == Some(&b'\'') && bytes.last() == Some(&b'\'');

    if wrapped_in_double_quotes || wrapped_in_single_quotes {
        &input[1..input.len() - 1]
    } else {
        input
    }
}

fn hmac_menu(auth: &AuthService, user_id: i64) -> Result<()> {
    loop {
        ui::clear_screen();
        ui::banner("Cryptography Tools - HMAC-SHA-256");
        ui::menu(&[
            ("1", "Generate HMAC"),
            ("2", "Verifikasi HMAC"),
            ("3", "Kembali"),
        ]);

        let Some(choice) = prompt_choice("Pilih menu (1-3): ")? else {
            return Ok(());
        };

        match choice.as_str() {
            "1" => {
                hmac_generate_action(auth, user_id)?;
                ui::pause();
            }
            "2" => {
                hmac_verify_action(auth, user_id)?;
                ui::pause();
            }
            "3" => return Ok(()),
            _ => invalid_choice(),
        }
    }
}

fn hmac_generate_action(auth: &AuthService, user_id: i64) -> Result<()> {
    ui::section("HMAC-SHA-256 - Generate");
    let message = require_line("Pesan: ")?;
    let secret_key = require_secret("Secret key (tidak ditampilkan): ")?;

    match hmac::generate_hmac(&message, &secret_key) {
        Ok(mac) => {
            ui::success("HMAC-SHA-256 (hexadecimal):");
            println!("  {mac}");
            record_crypto_activity(auth, user_id, activity::CRYPTO_HMAC_GENERATE);
        }
        Err(error) => ui::error(&format!("Gagal membuat HMAC: {error}")),
    }

    Ok(())
}

fn hmac_verify_action(auth: &AuthService, user_id: i64) -> Result<()> {
    ui::section("HMAC-SHA-256 - Verifikasi");
    let message = require_line("Pesan: ")?;
    let secret_key = require_secret("Secret key (tidak ditampilkan): ")?;
    let expected_hmac = require_line("Nilai HMAC yang akan diverifikasi (64 hex): ")?;

    match hmac::verify_hmac(&message, &secret_key, &expected_hmac) {
        Ok(true) => {
            ui::success("HMAC VALID: pesan dan secret key cocok dengan nilai HMAC.");
            record_crypto_activity(auth, user_id, activity::CRYPTO_HMAC_VERIFY);
        }
        Ok(false) => {
            ui::warning("HMAC TIDAK VALID: pesan, secret key, atau nilai HMAC tidak cocok.");
            record_crypto_activity(auth, user_id, activity::CRYPTO_HMAC_VERIFY);
        }
        Err(error) => ui::error(&format!("Verifikasi HMAC gagal: {error}")),
    }

    Ok(())
}

fn vigenere_menu(auth: &AuthService, user_id: i64) -> Result<()> {
    loop {
        ui::clear_screen();
        ui::banner("Cryptography Tools - Vigenere Cipher");
        ui::menu(&[
            ("1", "Enkripsi teks"),
            ("2", "Dekripsi teks"),
            ("3", "Kriptanalisis ciphertext"),
            ("4", "Kembali"),
        ]);

        let Some(choice) = prompt_choice("Pilih menu (1-4): ")? else {
            return Ok(());
        };

        match choice.as_str() {
            "1" => {
                vigenere_action(auth, user_id, true)?;
                ui::pause();
            }
            "2" => {
                vigenere_action(auth, user_id, false)?;
                ui::pause();
            }
            "3" => {
                vigenere_cryptanalysis_action(auth, user_id)?;
                ui::pause();
            }
            "4" => return Ok(()),
            _ => invalid_choice(),
        }
    }
}

fn vigenere_action(auth: &AuthService, user_id: i64, encrypt: bool) -> Result<()> {
    if encrypt {
        ui::section("Vigenere Cipher - Enkripsi");
    } else {
        ui::section("Vigenere Cipher - Dekripsi");
    }
    println!("  Alfabet A-Z; spasi, angka, tanda baca, dan karakter lain tidak diubah.");
    println!("  Kunci hanya boleh berisi huruf (tanpa spasi, angka, atau simbol).");
    println!();

    let text_prompt = if encrypt {
        "Plaintext: "
    } else {
        "Ciphertext: "
    };
    let text = require_line(text_prompt)?;
    let key = require_secret("Kunci Vigenere (tidak ditampilkan): ")?;

    let result = if encrypt {
        vigenere::encrypt(&text, &key)
    } else {
        vigenere::decrypt(&text, &key)
    };

    match result {
        Ok(output) => {
            if encrypt {
                ui::success("Hasil enkripsi:");
                record_crypto_activity(auth, user_id, activity::CRYPTO_VIGENERE_ENCRYPT);
            } else {
                ui::success("Hasil dekripsi:");
                record_crypto_activity(auth, user_id, activity::CRYPTO_VIGENERE_DECRYPT);
            }
            println!("  {output}");
        }
        Err(error) => ui::error(&format!("Gagal memproses teks: {error}")),
    }

    Ok(())
}

fn vigenere_cryptanalysis_action(auth: &AuthService, user_id: i64) -> Result<()> {
    ui::section("Vigenere Cipher - Kriptanalisis");
    println!("  Metode : Kasiski examination, Index of Coincidence, dan frequency");
    println!("           analysis (chi-square) dengan model bahasa Indonesia dan Inggris.");
    println!(
        "  Syarat : minimal {} huruf alfabet; disarankan 200 huruf atau lebih.",
        vigenere::MIN_CRYPTANALYSIS_LETTERS
    );
    println!();

    let ciphertext = require_line("Ciphertext: ")?;

    match vigenere::cryptanalyze(&ciphertext) {
        Ok(result) => {
            ui::success("Kriptanalisis berhasil:");
            ui::field("Jumlah huruf", &result.letter_count.to_string());
            ui::field("Panjang kunci", &result.key_length.to_string());
            ui::field("Kunci terdeteksi", &result.key);
            ui::field("Model bahasa", result.language.label());
            println!("  Plaintext hasil dekripsi:");
            println!("  {}", result.plaintext);
            record_crypto_activity(auth, user_id, activity::CRYPTO_VIGENERE_CRYPTANALYSIS);
        }
        Err(error) => ui::error(&format!("Kriptanalisis gagal: {error}")),
    }

    Ok(())
}
